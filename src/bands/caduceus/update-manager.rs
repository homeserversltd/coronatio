use std::sync::Arc;
use std::time::Duration;
use crate::bands::caduceus_access::AttendanceCacheService;
use axum::extract::State;
use crate::bands::contracts::AppState;
use crate::bands::indicators::{invalidate_caduceus_stats_sample, invalidate_notifications_cache};
use super::transport::CaduceusHttpReadback;
use axum::Json;
use axum::body::Bytes;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use crate::bands::mutation_authority::{
    admin_fragment_caduceus_json_request, admin_fragment_caduceus_request,
    caduceus_actuate, caduceus_actuate_json, caduceus_actuate_json_with_timeout,
    caduceus_actuate_with_timeout, mutation_authority,
    mutation_response_status,
};
use crate::bands::shell::{face_stage_async, FaceStage};

const HARMONIA_ACTION_TIMEOUT: Duration = Duration::from_secs(600);

pub(crate) async fn caduceus_update_check_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> impl IntoResponse {
    let readback = caduceus_actuate_with_timeout(
        &mutation_authority(&state.attendance_cache),
        &headers,
        "/api/v1/appliance/harmonia-update-engine/verify-whether-a-harmonia-update-is-available-and-record-the-check",
        HARMONIA_ACTION_TIMEOUT,
    ).await;
    if readback.ok {
        invalidate_caduceus_stats_sample();
        invalidate_notifications_cache().await;
    }
    caduceus_mutation_response("update_check", readback)
}

pub(crate) async fn caduceus_update_now_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> impl IntoResponse {
    let readback = caduceus_actuate_with_timeout(
        &mutation_authority(&state.attendance_cache),
        &headers,
        "/api/v1/appliance/harmonia-update-engine/converge-this-appliance-to-the-latest-harmonia-sources-now",
        HARMONIA_ACTION_TIMEOUT,
    ).await;
    if readback.ok {
        invalidate_caduceus_stats_sample();
        invalidate_notifications_cache().await;
    }
    caduceus_mutation_response("update_now", readback)
}

pub(crate) async fn caduceus_update_service_status_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> impl IntoResponse {
    let path = "/api/v1/update/service/status";
    let readback = admin_fragment_caduceus_request(&state.attendance_cache, &headers, "GET", path).await;
    let status = mutation_response_status(&readback);
    let ok = readback.ok;
    let first_missing_signal = readback.first_missing_signal.clone();
    (
        status,
        Json(serde_json::json!({
            "ok": ok,
            "readback": readback,
            "first_missing_signal": crate::bands::caduceus::wire_receipt_signal(&first_missing_signal),
        })),
    )
}

pub(crate) async fn caduceus_update_service_toggle_route(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Json(body): Json<serde_json::Value>,
) -> impl IntoResponse {
    let path = "/api/v1/update/service/toggle";
    let readback = caduceus_actuate_json(
        &mutation_authority(&state.attendance_cache),
        &headers,
        path,
        body,
    ).await;
    let status = mutation_response_status(&readback);
    let ok = readback.ok;
    let first_missing_signal = readback.first_missing_signal.clone();
    (
        status,
        Json(serde_json::json!({
            "ok": ok,
            "accepted": ok,
            "route": "update_service_toggle",
            "readback": readback,
            "first_missing_signal": crate::bands::caduceus::wire_receipt_signal(&first_missing_signal),
        })),
    )
}

pub(crate) async fn update_manager_named_read(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap, path: &str) -> (StatusCode, Json<serde_json::Value>) {
    update_manager_named_read_with_body(attendance_cache, headers, path, serde_json::json!({})).await
}

async fn update_manager_named_read_with_body(
    attendance_cache: &Arc<AttendanceCacheService>,
    headers: &axum::http::HeaderMap,
    path: &str,
    body: serde_json::Value,
) -> (StatusCode, Json<serde_json::Value>) {
    let readback = admin_fragment_caduceus_json_request(attendance_cache, headers, "POST", path, body).await;
    let status = mutation_response_status(&readback);
    let ok = readback.ok;
    (status, Json(serde_json::json!({"ok": ok, "readback": readback})))
}

pub(crate) async fn update_manager_status(State(state): State<AppState>, headers: axum::http::HeaderMap) -> impl IntoResponse { update_manager_named_read(&state.attendance_cache, &headers, "/api/v1/appliance/harmonia-update-engine/read-the-harmonia-update-profile-state-and-route-presence").await }
pub(crate) async fn update_manager_modules(State(state): State<AppState>, headers: axum::http::HeaderMap) -> impl IntoResponse { update_manager_named_read(&state.attendance_cache, &headers, "/api/v1/appliance/harmonia-module-profile/list-all-modules-with-enabled-state-and-metadata").await }
pub(crate) async fn update_manager_history(State(state): State<AppState>, headers: axum::http::HeaderMap) -> impl IntoResponse { update_manager_named_read(&state.attendance_cache, &headers, "/api/v1/appliance/harmonia-update-engine/list-every-harmonia-update-history-entry").await }
pub(crate) async fn update_manager_interactables(State(state): State<AppState>, headers: axum::http::HeaderMap) -> impl IntoResponse { update_manager_named_read(&state.attendance_cache, &headers, "/api/v1/appliance/harmonia-pending-interactables/list-every-pending-harmonia-interactable").await }

fn update_manager_segment(id: &str) -> Option<String> {
    if id.is_empty() || id.len() > 512 || id.chars().any(char::is_control) { return None; }
    let mut encoded = String::new();
    for b in id.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'~') { encoded.push(b as char); }
        else { encoded.push_str(&format!("%{b:02X}")); }
    }
    Some(encoded)
}

async fn update_manager_mutation(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap, path: &str, body: Option<serde_json::Value>) -> (StatusCode, Json<serde_json::Value>) {
    let authority = mutation_authority(attendance_cache);
    let readback = match body {
        Some(body) => caduceus_actuate_json(&authority, headers, path, body).await,
        None => caduceus_actuate(&authority, headers, path).await,
    };
    let status = mutation_response_status(&readback);
    let ok = readback.ok;
    (status, Json(serde_json::json!({"ok": ok, "accepted": ok, "readback": readback})))
}

pub(crate) async fn update_manager_module(State(state): State<AppState>, headers: axum::http::HeaderMap, Path(id): Path<String>, Json(body): Json<serde_json::Value>) -> (StatusCode, Json<serde_json::Value>) {
    let Some(_) = update_manager_segment(&id) else { return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"ok":false}))); };
    let Some(enabled) = body.get("enabled").and_then(serde_json::Value::as_bool) else { return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"ok":false}))); };
    update_manager_mutation(&state.attendance_cache, &headers, "/api/v1/appliance/harmonia-module-profile/set-one-module-enabled-state-by-its-id", Some(serde_json::json!({"id":id,"state":if enabled { "on" } else { "off" }}))).await
}

pub(crate) async fn update_manager_module_mode_read(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Json(body): Json<serde_json::Value>,
) -> (StatusCode, Json<serde_json::Value>) {
    if !body.as_object().is_some_and(|fields| fields.is_empty()) {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"ok": false})));
    }
    if matches!(face_stage_async().await, FaceStage::Vault) {
        return (StatusCode::LOCKED, Json(serde_json::json!({"code": "face-stage-vault"})));
    }
    update_manager_mutation(&state.attendance_cache, &headers, "/api/v1/update/module-mode/read", Some(body)).await
}

pub(crate) async fn update_manager_module_mode_set(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Json(body): Json<serde_json::Value>,
) -> (StatusCode, Json<serde_json::Value>) {
    let valid = body.as_object().is_some_and(|fields| {
        if fields.len() != 2 { return false; }
        let module = fields.get("module").and_then(serde_json::Value::as_str);
        let mode = fields.get("mode").and_then(serde_json::Value::as_str);
        module.is_some_and(|id| {
            id.len() <= 64
                && id.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
                && id.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'))
        }) && matches!(mode, Some("safe" | "developer"))
    });
    if !valid {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"ok": false})));
    }
    if matches!(face_stage_async().await, FaceStage::Vault) {
        return (StatusCode::LOCKED, Json(serde_json::json!({"code": "face-stage-vault"})));
    }
    update_manager_mutation(&state.attendance_cache, &headers, "/api/v1/update/module-mode/set", Some(body)).await
}

pub(crate) async fn update_manager_schedule(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    body: Bytes,
) -> (StatusCode, Json<serde_json::Value>) {
    let bad_request = || (StatusCode::BAD_REQUEST, Json(serde_json::json!({"ok": false})));
    let Ok(body) = serde_json::from_slice::<serde_json::Value>(&body) else { return bad_request(); };
    let valid = match body.as_object() {
        Some(fields) if fields.is_empty() => true,
        Some(fields) if fields.len() == 1 => match fields.get("calendar") {
            Some(serde_json::Value::Null) => true,
            Some(serde_json::Value::String(calendar)) => {
                !calendar.is_empty() && calendar.len() <= 128 && !calendar.contains(['\r', '\n'])
            }
            _ => false,
        },
        _ => false,
    };
    if !valid { return bad_request(); }
    if matches!(face_stage_async().await, FaceStage::Vault) {
        return (StatusCode::LOCKED, Json(serde_json::json!({"code": "face-stage-vault"})));
    }
    update_manager_mutation(&state.attendance_cache, &headers, "/api/v1/update/schedule", Some(body)).await
}

pub(crate) async fn update_manager_interactable(State(state): State<AppState>, headers: axum::http::HeaderMap, Path((id, action)): Path<(String, String)>) -> (StatusCode, Json<serde_json::Value>) {
    let Some(_) = update_manager_segment(&id) else { return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"ok":false}))); };
    if !matches!(action.as_str(), "run" | "silence" | "unsilence") { return (StatusCode::NOT_FOUND, Json(serde_json::json!({"ok":false}))); }
    let path = match action.as_str() {
        "run" => "/api/v1/appliance/harmonia-pending-interactables/run-one-pending-harmonia-interactable-by-its-id",
        "silence" => "/api/v1/appliance/harmonia-pending-interactables/set-one-harmonia-interactable-silenced-on-by-its-id",
        "unsilence" => "/api/v1/appliance/harmonia-pending-interactables/set-one-harmonia-interactable-silenced-off-by-its-id",
        _ => unreachable!(),
    };
    let readback = caduceus_actuate_json_with_timeout(
        &mutation_authority(&state.attendance_cache), &headers, path,
        serde_json::json!({"id": id}), HARMONIA_ACTION_TIMEOUT,
    ).await;
    let status = mutation_response_status(&readback);
    let ok = readback.ok;
    (status, Json(serde_json::json!({"ok": ok, "accepted": ok, "readback": readback})))
}

fn caduceus_mutation_response(route: &str, readback: CaduceusHttpReadback) -> (StatusCode, Json<serde_json::Value>) {
    (
        mutation_response_status(&readback),
        Json(serde_json::json!({
            "ok": readback.ok,
            "accepted": readback.ok,
            "route": route,
            "readback": readback,
            "first_missing_signal": crate::bands::caduceus::wire_receipt_signal(&readback.first_missing_signal)
        })),
    )
}
