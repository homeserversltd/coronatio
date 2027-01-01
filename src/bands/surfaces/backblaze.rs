use crate::bands::caduceus::REDACTED;
use std::sync::Arc;
use crate::bands::caduceus_access::AttendanceCacheService;
use axum::extract::State;
use crate::bands::contracts::AppState;
use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use crate::bands::caduceus::{
    caduceus_http, caduceus_http_json, caduceus_http_json_with_attendance_and_document_timeout,
    CaduceusHttpReadback,
};
use crate::bands::mutation_authority::{
    admin_fragment_caduceus_json_request, caduceus_actuate_json,
    caduceus_actuate_json_with_timeout, mutation_authority, mutation_response_status,
};
use crate::bands::routes::load_homeserver_json_sync;
use futures_util::future::join_all;
use serde::Deserialize;
use serde_json::Value;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

// Backblaze is a face for the Caduceus doors; the config seat is read-only here.
const BACKBLAZE_DOOR: &str = "/api/v1/storage/backup/backblaze";
const BACKBLAZE_CACHE_TTL: Duration = Duration::from_secs(30);

#[derive(Clone)]
struct BackblazeStatusRow { bucket: String, running: bool, last_run_at: Option<serde_json::Value>, last_run_ok: Option<bool>, connected: Option<bool> }
#[derive(Clone)]
struct BackblazeSnapshot { id: String, time: String, paths: Vec<String>, tags: Vec<String>, bucket: Option<String> }
#[derive(Clone)]
struct BackblazeSnapshotError { bucket: Option<String>, step: String, reason: String }
type ScheduleRead = (Option<Value>, Option<Value>);
type SnapshotRead = (Vec<BackblazeSnapshot>, Vec<BackblazeSnapshotError>);

#[derive(Default)]
struct BackblazeCache {
    // A refresh that raced a mutation must not repopulate the cleared cache.
    generation: u64,
    status: Option<(Instant, Vec<BackblazeStatusRow>)>,
    snapshots: Option<(Instant, String, SnapshotRead)>,
    schedules: Vec<(Instant, String, ScheduleRead)>,
}

fn backblaze_cache() -> &'static tokio::sync::Mutex<BackblazeCache> {
    static CACHE: OnceLock<tokio::sync::Mutex<BackblazeCache>> = OnceLock::new();
    CACHE.get_or_init(Default::default)
}
const BACKUP_SCHEDULE_STATUS: &str = "/api/v1/appliance/caduceus-pid2-schedules/status-one-schedule-and-its-last-fire-by-its-schedule-id";
const BACKUP_SCHEDULE_REGISTER: &str = "/api/v1/appliance/caduceus-pid2-schedules/set-one-schedule-row-by-its-schedule-id-from-a-stdin-envelope";
const BACKUP_SCHEDULE_UPDATE: &str = "/api/v1/appliance/caduceus-pid2-schedules/set-one-schedule-calendar-and-enabled-state-from-a-patch-by-its-schedule-id";
const BACKUP_SCHEDULE_RUN: &str = "/api/v1/appliance/caduceus-pid2-schedules/run-one-schedule-by-queuing-one-fire-by-its-schedule-id";

pub(super) async fn backups_ledger_route(Json(body): Json<serde_json::Value>) -> Response {
    backblaze_readback_response(caduceus_http_json("POST", "/api/v1/storage/backup/ledger", body, None).await)
}
pub(super) async fn backups_drives_route() -> Response {
    const PATH: &str = "/api/v1/storage/nas/drives";
    let reply = caduceus_http_json_with_attendance_and_document_timeout(
        "POST", PATH, serde_json::json!({}), None, None, Duration::from_secs(28)
    ).await;
    backblaze_readback_response(reply)
}

// Drop credential-bearing fields by name without corrupting MACs or dates.
fn backups_scrub(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Array(rows) => rows.iter_mut().for_each(backups_scrub),
        serde_json::Value::Object(fields) => {
            fields.retain(|key, _| {
                let name = key.to_ascii_lowercase();
                !["pin", "password", "secret", "credential", "token", "raw", "envelope"].iter().any(|part| name.contains(part))
            });
            fields.values_mut().for_each(backups_scrub);
        }
        _ => {}
    }
}
pub(super) fn backups_pair_response(mut reply: CaduceusHttpReadback) -> Response {
    backups_scrub(&mut reply.body);
    let status = StatusCode::from_u16(reply.status).unwrap_or(StatusCode::SERVICE_UNAVAILABLE);
    if !reply.ok && reply.body.get("signal").is_none() && reply.body.as_object().and_then(crate::bands::caduceus::caduceus_signal_field).is_none() {
        if let Some(fields) = reply.body.as_object_mut() {
            fields.insert("ok".into(), false.into());
            fields.insert("first_missing_signal".into(), reply.first_missing_signal.into());
        }
    }
    (status, Json(reply.body)).into_response()
}
async fn backups_pair_forward(attendance_cache: &Arc<AttendanceCacheService>, headers: axum::http::HeaderMap, path: &'static str, body: serde_json::Value, seconds: u64, act: bool) -> Response {
    let ask_pin = if path == "/api/v1/storage/backup-box-pairing/ask-one-lan-box-by-its-mac-to-hold-a-backup-drive-checking-its-pin" { body.pointer("/flags/inlet/pin").and_then(serde_json::Value::as_str).map(str::to_owned) } else { None };
    let mut reply = caduceus_actuate_json_with_timeout(
        &mutation_authority(attendance_cache), &headers, path, body, Duration::from_secs(seconds)
    ).await;
    if let Some(pin) = ask_pin.filter(|pin| !pin.is_empty()) {
        backblaze_redact_credentials(&mut reply.body, &pin, &pin);
        reply.first_missing_signal = reply.first_missing_signal.replace(&pin, REDACTED);
    }
    if act {
        if reply.ok {
            invalidate_backblaze_cache().await;
            tracing::info!("coronatio {path} ok");
        } else {
            tracing::warn!("coronatio {path} refused");
        }
    }
    backups_pair_response(reply)
}
pub(super) async fn backups_pairs_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    backups_pair_forward(&state.attendance_cache, headers, "/api/v1/storage/backup/pair/list", serde_json::json!({}), 20, false).await
}
pub(super) async fn backups_pair_accept_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(body): Json<serde_json::Value>) -> Response {
    let pin = body.get("pin").and_then(serde_json::Value::as_str).unwrap_or("");
    let box_pin = body.get("boxPin").and_then(serde_json::Value::as_str).unwrap_or("");
    if pin.is_empty() || box_pin.is_empty() { return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"ok":false,"signal":"pin-required"}))).into_response(); }
    let request = serde_json::json!({"mac":body.get("mac"),"flags":{"exousia":{"pin":pin},"inlet":{"pin":box_pin}}});
    backups_pair_forward(&state.attendance_cache, headers, "/api/v1/storage/backup/pair/accept", request, 20, true).await
}
pub(super) async fn backups_pair_ask_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(body): Json<serde_json::Value>) -> Response {
    let mac = body.get("mac").and_then(serde_json::Value::as_str).unwrap_or("");
    if mac.is_empty() { return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"ok":false,"signal":"backup-pair-invalid"}))).into_response(); }
    let box_pin = body.get("boxPin").and_then(serde_json::Value::as_str).unwrap_or("");
    if box_pin.is_empty() { return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"ok":false,"signal":"pin-required"}))).into_response(); }
    let request = serde_json::json!({"mac":mac,"flags":{"inlet":{"pin":box_pin}}});
    backups_pair_forward(&state.attendance_cache, headers, "/api/v1/storage/backup-box-pairing/ask-one-lan-box-by-its-mac-to-hold-a-backup-drive-checking-its-pin", request, 30, true).await
}
pub(super) async fn backups_pair_revoke_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(body): Json<serde_json::Value>) -> Response {
    let request = serde_json::json!({"mac":body.get("mac")});
    backups_pair_forward(&state.attendance_cache, headers, "/api/v1/storage/backup/pair/revoke", request, 20, true).await
}
pub(super) async fn backups_pair_copy_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(body): Json<serde_json::Value>) -> Response {
    let request = serde_json::json!({"mac":body.get("mac")});
    backups_pair_forward(&state.attendance_cache, headers, "/api/v1/storage/backup/pair/copy-now", request, 45, true).await
}
pub(super) async fn backups_box_drives_eject_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(body): Json<serde_json::Value>) -> Response {
    backups_pair_forward(&state.attendance_cache, headers, "/api/v1/network/ruyi-road-relay/eject-the-backup-drive-of-one-ruyi-seat-by-its-mac", serde_json::json!({"mac":body.get("mac")}), 60, true).await
}
pub(super) async fn backups_box_drives_route(body: Bytes) -> Response {
    const MAX_TARGETS: usize = 16;
    let macs = if body.is_empty() {
        None
    } else {
        let Ok(Value::Object(mut request)) = serde_json::from_slice::<Value>(&body) else {
            return backblaze_error(StatusCode::BAD_REQUEST, "expected a JSON object");
        };
        request.remove("macs")
    };

    const PATH: &str = "/api/v1/network/ruyi-road-relay/read-the-backup-drive-card-of-one-ruyi-seat-or-of-every-seat-by-its-mac-or-every";
    let read = |target: String| caduceus_http_json_with_attendance_and_document_timeout(
        "POST", PATH, serde_json::json!({"target": target}), None, None, Duration::from_secs(75),
    );
    let Some(macs) = macs else {
        return backups_pair_response(read("every".into()).await);
    };
    let Value::Array(macs) = macs else {
        return backblaze_error(StatusCode::BAD_REQUEST, "macs must be an array");
    };
    let mut targets = Vec::new();
    for mac in macs {
        let Some(mac) = mac.as_str().and_then(|mac| super::canonical_network_note_mac(mac.trim())) else {
            return backblaze_error(StatusCode::BAD_REQUEST, "macs must contain valid MAC addresses");
        };
        if !targets.contains(&mac) {
            if targets.len() == MAX_TARGETS {
                return backblaze_error(StatusCode::BAD_REQUEST, "too many box drive targets");
            }
            targets.push(mac);
        }
    }

    let mut answers = Vec::new();
    let mut seat = Value::Null;
    let mut failure = None;
    let mut observed = targets.is_empty();
    for reply in join_all(targets.into_iter().map(read)).await {
        if reply.ok {
            let body = &reply.body;
            if let Some(rows) = body.get("answers").and_then(Value::as_array) {
                observed = true;
                answers.extend(rows.iter().cloned());
                if seat.is_null() {
                    seat = body.get("seat").cloned().unwrap_or_default();
                }
                continue;
            }
        }
        if failure.is_none() {
            failure = Some(if reply.ok {
                backblaze_error(StatusCode::BAD_GATEWAY, "box drive answers unavailable")
            } else {
                backups_pair_response(reply)
            });
        }
    }
    if !observed {
        return failure.unwrap_or_else(|| backblaze_error(StatusCode::BAD_GATEWAY, "box drive answers unavailable"));
    }
    let mut body = serde_json::json!({"ok": true, "answers": answers, "seat": seat});
    backups_scrub(&mut body);
    Json(body).into_response()
}
pub(super) async fn backups_box_drives_verify_route() -> Response {
    const PATH: &str = "/api/v1/network/ruyi-road-relay/verify-the-backup-drive-legitimacy-of-one-ruyi-seat-or-of-every-seat-by-its-mac-or-every";
    let reply = caduceus_http_json_with_attendance_and_document_timeout(
        "POST", PATH, serde_json::json!({"target": "every"}), None, None, Duration::from_secs(45)
    ).await;
    backups_pair_response(reply)
}
pub(super) async fn backups_folders_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(body): Json<serde_json::Value>) -> Response {
    backblaze_readback_response(admin_fragment_caduceus_json_request(&state.attendance_cache, &headers, "POST", "/api/v1/storage/nas/list", body).await)
}
pub(super) async fn backups_skip_check_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(body): Json<serde_json::Value>) -> Response {
    backblaze_readback_response(admin_fragment_caduceus_json_request(&state.attendance_cache, &headers, "POST", "/api/v1/storage/backup/forgejo/skip-check", body).await)
}

fn backblaze_error(status: StatusCode, reason: &str) -> Response {
    (status, Json(serde_json::json!({"ok": false, "reason": reason}))).into_response()
}
fn backblaze_readback_response(readback: CaduceusHttpReadback) -> Response {
    let status = StatusCode::from_u16(readback.status).ok().filter(|s| readback.ok || s.is_client_error() || s.is_server_error())
        .unwrap_or_else(|| if readback.ok { StatusCode::OK } else { mutation_response_status(&readback) });
    let mut body = readback.body;
    if !readback.ok && body.get("reason").is_none() {
        if let Some(object) = body.as_object_mut() { object.insert("ok".into(), false.into()); object.insert("reason".into(), readback.first_missing_signal.into()); }
    }
    (status, Json(body)).into_response()
}
fn backblaze_redact_credentials(value: &mut serde_json::Value, key: &str, secret: &str) {
    match value {
        serde_json::Value::String(text) => {
            *text = text.replace(secret, REDACTED).replace(key, REDACTED);
        }
        serde_json::Value::Array(values) => for value in values { backblaze_redact_credentials(value, key, secret); },
        serde_json::Value::Object(values) => {
            let old = std::mem::take(values);
            for (field, mut value) in old {
                let name = field.replace(secret, REDACTED).replace(key, REDACTED);
                if matches!(field.as_str(), "keyId" | "key_id" | "applicationKey" | "application_key") { value = REDACTED.into(); }
                else { backblaze_redact_credentials(&mut value, key, secret); }
                values.insert(name, value);
            }
        }
        _ => {}
    }
}

pub(crate) async fn invalidate_backblaze_cache() {
    let mut cache = backblaze_cache().lock().await;
    *cache = BackblazeCache { generation: cache.generation.wrapping_add(1), ..Default::default() };
}
async fn backup_schedule(id: &str) -> Result<ScheduleRead, CaduceusHttpReadback> {
    backup_schedule_read(id, false).await
}
async fn backup_schedule_read(id: &str, fresh: bool) -> Result<ScheduleRead, CaduceusHttpReadback> {
    let generation = {
        let mut cache = backblaze_cache().lock().await;
        cache.schedules.retain(|(time, name, _)| time.elapsed() < BACKBLAZE_CACHE_TTL && !(fresh && name == id));
        if let Some((_, _, read)) = cache.schedules.iter().find(|(_, name, _)| name == id) {
            return Ok(read.clone());
        }
        cache.generation
    };
    let receipt = caduceus_http_json("POST", BACKUP_SCHEDULE_STATUS, serde_json::json!({"id":id}), None).await;
    if !receipt.ok { return Err(receipt); }
    let payload = &receipt.body;
    let envelope = payload.pointer("/schedule/envelope").filter(|value| value.is_object()).cloned();
    let paused = envelope.as_ref().and_then(|value| value.pointer("/schedule/paused")).filter(|value| value.is_object()).cloned();
    let row = if payload.get("schedule") == Some(&serde_json::Value::Null) { None } else if let Some(schedule) = payload.get("schedule").and_then(serde_json::Value::as_object) { let field = |name: &str| schedule.get(name).cloned().unwrap_or(serde_json::Value::Null); let fire = payload.get("last_fire").filter(|v|v.is_object()).map(|v|serde_json::json!({"state":v.get("state"),"trigger":v.get("trigger"),"started_at":v.get("started_at"),"finished_at":v.get("finished_at"),"duration_ms":v.get("duration_ms"),"first_missing_signal":crate::bands::caduceus::caduceus_body_signal(v),"reason":v.get("reason")})); Some(serde_json::json!({"schedule":{"enabled":field("enabled"),"frequency":field("frequency"),"time":field("time"),"weekday":field("weekday"),"calendar":field("calendar"),"paused":paused},"next_fire":payload.get("next_fire"),"last_fire":fire})) } else { return Err(CaduceusHttpReadback {ok:false,status:503,path:receipt.path,body:serde_json::json!({"ok":false,"reason":"schedule status unavailable"}),first_missing_signal:"schedule status unavailable".into()}); };
    let read = (row, envelope);
    let mut cache = backblaze_cache().lock().await;
    if cache.generation == generation {
        cache.schedules.retain(|(_, name, _)| name != id);
        if cache.schedules.len() >= 256 { cache.schedules.remove(0); }
        cache.schedules.push((Instant::now(), id.to_owned(), read.clone()));
    }
    Ok(read)
}
fn backup_id(bucket: &str) -> String { format!("backblaze-{bucket}") }
async fn backup_schedule_fresh(id: &str) -> Result<ScheduleRead, CaduceusHttpReadback> {
    backup_schedule_read(id, true).await
}

fn backup_schedule_response(mut receipt: CaduceusHttpReadback) -> Response {
    // A successful HTTP exchange still needs an explicit receipt verdict.
    if receipt.ok {
        const OK_UNOBSERVED: &str = "caduceus-schedule-ok-unobserved";
        let ok = receipt.body.get("ok").and_then(serde_json::Value::as_bool);
        let Some(object) = receipt.body.as_object_mut() else {
            return backblaze_error(StatusCode::SERVICE_UNAVAILABLE, OK_UNOBSERVED);
        };
        receipt.ok = ok == Some(true);
        object.insert("ok".into(), receipt.ok.into());
        if ok.is_none() {
            receipt.first_missing_signal = OK_UNOBSERVED.into();
            object.insert("reason".into(), OK_UNOBSERVED.into());
        }
    }
    backblaze_readback_response(receipt)
}
async fn backup_schedule_save(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap, body: &serde_json::Value) -> Response {
    let Some(id) = body.get("schedule_id").and_then(serde_json::Value::as_str) else { return backblaze_error(StatusCode::BAD_REQUEST, "schedule id is required"); };
    let is_nas = id == "nas-sync";
    let bucket = if is_nas { None } else { id.strip_prefix("backblaze-") };
    if !is_nas {
        let Some(name) = bucket else { return backblaze_error(StatusCode::BAD_REQUEST, "unknown backup job"); };
        let configured = backblaze_config_value().await.ok().and_then(|config| backblaze_bucket(&config, name)).is_some();
        if !configured { return backblaze_error(StatusCode::BAD_REQUEST, "bucket not configured"); }
    }
    let frequency = body.get("frequency").and_then(serde_json::Value::as_str).unwrap_or("");
    if !matches!(frequency, "manual" | "daily" | "weekly") { return backblaze_error(StatusCode::BAD_REQUEST, "invalid frequency"); }
    let time = body.get("time").and_then(serde_json::Value::as_str).unwrap_or("");
    let bytes = time.as_bytes();
    if frequency != "manual" && (bytes.len()!=5 || bytes[2]!=b':' || !bytes.iter().enumerate().all(|(i,b)| i==2 || b.is_ascii_digit()) || &time[..2]>"23" || &time[3..]>"59") { return backblaze_error(StatusCode::BAD_REQUEST, "invalid time"); }
    let weekday = if frequency == "weekly" { match body.get("weekday").and_then(serde_json::Value::as_str) { Some(day) if matches!(day, "Mon"|"Tue"|"Wed"|"Thu"|"Fri"|"Sat"|"Sun") => serde_json::json!(day), _ => return backblaze_error(StatusCode::BAD_REQUEST, "invalid weekday") } } else { serde_json::Value::Null };
    let calendar = serde_json::json!({"frequency":frequency, "time":time,"weekday":weekday});
    let (current,kernel) = match backup_schedule_fresh(id).await { Ok(v) => v, Err(e) => return backblaze_readback_response(e) };
    if is_nas && current.is_none() {
        let drives = caduceus_http_json_with_attendance_and_document_timeout(
            "POST", "/api/v1/storage/nas/drives", serde_json::json!({}), None, None, Duration::from_secs(28)
        ).await;
        let Some(rows) = drives.body.get("drives").and_then(serde_json::Value::as_array).filter(|_| drives.ok) else {
            return backblaze_error(StatusCode::SERVICE_UNAVAILABLE, "The drives could not be read. Nothing was changed.");
        };
        if !rows.iter().any(|drive| drive.get("role").and_then(serde_json::Value::as_str) == Some("backup") && drive.get("present").and_then(serde_json::Value::as_bool) == Some(true)) {
            return backblaze_error(StatusCode::CONFLICT, "There is no backup drive in this HomeServer to schedule. Nothing was changed.");
        }
    }
    let enabled = frequency != "manual" && body.get("enabled").and_then(serde_json::Value::as_bool).unwrap_or(true);
    let reseat = current.is_some() && kernel.as_ref().and_then(|v|v.get("intent_id")).and_then(serde_json::Value::as_str) != Some("coronatio-backups");
    if current.is_none() || reseat {
        let Some(timestamp) = body.get("timestamp").and_then(serde_json::Value::as_str) else { return backblaze_error(StatusCode::BAD_REQUEST, "timestamp is required"); };
        let mut schedule = serde_json::json!({"schedule_id":id,"enabled":false});
        if reseat {
            let job = kernel.as_ref().and_then(|v|v.pointer("/schedule/job"));
            let valid = job.filter(|v| ["band", "action"].iter().all(|key| v.get(key).and_then(serde_json::Value::as_str).is_some_and(|s| !s.trim().is_empty())));
            let Some(job) = valid else { return backblaze_error(StatusCode::BAD_REQUEST, "this backup's job could not be read; nothing was changed"); };
            schedule["job"] = job.clone();
            if let Some(needs) = kernel.as_ref().and_then(|v|v.pointer("/schedule/needs")) { schedule["needs"] = needs.clone(); }
        } else if is_nas {
            schedule["job"] = serde_json::json!({"band":"storage/backup/nas-sync","action":"sync"});
        } else {
            schedule["job"] = serde_json::json!({"band":"storage/backup/backblaze/bucket-run","action":"run","payload":{"bucket":bucket}});
        }
        let envelope = serde_json::json!({"schema":"caduceus.pid2.schedule.v1","intent_id":"coronatio-backups","transition":"register","version":"1.0.0","timestamp":timestamp,"schedule":schedule});
        let receipt = backblaze_act(attendance_cache, headers, BACKUP_SCHEDULE_REGISTER, envelope).await;
        let ok = receipt.ok && receipt.body.get("ok").and_then(serde_json::Value::as_bool) == Some(true);
        if !ok || frequency == "manual" { return backup_schedule_response(receipt); }
    }
    let mut update = serde_json::json!({"schedule_id":id,"enabled":enabled});
    if frequency != "manual" { update["calendar"] = calendar; }
    backup_schedule_response(backblaze_act(attendance_cache, headers, BACKUP_SCHEDULE_UPDATE, update).await)
}
async fn backblaze_act(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap, path: &str, body: serde_json::Value) -> CaduceusHttpReadback {
    let result = caduceus_actuate_json(&mutation_authority(attendance_cache), headers, path, body).await;
    if result.ok { invalidate_backblaze_cache().await; }
    result
}
fn backblaze_bucket_identifier(row: &serde_json::Value) -> Result<&str, String> {
    let name = row.get("bucket").and_then(serde_json::Value::as_str).ok_or("bucket row must include a string identifier")?;
    if name.trim() != name || name.is_empty() || name.contains('/') { return Err("bucket identifier is invalid".into()); }
    Ok(name)
}
async fn backblaze_config_value() -> Result<serde_json::Value, String> {
    let (_, root) = load_homeserver_json_sync().await?;
    let root = root.as_object().ok_or("backblaze config is unavailable")?;
    let Some(tabs) = root.get("tabs") else { return Ok(serde_json::json!({"buckets":[]})); };
    let tabs = tabs.as_object().ok_or("backblaze config is unavailable")?;
    let Some(backblaze) = tabs.get("backblaze") else { return Ok(serde_json::json!({"buckets":[]})); };
    let backblaze = backblaze.as_object().ok_or("backblaze config is unavailable")?;
    let Some(config) = backblaze.get("config") else { return Ok(serde_json::json!({"buckets":[]})); };
    let mut config = config.as_object().ok_or("backblaze config must be an object")?.clone();
    if !config.contains_key("buckets") {
        if let Some(bucket) = config.get("bucket") {
            let mut row = serde_json::Map::new(); row.insert("bucket".into(), bucket.clone());
            for field in ["prefix", "items", "managers"] { if let Some(value) = config.get(field) { row.insert(field.into(), value.clone()); } }
            if !row.contains_key("items") { if let Some(paths) = config.get("paths").and_then(serde_json::Value::as_array) { row.insert("items".into(), paths.iter().map(|p| serde_json::json!({"path":p})).collect()); } }
            config.insert("buckets".into(), serde_json::json!([row]));
        } else { config.insert("buckets".into(), serde_json::json!([])); }
    }
    let rows = config.get_mut("buckets").and_then(serde_json::Value::as_array_mut).ok_or("buckets must be an array")?;
    for row in rows {
        backblaze_bucket_identifier(row)?;
        if let Some(object) = row.as_object_mut() { object.remove("encrypted"); }
        if let Some(forgejo) = row.get_mut("managers").and_then(|v| v.get_mut("forgejo")).and_then(serde_json::Value::as_object_mut) {
            if !forgejo.contains_key("skip") { forgejo.insert("skip".into(), serde_json::json!([])); }
        }
    }
    config.remove("encrypted");
    Ok(serde_json::Value::Object(config))
}
fn backblaze_bucket_rows(config: &serde_json::Value) -> Result<&[serde_json::Value], String> {
    config.get("buckets").and_then(serde_json::Value::as_array).map(Vec::as_slice).ok_or_else(|| "buckets must be an array".into())
}
fn backblaze_bucket(config: &serde_json::Value, name: &str) -> Option<serde_json::Value> {
    backblaze_bucket_rows(config).ok()?.iter().find(|v| v.get("bucket").and_then(serde_json::Value::as_str) == Some(name)).cloned()
}
fn forgejo_skip(value: Option<&serde_json::Value>) -> Result<Vec<String>, String> {
    let Some(value) = value else { return Ok(Vec::new()); };
    let values = value.as_array().ok_or("forgejo skip must be an array")?;
    let mut result = Vec::new();
    for value in values {
        let text = value.as_str().ok_or_else(|| format!("invalid forgejo skip entry: {value}"))?.trim();
        let parts: Vec<&str> = text.split('/').collect();
        if parts.len() > 2 || parts.iter().any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))) { return Err(format!("invalid forgejo skip entry: {text}")); }
        if result.iter().any(|v| v == text) { return Err(format!("duplicate forgejo skip entry: {text}")); }
        result.push(text.to_owned());
    }
    Ok(result)
}
fn backblaze_save_body(row: &serde_json::Value) -> Result<serde_json::Value, String> {
    let bucket = backblaze_bucket_identifier(row)?;
    let items = row.get("items").and_then(serde_json::Value::as_array).ok_or("bucket item list is unknown")?;
    let mut normalized_items = Vec::new();
    for item in items {
        let path = item.get("path").and_then(serde_json::Value::as_str).ok_or("bucket item path is unknown")?;
        if path.trim() != path || !path.starts_with('/') { return Err("bucket item path is incomplete or unsafe".into()); }
        normalized_items.push(item.clone());
    }
    let forgejo = row.get("managers").and_then(|v| v.get("forgejo")).and_then(serde_json::Value::as_object).ok_or("bucket manager configuration is unknown")?;
    forgejo.get("localNas").and_then(serde_json::Value::as_bool).ok_or("bucket manager flags are unknown")?;
    forgejo.get("backblazeBackup").and_then(serde_json::Value::as_bool).ok_or("bucket manager flags are unknown")?;
    let skip = forgejo_skip(forgejo.get("skip"))?;
    let mut managers = row.get("managers").cloned().ok_or("bucket manager configuration is unknown")?;
    managers["forgejo"]["skip"] = serde_json::json!(skip);
    Ok(serde_json::json!({"bucket":bucket,"items":normalized_items,"managers":managers}))
}
async fn backblaze_config_response() -> Response {
    match backblaze_config_value().await {
        Ok(config) => (StatusCode::OK, Json(serde_json::json!({"buckets":config["buckets"]}))).into_response(),
        Err(reason) => backblaze_error(StatusCode::SERVICE_UNAVAILABLE, &reason),
    }
}
pub(super) async fn backblaze_buckets_get_route() -> Response { backblaze_config_response().await }
pub(super) async fn backblaze_config_get_route() -> Response { backblaze_config_response().await }
pub(super) async fn backblaze_items_get_route(Path(bucket): Path<String>) -> Response {
    match backblaze_config_value().await {
        Ok(config) => match backblaze_bucket(&config, &bucket) { Some(row) => (StatusCode::OK, Json(row)).into_response(), None => backblaze_error(StatusCode::NOT_FOUND, "bucket not configured") },
        Err(reason) => backblaze_error(StatusCode::SERVICE_UNAVAILABLE, &reason),
    }
}
pub(super) async fn backblaze_bucket_post_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(body): Json<serde_json::Value>) -> Response {
    let bucket = match backblaze_bucket_identifier(&body) { Ok(v) => v.to_owned(), Err(e) => return backblaze_error(StatusCode::BAD_REQUEST, &e) };
    let config = match backblaze_config_value().await { Ok(v) => v, Err(e) => return backblaze_error(StatusCode::SERVICE_UNAVAILABLE, &e) };
    let verb = if backblaze_bucket(&config, &bucket).is_some() { "bucket-credentials" } else { "bucket-add" };
    let path = format!("{BACKBLAZE_DOOR}/{verb}");
    let key = body.get("keyId").or_else(|| body.get("key_id")).and_then(serde_json::Value::as_str);
    let secret = body.get("applicationKey").or_else(|| body.get("application_key")).and_then(serde_json::Value::as_str);
    if key.is_none_or(str::is_empty) || secret.is_none_or(str::is_empty) { return backblaze_error(StatusCode::BAD_REQUEST, "credentials are required"); }
    let mut receipt = backblaze_act(&state.attendance_cache, &headers, &path, serde_json::json!({"actuator":format!("backblaze-{verb}"),"metadata":{"bucket":bucket,"keyId":key,"applicationKey":secret}})).await;
    backblaze_redact_credentials(&mut receipt.body, key.unwrap_or_default(), secret.unwrap_or_default());
    receipt.first_missing_signal = receipt.first_missing_signal.replace(secret.unwrap_or_default(), REDACTED).replace(key.unwrap_or_default(), REDACTED);
    backblaze_readback_response(receipt)
}
pub(super) async fn backblaze_bucket_verify_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Path(bucket): Path<String>) -> Response {
    backblaze_readback_response(backblaze_act(&state.attendance_cache, &headers, &format!("{BACKBLAZE_DOOR}/bucket-verify"), serde_json::json!({"actuator":"backblaze-bucket-verify","metadata":{"bucket":bucket}})).await)
}
pub(super) async fn backblaze_bucket_delete_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Path(bucket): Path<String>) -> Response {
    backblaze_readback_response(backblaze_act(&state.attendance_cache, &headers, &format!("{BACKBLAZE_DOOR}/bucket-remove"), serde_json::json!({"actuator":"backblaze-bucket-remove","metadata":{"bucket":bucket}})).await)
}
pub(super) async fn backblaze_item_post_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Path(bucket): Path<String>, Json(item): Json<serde_json::Value>) -> Response { backblaze_item_mutate(&state.attendance_cache, headers, bucket, item, "add").await }
pub(super) async fn backblaze_item_delete_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Path(bucket): Path<String>, Json(item): Json<serde_json::Value>) -> Response { backblaze_item_mutate(&state.attendance_cache, headers, bucket, item, "remove").await }
async fn backblaze_item_mutate(attendance_cache: &Arc<AttendanceCacheService>, headers: axum::http::HeaderMap, bucket: String, item: serde_json::Value, op: &str) -> Response {
    let Some(path) = item.get("path").and_then(serde_json::Value::as_str).filter(|p| p.trim() == *p && p.starts_with('/')) else { return backblaze_error(StatusCode::BAD_REQUEST, "path must be absolute"); };
    let mut readback = backblaze_act(attendance_cache, &headers, &format!("{BACKBLAZE_DOOR}/bucket-items/{op}"), serde_json::json!({"bucket":bucket,"path":path})).await;
    super::storage::storage_strip_envelopes(&mut readback.body);
    backblaze_readback_response(readback)
}
pub(super) async fn backblaze_config_post_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(body): Json<serde_json::Value>) -> Response {
    let Some(rows) = body.get("buckets").and_then(serde_json::Value::as_array) else { return backblaze_error(StatusCode::BAD_REQUEST, "buckets must be an array"); };
    let expected_rows = match body.get("expected") { None | Some(serde_json::Value::Null) => None, Some(value) => match value.as_array() { Some(values) => Some(values), _ => return backblaze_error(StatusCode::BAD_REQUEST, "expected bucket state is incomplete") } };
    let mut changes = Vec::new(); let mut names = std::collections::HashSet::new();
    for row in rows {
        let mut save = match backblaze_save_body(row) { Ok(v) => v, Err(e) => return backblaze_error(StatusCode::BAD_REQUEST, &e) };
        let name = save["bucket"].as_str().unwrap_or_default();
        if !names.insert(name.to_owned()) { return backblaze_error(StatusCode::BAD_REQUEST, "duplicate bucket"); }
        if let Some(expected_rows) = expected_rows {
            let mut matching = expected_rows.iter().filter(|v| v.get("bucket").and_then(serde_json::Value::as_str) == Some(name));
            let Some(expected) = matching.next() else { return backblaze_error(StatusCode::BAD_REQUEST, "expected bucket state is incomplete"); };
            if matching.next().is_some() { return backblaze_error(StatusCode::BAD_REQUEST, "duplicate expected bucket"); }
            save["expected"] = expected.clone();
        }
        changes.push(save);
    }
    let mut last = None; let mut applied: Vec<String> = Vec::new();
    for body in changes {
        let name = body.get("bucket").and_then(serde_json::Value::as_str).unwrap_or_default().to_owned();
        let receipt = backblaze_act(&state.attendance_cache, &headers, &format!("{BACKBLAZE_DOOR}/bucket-save"), serde_json::json!({"actuator":"backblaze-bucket-save","metadata":body})).await;
        if !receipt.ok {
            let mut receipt = receipt;
            if let Some(object) = receipt.body.as_object_mut() { object.insert("appliedBuckets".into(), serde_json::json!(applied)); }
            return backblaze_readback_response(receipt);
        }
        applied.push(name);
        last = Some(receipt);
    }
    match last { Some(receipt) => backblaze_readback_response(receipt), None => (StatusCode::OK, Json(serde_json::json!({"ok":true}))).into_response() }
}
pub(super) async fn backblaze_run_bucket_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Path(bucket): Path<String>) -> Response {
    backup_run(&state.attendance_cache, &headers, &backup_id(&bucket), Some(&bucket)).await
}
async fn backup_run(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap, id: &str, bucket: Option<&str>) -> Response {
    match backup_schedule_fresh(id).await {
        Ok((Some(_),_)) => backup_schedule_response(backblaze_act(attendance_cache, headers, BACKUP_SCHEDULE_RUN, serde_json::json!({"schedule_id":id})).await),
        Ok((None,_)) => match bucket { Some(bucket) => backblaze_readback_response(backblaze_act(attendance_cache, headers, &format!("{BACKBLAZE_DOOR}/bucket-run"), serde_json::json!({"actuator":"backblaze-bucket-run","metadata":{"bucket":bucket}})).await), None => backblaze_error(StatusCode::NOT_FOUND, "NAS schedule is not registered") },
        Err(e) => backblaze_readback_response(e),
    }
}
pub(super) async fn backblaze_run_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(body): Json<serde_json::Value>) -> Response {
    if body.get("action").and_then(serde_json::Value::as_str) == Some("schedule-save") { return backup_schedule_save(&state.attendance_cache, &headers, &body).await; }
    if body.get("schedule_id").and_then(serde_json::Value::as_str) == Some("nas-sync") { return backup_run(&state.attendance_cache, &headers, "nas-sync", None).await; }
    let bucket = match body.get("bucket") {
        Some(value) => match value.as_str() { Some(v) => v.to_owned(), None => return backblaze_error(StatusCode::BAD_REQUEST, "bucket must be a string") },
        None => match backblaze_config_value().await.and_then(|v| backblaze_bucket_rows(&v).map(|rows| rows.first().and_then(|r| r.get("bucket")).and_then(serde_json::Value::as_str).map(str::to_owned))) {
            Ok(Some(v)) => v, Ok(None) => return backblaze_error(StatusCode::BAD_REQUEST, "no bucket configured"), Err(e) => return backblaze_error(StatusCode::SERVICE_UNAVAILABLE, &e),
        },
    };
    if body.get("plan").and_then(serde_json::Value::as_bool) == Some(true) { return backblaze_readback_response(backblaze_act(&state.attendance_cache, &headers, "/api/v1/storage/backup/forgejo/backup-b2/plan", serde_json::json!({"bucket":bucket})).await); }
    backup_run(&state.attendance_cache, &headers, &backup_id(&bucket), Some(&bucket)).await
}
async fn backblaze_status_rows() -> Result<Vec<BackblazeStatusRow>, CaduceusHttpReadback> {
    let generation = {
        let cache = backblaze_cache().lock().await;
        if let Some((time, rows)) = &cache.status {
            if time.elapsed() < BACKBLAZE_CACHE_TTL { return Ok(rows.clone()); }
        }
        cache.generation
    };
    let receipt = caduceus_http("GET", &format!("{BACKBLAZE_DOOR}/status")).await;
    if !receipt.ok { return Err(receipt); }
    let Some(values) = receipt.body.get("buckets").and_then(serde_json::Value::as_array) else { return Err(CaduceusHttpReadback { ok:false, status:503, path:receipt.path, body:serde_json::json!({"ok":false,"reason":"backup status unavailable"}), first_missing_signal:"backup status unavailable".into() }); };
    if values.len() > 256 { return Err(CaduceusHttpReadback { ok:false, status:503, path:receipt.path, body:serde_json::json!({"ok":false,"reason":"too many backup status rows"}), first_missing_signal:"too many backup status rows".into() }); }
    let mut rows = Vec::new();
    for value in values {
        let Some(bucket) = value.get("bucket").and_then(serde_json::Value::as_str) else { return Err(CaduceusHttpReadback {ok:false,status:503,path:receipt.path,body:serde_json::json!({"ok":false,"reason":"invalid backup status row"}),first_missing_signal:"invalid backup status row".into()}); };
        let Some(running) = value.get("running").and_then(serde_json::Value::as_bool) else { return Err(CaduceusHttpReadback {ok:false,status:503,path:receipt.path,body:serde_json::json!({"ok":false,"reason":"invalid backup status row"}),first_missing_signal:"invalid backup status row".into()}); };
        rows.push(BackblazeStatusRow {bucket:bucket.to_owned(), running, last_run_at:value.get("last_run_at").cloned().filter(|v| v.is_number() || v.is_string()), last_run_ok:value.get("last_run_ok").and_then(serde_json::Value::as_bool), connected:value.get("connected").and_then(serde_json::Value::as_bool)});
    }
    let mut cache = backblaze_cache().lock().await;
    if cache.generation == generation {
        cache.status = Some((Instant::now(), rows.clone()));
    }
    Ok(rows)
}
pub(super) async fn backblaze_status_route() -> Response {
    let config = match backblaze_config_value().await { Ok(v) => v, Err(e) => return backblaze_error(StatusCode::SERVICE_UNAVAILABLE, &e) };
    let statuses = match backblaze_status_rows().await { Ok(v) => v, Err(e) => return backblaze_readback_response(e) };
    let mut buckets = match backblaze_bucket_rows(&config) { Ok(v) => v.to_vec(), Err(e) => return backblaze_error(StatusCode::SERVICE_UNAVAILABLE, &e) };
    for row in &mut buckets {
        let name = match backblaze_bucket_identifier(row) { Ok(v) => v.to_owned(), Err(e) => return backblaze_error(StatusCode::SERVICE_UNAVAILABLE, &e) };
        let status = statuses.iter().find(|s| s.bucket == name);
        row["status"] = status.map(|s| serde_json::json!({"running":s.running,"last_run_at":s.last_run_at,"last_run_ok":s.last_run_ok})).unwrap_or(serde_json::Value::Null);
        row["connected"] = status.and_then(|s| s.connected).into();
    }
    let running = statuses.iter().any(|s| s.running);
    let last = statuses.iter().filter(|s| s.last_run_at.as_ref().and_then(serde_json::Value::as_i64).is_some()).max_by_key(|s| s.last_run_at.as_ref().and_then(serde_json::Value::as_i64));
    let names = buckets.iter().map(|bucket| bucket["bucket"].as_str().unwrap_or_default());
    let ids: Vec<_> = names.clone().map(backup_id).collect();
    let (schedules, nas) = tokio::join!(
        join_all(ids.iter().map(|id| backup_schedule(id))),
        backup_schedule("nas-sync"),
    );
    let mut jobs = Vec::new();
    for ((name, id), schedule) in names.zip(&ids).zip(schedules) {
        let row = match schedule { Ok((row,_)) => row, Err(e) => return backblaze_readback_response(e) };
        jobs.push(serde_json::json!({"kind":"backblaze","bucket":name,"schedule_id":id,"pid2":row}));
    }
    match nas {
        Ok((Some(row),_)) => jobs.push(serde_json::json!({"kind":"nas","bucket":null,"schedule_id":"nas-sync","pid2":row})),
        Ok((None,_)) => {}, Err(e) => return backblaze_readback_response(e),
    }
    (StatusCode::OK, Json(serde_json::json!({"ok":true,"buckets":buckets,"jobs":jobs,"running":running,"last_run_at":last.and_then(|s|s.last_run_at.clone()),"last_run_ok":last.and_then(|s|s.last_run_ok)}))).into_response()
}
#[derive(Debug, Deserialize)]
pub(super) struct BackblazeSnapshotsQuery { bucket: Option<String> }
pub(super) async fn backblaze_snapshots_route(Query(query): Query<BackblazeSnapshotsQuery>) -> Response {
    let Some(bucket) = query.bucket.filter(|b| !b.is_empty()) else { return backblaze_error(StatusCode::BAD_REQUEST, "bucket is required"); };
    let (cached, generation) = {
        let cache = backblaze_cache().lock().await;
        let cached = cache.snapshots.as_ref()
            .filter(|(time, name, _)| *name == bucket && time.elapsed() < BACKBLAZE_CACHE_TTL)
            .map(|(_, _, read)| read.clone());
        (cached, cache.generation)
    };
    let (rows, errors) = if let Some(rows) = cached { rows } else {
        let encoded: String = url::form_urlencoded::byte_serialize(bucket.as_bytes()).collect();
        let receipt = caduceus_http("GET", &format!("{BACKBLAZE_DOOR}/snapshots?bucket={encoded}")).await;
        if !receipt.ok { return backblaze_readback_response(receipt); }
        let Some(values) = receipt.body.get("snapshots").and_then(serde_json::Value::as_array) else { return backblaze_error(StatusCode::SERVICE_UNAVAILABLE, "snapshots unavailable"); };
        if values.len() > 512 { return backblaze_error(StatusCode::SERVICE_UNAVAILABLE, "too many snapshots"); }
        let mut rows = Vec::new();
        for value in values {
            let (Some(id), Some(time)) = (value.get("id").and_then(serde_json::Value::as_str), value.get("time").and_then(serde_json::Value::as_str)) else { return backblaze_error(StatusCode::SERVICE_UNAVAILABLE, "invalid snapshot row"); };
            let fields = |name: &str| -> Option<Vec<String>> { match value.get(name) { None | Some(serde_json::Value::Null) => Some(vec![]), Some(v) => v.as_array()?.iter().map(|v|v.as_str().map(str::to_owned)).collect() } };
            let (Some(paths), Some(tags)) = (fields("paths"),fields("tags")) else { return backblaze_error(StatusCode::SERVICE_UNAVAILABLE, "invalid snapshot paths or tags"); };
            rows.push(BackblazeSnapshot{id:id.to_owned(),time:time.to_owned(),paths,tags,bucket:value.get("bucket").and_then(serde_json::Value::as_str).map(str::to_owned)});
        }
        let mut errors = Vec::new();
        if let Some(values) = receipt.body.get("errors").filter(|v| !v.is_null()) {
            let Some(values) = values.as_array().filter(|v| v.len() <= 512) else { return backblaze_error(StatusCode::SERVICE_UNAVAILABLE, "invalid snapshot errors"); };
            for value in values {
                let bucket = match value.get("bucket") {
                    Some(Value::Null) => None,
                    Some(Value::String(bucket)) => Some(bucket.clone()),
                    _ => return backblaze_error(StatusCode::SERVICE_UNAVAILABLE, "invalid snapshot error"),
                };
                let (Some(step), Some(reason)) = (value["step"].as_str(), value["reason"].as_str()) else {
                    return backblaze_error(StatusCode::SERVICE_UNAVAILABLE, "invalid snapshot error");
                };
                errors.push(BackblazeSnapshotError { bucket, step: step.to_owned(), reason: reason.to_owned() });
            }
        }
        let mut cache = backblaze_cache().lock().await;
        if cache.generation == generation {
            cache.snapshots = Some((Instant::now(), bucket, (rows.clone(), errors.clone())));
        }
        (rows, errors)
    };
    let snapshots: Vec<_> = rows.into_iter().map(|row|serde_json::json!({"id":row.id,"time":row.time,"paths":row.paths,"tags":row.tags,"bucket":row.bucket})).collect();
    let errors: Vec<_> = errors.into_iter().map(|row|serde_json::json!({"bucket":row.bucket,"step":row.step,"reason":row.reason})).collect();
    (StatusCode::OK, Json(serde_json::json!({"ok":true,"snapshots":snapshots,"errors":errors}))).into_response()
}
