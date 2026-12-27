use axum::extract::State;
use crate::bands::contracts::AppState;
use axum::Json;
use axum::extract::Query;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use crate::bands::{indicators, load_trace, xenia_discovery};
use crate::bands::caduceus_access::{attendance_from_headers, document_incarnation_from_headers, AttendanceProof};
use crate::bands::contracts::{project_system_stats_admin, project_system_stats_guest, StatsSectionStale, StatsSnapshot};
use crate::bands::crown_law::{
    load_iris_facts_cached_status_sync, stats_caduceus_snapshot, stats_identity_roster_cached, stats_kea_leases_cached,
};
use crate::bands::iris::{IrisFacts, Session};
use crate::bands::router_readback::session_projection_from_headers;
use serde::Deserialize;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::response::sse::{Event, KeepAlive, Sse};
use futures_util::{stream, StreamExt};
use std::{collections::HashMap, convert::Infallible, sync::{atomic::{AtomicBool, Ordering}, Arc, RwLock}, time::Instant};
use tokio::sync::{broadcast, mpsc};
use tokio::time::interval;

pub(crate) const STATS_INTERVAL_SECONDS: u64 = 2;
// Attendance freshness is not a transport lease. Revalidate without touching
// the attendance, and fail to guest on any refusal.
pub(crate) const STREAM_ATTENDANCE_RECHECK: Duration = Duration::from_secs(10);
const PULSE_KEEP_ALIVE_SECONDS: u64 = 10;

#[derive(Clone)]
pub(crate) struct HeldStats {
    pub(crate) stats: serde_json::Value,
    pub(crate) stats_at: Option<Instant>,
    pub(crate) sampled_at: u64,
    pub(crate) stats_first_missing_signal: String,
    pub(crate) stats_last_missed_at: Option<u64>,
    pub(crate) stats_stale_sections: Vec<String>,
    pub(crate) stats_sample_id: Option<String>,
    pub(crate) stats_generation: u64,
    revision: u64,
    section_at: HashMap<String, Instant>,
}
#[derive(Clone)]
pub(crate) struct StatsCurrentObservation {
    pub(crate) body: serde_json::Value,
    pub(crate) sampled_at: u64,
    pub(crate) sample_age_ms: Option<u64>,
    pub(crate) section_sample_age_ms: HashMap<String, u64>,
    pub(crate) stale_sections: Vec<String>,
    pub(crate) first_missing_signal: String,
    pub(crate) last_missed_at: Option<u64>,
}
fn unix_millis_now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis().min(u64::MAX as u128) as u64 }
fn has_caduceus_stats_fields(body: &serde_json::Value) -> bool {
    fn has_value(value: Option<&serde_json::Value>, keys: &[&str]) -> bool {
        value.and_then(serde_json::Value::as_object).is_some_and(|object| keys.iter().any(|key| object.get(*key).is_some_and(|field| !field.is_null())))
    }
    fn has_array(value: Option<&serde_json::Value>, key: &str) -> bool {
        value.and_then(|value| value.get(key)).and_then(serde_json::Value::as_array).is_some()
    }
    has_value(body.get("load"), &["one", "five", "fifteen"])
        || has_value(body.get("memory"), &["MemTotal", "MemAvailable", "SwapTotal", "SwapFree", "usedBytes", "usedBytesSwap"])
        || body.pointer("/temperature/celsius").is_some_and(|value| !value.is_null())
        || has_value(body.get("network"), &["receivedBytes", "sentBytes"])
        || has_array(body.get("network"), "interfaces")
        || has_value(body.get("tcp"), &["established", "listen"])
        || has_array(body.get("disk"), "usage")
        || has_array(body.get("disk"), "io")
        || body.get("processes").and_then(serde_json::Value::as_array).is_some()
}
fn section_present(body: &serde_json::Value, section: &str) -> bool {
    match section {
        "cpu" => body.pointer("/load/one").is_some_and(|value| !value.is_null()) || body.pointer("/temperature/celsius").is_some_and(|value| !value.is_null()),
        "memory" => has_caduceus_stats_fields(&serde_json::json!({"memory":body.get("memory")})),
        "network" => has_caduceus_stats_fields(&serde_json::json!({"network":body.get("network"),"tcp":body.get("tcp")})),
        "storage" => body.pointer("/disk/usage").and_then(serde_json::Value::as_array).is_some(),
        "io" => body.pointer("/disk/io").and_then(serde_json::Value::as_array).is_some(),
        "processes" => body.get("processes").and_then(serde_json::Value::as_array).is_some(),
        _ => false,
    }
}
fn merge_observation(old: &mut serde_json::Value, new: &serde_json::Value) {
    match (old, new) {
        (serde_json::Value::Object(old), serde_json::Value::Object(new)) => {
            for (key, value) in new { if let Some(previous) = old.get_mut(key) { merge_observation(previous, value); } else { old.insert(key.clone(), value.clone()); } }
        }
        (_, serde_json::Value::Null) => {},
        (old, new) => *old = new.clone(),
    }
}
fn normalized_miss_signal(signal: &str, fallback: &str) -> String {
    let signal = signal.trim();
    if signal.is_empty() || signal.eq_ignore_ascii_case("none") { fallback.to_string() } else { signal.to_string() }
}
async fn refresh_stats_pool(service: &StatsPulseService) {
    let stats = indicators::caduceus_stats_sample().await;
    let sections = ["cpu", "memory", "network", "storage", "io", "processes"];
    for _ in 0..8 {
        let previous = service.held_stats.read().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        let revision = previous.as_ref().map(|held| held.revision).unwrap_or(0);
        if previous.as_ref().is_some_and(|held| stats.generation < held.stats_generation) { return; }
        let same_sample = previous.as_ref().is_some_and(|held| held.stats_sample_id == stats.sample_id && stats.sample_id.is_some());
        let mut next = previous.unwrap_or_else(|| HeldStats {
            stats: serde_json::Value::Null, stats_at: None, sampled_at: 0,
            stats_first_missing_signal: String::new(), stats_last_missed_at: None,
            stats_stale_sections: sections.iter().map(|section| section.to_string()).collect(),
            stats_sample_id: None, stats_generation: 0, revision, section_at: HashMap::new(),
        });
        if same_sample {
            if stats.stale {
                let signal = normalized_miss_signal(&stats.first_missing_signal, "caduceus-stats-read-failed");
                if next.stats_first_missing_signal != signal || next.stats_last_missed_at.is_none() {
                    next.stats_last_missed_at = Some(unix_millis_now());
                }
                next.stats_first_missing_signal = signal;
                next.stats_stale_sections = sections.iter().map(|section| (*section).to_owned()).collect();
                let mut held = service.held_stats.write().unwrap_or_else(std::sync::PoisonError::into_inner);
                if held.as_ref().map(|value| value.revision).unwrap_or(0) != revision { continue; }
                next.revision = revision.wrapping_add(1);
                *held = Some(next);
            }
            return;
        }
        let observed_at = stats.sampled_at.unwrap_or_else(Instant::now);
        let wall_at = stats.sampled_at_unix_ms.unwrap_or_else(unix_millis_now);
        if stats.ok && has_caduceus_stats_fields(&stats.body) {
            let mut fresh = sections.iter().filter(|section| section_present(&stats.body, section)).copied().collect::<Vec<_>>();
            let new_temperature = stats.body.pointer("/temperature/celsius").is_some_and(|value| !value.is_null());
            let retained_temperature = next.stats.pointer("/temperature/celsius").is_some_and(|value| !value.is_null());
            if fresh.contains(&"cpu") && !new_temperature && retained_temperature { fresh.retain(|section| *section != "cpu"); }
            if !fresh.is_empty() {
                if next.stats.is_null() { next.stats = stats.body.clone(); }
                else { merge_observation(&mut next.stats, &stats.body); }
                for section in &fresh { next.section_at.insert((*section).to_owned(), observed_at); }
                next.stats_stale_sections = sections.iter().filter(|section| !fresh.contains(section)).map(|section| (*section).to_owned()).collect();
                next.stats_at = Some(observed_at);
                next.sampled_at = wall_at;
                next.stats_sample_id = stats.sample_id.clone().or(next.stats_sample_id);
                next.stats_generation = stats.generation.max(next.stats_generation);
                if next.stats_stale_sections.is_empty() {
                    next.stats_first_missing_signal.clear();
                    next.stats_last_missed_at = None;
                } else {
                    next.stats_first_missing_signal = if stats.first_missing_signal.is_empty() || stats.first_missing_signal == "none" { "caduceus-stats-partial-sample".to_owned() } else { stats.first_missing_signal.clone() };
                    next.stats_last_missed_at = Some(wall_at);
                }
            } else {
                next.stats_first_missing_signal = "caduceus-stats-body-empty".to_owned();
                next.stats_last_missed_at.get_or_insert_with(unix_millis_now);
                next.stats_stale_sections = sections.iter().map(|section| (*section).to_owned()).collect();
            }
        } else {
            next.stats_first_missing_signal = if stats.ok { "caduceus-stats-body-empty".to_owned() } else { normalized_miss_signal(&stats.first_missing_signal, "caduceus-stats-read-failed") };
            next.stats_last_missed_at.get_or_insert_with(unix_millis_now);
            next.stats_stale_sections = sections.iter().map(|section| (*section).to_owned()).collect();
        }
        let mut held = service.held_stats.write().unwrap_or_else(std::sync::PoisonError::into_inner);
        if held.as_ref().map(|value| value.revision).unwrap_or(0) != revision { continue; }
        if held.as_ref().is_some_and(|value| stats.generation < value.stats_generation) { return; }
        next.revision = revision.wrapping_add(1);
        *held = Some(next);
        return;
    }
}
pub(crate) fn stats_current_observation(service: &StatsPulseService) -> StatsCurrentObservation {
    let held = service.held_stats.read().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    match held {
        Some(held) => {
            let now = Instant::now();
            let ages = held.section_at.iter().map(|(section, at)| (section.clone(), now.duration_since(*at).as_millis().min(u64::MAX as u128) as u64)).collect();
            let age = held.stats_at.map(|at| now.duration_since(at).as_millis().min(u64::MAX as u128) as u64);
            load_trace::record_cache_link("stats.held-current", held.stats_sample_id.clone(), age.map(Duration::from_millis));
            StatsCurrentObservation {
                body: held.stats, sampled_at: held.sampled_at, sample_age_ms: age,
                section_sample_age_ms: ages, stale_sections: held.stats_stale_sections,
                first_missing_signal: held.stats_first_missing_signal, last_missed_at: held.stats_last_missed_at,
            }
        }
        None => StatsCurrentObservation {
            body: serde_json::Value::Null, sampled_at: 0, sample_age_ms: None,
            section_sample_age_ms: HashMap::new(),
            stale_sections: vec!["cpu".to_owned(), "memory".to_owned(), "network".to_owned(), "storage".to_owned(), "io".to_owned(), "processes".to_owned()],
            first_missing_signal: "caduceus-stats-not-sampled".to_owned(), last_missed_at: None,
        },
    }
}
pub(crate) async fn stats_snapshot(service: &StatsPulseService) -> StatsSnapshot {
    refresh_stats_pool(service).await;
    let current=stats_current_observation(service);
    let (roster_at,roster,roster_signal)=stats_identity_roster_cached().await;
    let leases=stats_kea_leases_cached().await;
    let mut snapshot=stats_caduceus_snapshot(current.body,roster,leases.entries,current.sampled_at);
    snapshot.telemetry.sample_age_ms=current.sample_age_ms;
    snapshot.telemetry.last_missed_at=current.last_missed_at;
    snapshot.telemetry.roster_sample_age_ms=Some(roster_at.elapsed().as_millis().min(u64::MAX as u128) as u64);
    snapshot.telemetry.roster_last_missed_at=(!roster_signal.is_empty()).then(unix_millis_now);
    snapshot.telemetry.roster_first_missing_signal=roster_signal.clone();
    snapshot.telemetry.first_missing_signal=if !current.first_missing_signal.is_empty(){current.first_missing_signal.clone()}else if !roster_signal.is_empty(){roster_signal.clone()}else if leases.stale{leases.first_missing_signal.clone()}else{String::new()};
    snapshot.telemetry.section_stale=StatsSectionStale{cpu:current.stale_sections.iter().any(|section|section=="cpu"),memory:current.stale_sections.iter().any(|section|section=="memory"),network:current.stale_sections.iter().any(|section|section=="network"),storage:current.stale_sections.iter().any(|section|section=="storage"),io:current.stale_sections.iter().any(|section|section=="io"),processes:current.stale_sections.iter().any(|section|section=="processes"),kea_leases:!roster_signal.is_empty()||leases.stale};
    snapshot.telemetry.section_sample_age_ms=current.section_sample_age_ms;
    snapshot.telemetry.stale_sections=current.stale_sections;
    snapshot
}
pub(crate) async fn stats_history() -> impl IntoResponse {
    let readback = indicators::caduceus_stats_history().await;
    (StatusCode::from_u16(readback.status).unwrap_or(if readback.ok { StatusCode::OK } else { StatusCode::BAD_GATEWAY }), Json(readback.body))
}
fn schedule_stats_collection(service: &Arc<StatsPulseService>, xenia: &Arc<xenia_discovery::XeniaStatusService>) {
    if service.refresh_in_flight.compare_exchange(false,true,Ordering::AcqRel,Ordering::Acquire).is_err() { return; }
    let service = Arc::clone(service);
    let xenia = Arc::clone(xenia);
    tokio::spawn(async move {
        // One collector owns all upstream reads, irrespective of viewer count.
        let (raw, facts) = tokio::join!(stats_snapshot(&service), load_iris_facts_cached_status_sync(&xenia));
        *service.frame_inputs.write().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Arc::new(StatsFrameInputs { raw, facts }));
        service.refresh_in_flight.store(false,Ordering::Release);
    });
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PokeTopic {
    TabsChanged,
    ElementsChanged,
    StatsTick,
}

impl PokeTopic {
    pub(crate) fn wire_name(self) -> &'static str {
        match self {
            PokeTopic::TabsChanged => "tabs.changed",
            PokeTopic::ElementsChanged => "elements.changed",
            PokeTopic::StatsTick => "stats.tick",
        }
    }
}

#[derive(Clone)]
struct PulseBus {
    public_tx: broadcast::Sender<PokeTopic>,
    admin_tx: broadcast::Sender<PokeTopic>,
    memberships: Arc<Mutex<HashMap<String, PulseMembership>>>,
}

struct PulseMembership {
    document: Option<String>,
    attendance: Option<Arc<StatsAttendance>>,
    validated_until: Instant,
    control_tx: mpsc::UnboundedSender<PulseControl>,
}

struct StatsAttendance {
    document: String,
    proof: AttendanceProof,
}

struct StatsFrameInputs {
    raw: StatsSnapshot,
    facts: IrisFacts,
}

enum PulseControl {
    Host(broadcast::Receiver<PokeTopic>),
    Guest,
}

pub(crate) struct StatsPulseService {
    held_stats: RwLock<Option<HeldStats>>,
    frame_inputs: RwLock<Option<Arc<StatsFrameInputs>>>,
    bus: PulseBus,
    refresh_in_flight: AtomicBool,
}

fn lock_memberships(
    memberships: &Mutex<HashMap<String, PulseMembership>>,
) -> std::sync::MutexGuard<'_, HashMap<String, PulseMembership>> {
    memberships.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl StatsPulseService {
    pub(crate) fn new() -> Self {
        let (public_tx, _) = broadcast::channel(64);
        let (admin_tx, _) = broadcast::channel(64);
        Self {
            held_stats: RwLock::new(None),
            frame_inputs: RwLock::new(None),
            bus: PulseBus {
                public_tx,
                admin_tx,
                memberships: Arc::new(Mutex::new(HashMap::new())),
            },
            refresh_in_flight: AtomicBool::new(false),
        }
    }

    /// Listen without admitting a stats viewer or driving the stats ticker.
    pub(crate) fn subscribe_public_pokes(&self) -> broadcast::Receiver<PokeTopic> {
        self.bus.public_tx.subscribe()
    }
}

pub(crate) fn poke(service: &StatsPulseService, xenia: &xenia_discovery::XeniaStatusService, topic: PokeTopic) {
    if matches!(topic, PokeTopic::TabsChanged) {
        xenia.invalidate();
        xenia_discovery::invalidate();
        crate::bands::crown_law::invalidate_shell_presentation();
    }
    let _ = service.bus.public_tx.send(topic);
}

pub(crate) fn start_stats_ticker(service: Arc<StatsPulseService>, xenia: Arc<xenia_discovery::XeniaStatusService>) {
    tokio::spawn(async move {
        let mut ticker = interval(Duration::from_secs(STATS_INTERVAL_SECONDS));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        ticker.tick().await;
        loop {
            ticker.tick().await;
            let live = !lock_memberships(&service.bus.memberships).is_empty();
            if live {
                let _ = service.bus.public_tx.send(PokeTopic::StatsTick);
                schedule_stats_collection(&service, &xenia);
            }
        }
    });
}

#[derive(Debug, Clone)]
pub(crate) struct PulseWireFrame {
    pub(crate) event: String,
    pub(crate) id: Option<String>,
    pub(crate) data: String,
}

impl PulseWireFrame {
    fn into_event(self) -> Event {
        let mut event = Event::default().event(self.event).data(self.data);
        if let Some(id) = self.id {
            event = event.id(id);
        }
        event
    }

}

struct PulseSubscription {
    stream_id: String,
    service: Arc<StatsPulseService>,
    public_rx: broadcast::Receiver<PokeTopic>,
    admin_rx: Option<broadcast::Receiver<PokeTopic>>,
    control_rx: mpsc::UnboundedReceiver<PulseControl>,
    opened: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PulseRenewQuery {
    stream_id: String,
}

impl Drop for PulseSubscription {
    fn drop(&mut self) {
        lock_memberships(&self.service.bus.memberships).remove(&self.stream_id);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StreamOpenQuery {
    document_id: Option<String>,
}

impl StreamOpenQuery {
    pub(crate) fn document(self, headers: &axum::http::HeaderMap) -> Option<String> {
        document_incarnation_from_headers(headers).or_else(|| self.document_id.filter(|value| {
            !value.is_empty() && value.len() <= 128 && value.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        }))
    }
}

pub(crate) async fn stats_pulse_route(State(state): State<AppState>, Query(query): Query<StreamOpenQuery>, headers: axum::http::HeaderMap) -> Response {
    let attendance = stats_attendance(&state, &headers).await;
    let (first_viewer, frames) = subscribe_stream(&state.stats_pulse, query.document(&headers), attendance);
    if first_viewer {
        schedule_stats_collection(&state.stats_pulse, &state.xenia_status);
    }
    let frames = Sse::new(frames.map(|frame| Ok::<Event, Infallible>(frame.into_event())))
        .keep_alive(
            KeepAlive::new()
                .interval(Duration::from_secs(PULSE_KEEP_ALIVE_SECONDS))
                .text("pulse.keepalive"),
        );
    ([("x-accel-buffering", "no")], [(header::CACHE_CONTROL, "no-cache")], frames).into_response()
}

// Retained for legacy callers; the transport owns stream lifetime.
pub(crate) async fn stats_pulse_renew_route() -> StatusCode {
    StatusCode::OK
}

async fn stats_attendance(state: &AppState, headers: &axum::http::HeaderMap) -> Option<StatsAttendance> {
    let document = document_incarnation_from_headers(headers)?;
    let proof = attendance_from_headers(headers)?;
    (session_projection_from_headers(&state.attendance_cache, headers).await == Session::Admin)
        .then_some(StatsAttendance { document, proof })
}

pub(crate) async fn stats_pulse_upgrade_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Query(query): Query<PulseRenewQuery>) -> Response {
    if document_incarnation_from_headers(&headers).is_none() {
        return membership_response(StatusCode::BAD_REQUEST, &query.stream_id, "document-required");
    }
    let Some(attendance) = stats_attendance(&state, &headers).await else {
        return membership_response(StatusCode::UNAUTHORIZED, &query.stream_id, "attendance-refused");
    };
    if upgrade_stream(&state.stats_pulse, &query.stream_id, attendance) {
        membership_response(StatusCode::OK, &query.stream_id, "upgraded")
    } else {
        membership_response(StatusCode::NOT_FOUND, &query.stream_id, "unknown-stream")
    }
}

pub(crate) async fn stats_pulse_downgrade_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Query(query): Query<PulseRenewQuery>) -> Response {
    let Some(document) = crate::bands::caduceus_access::document_incarnation_from_headers(&headers) else {
        return membership_response(StatusCode::BAD_REQUEST, &query.stream_id, "document-required");
    };
    if let Some(attendance) = crate::bands::caduceus_access::attendance_from_headers(&headers) { state.attendance_cache.bust_attendance_projection(&attendance, &document, "stream-downgraded"); }
    if downgrade_stream(&state.stats_pulse, &query.stream_id, &document) {
        membership_response(StatusCode::OK, &query.stream_id, "downgraded")
    } else {
        membership_response(StatusCode::NOT_FOUND, &query.stream_id, "unknown-stream")
    }
}

fn membership_response(status: StatusCode, stream_id: &str, membership_status: &str) -> Response {
    (status, Json(serde_json::json!({
        "schema": "coronatio.stats.events.membership.v1",
        "streamId": stream_id,
        "status": membership_status,
    }))).into_response()
}

fn subscribe_stream(
    service: &Arc<StatsPulseService>,
    document: Option<String>,
    attendance: Option<StatsAttendance>,
) -> (bool, stream::BoxStream<'static, PulseWireFrame>) {
    let bus = &service.bus;
    let stream_id = format!("pulse-{}", uuid::Uuid::new_v4());
    let public_rx = bus.public_tx.subscribe();
    let admin_rx = attendance.as_ref().map(|_| bus.admin_tx.subscribe());
    let (control_tx, control_rx) = mpsc::unbounded_channel();
    let first_viewer = {
        let mut memberships = lock_memberships(&bus.memberships);
        let first_viewer = memberships.is_empty();
        if first_viewer {
            // Do not publish an old epoch's sample with its frozen freshness ages.
            *service.frame_inputs.write().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        }
        memberships.insert(stream_id.clone(), PulseMembership {
            document,
            attendance: attendance.map(Arc::new),
            validated_until: Instant::now() + STREAM_ATTENDANCE_RECHECK,
            control_tx,
        });
        first_viewer
    };
    let subscription = PulseSubscription {
        stream_id,
        service: Arc::clone(service),
        public_rx,
        admin_rx,
        control_rx,
        opened: false,
    };
    let frames = stream::unfold(subscription, |mut subscription| async {
        let frame = next_frame(&mut subscription).await?;
        Some((frame, subscription))
    }).boxed();
    (first_viewer, frames)
}

fn upgrade_stream(service: &StatsPulseService, stream_id: &str, attendance: StatsAttendance) -> bool {
    let bus = &service.bus;
    let mut memberships = lock_memberships(&bus.memberships);
    let Some(membership) = memberships.get_mut(stream_id) else { return false; };
    if membership.document.as_deref() != Some(attendance.document.as_str()) { return false; }
    membership.attendance = Some(Arc::new(attendance));
    membership.validated_until = Instant::now() + STREAM_ATTENDANCE_RECHECK;
    membership.control_tx.send(PulseControl::Host(bus.admin_tx.subscribe())).is_ok()
}

fn downgrade_stream(service: &StatsPulseService, stream_id: &str, document: &str) -> bool {
    let mut memberships = lock_memberships(&service.bus.memberships);
    let Some(membership) = memberships.get_mut(stream_id) else { return false; };
    if membership.document.as_deref() != Some(document) { return false; }
    membership.attendance = None;
    membership.control_tx.send(PulseControl::Guest).is_ok()
}

pub(crate) fn downgrade_document(service: &StatsPulseService, document: &str) {
    let mut memberships = lock_memberships(&service.bus.memberships);
    for membership in memberships.values_mut().filter(|membership| {
        membership.document.as_deref() == Some(document)
    }) {
        membership.attendance = None;
        let _ = membership.control_tx.send(PulseControl::Guest);
    }
}

async fn next_frame(subscription: &mut PulseSubscription) -> Option<PulseWireFrame> {
    if !subscription.opened {
        subscription.opened = true;
        return Some(PulseWireFrame {
            event: "pulse.open".to_string(),
            id: Some(subscription.stream_id.clone()),
            data: serde_json::json!({
                "schema": "coronatio.pulse.stream.v1",
                "streamId": subscription.stream_id,
            }).to_string(),
        });
    }
    loop {
        let deadline = {
            let memberships = lock_memberships(&subscription.service.bus.memberships);
            let membership = memberships.get(&subscription.stream_id)?;
            membership.attendance.as_ref().map(|_| membership.validated_until)
        };
        tokio::select! {
            biased;
            _ = async {
                if let Some(deadline) = deadline {
                    tokio::time::sleep_until(deadline.into()).await;
                } else {
                    std::future::pending().await
                }
            } => recheck_stats_attendance(subscription).await,
            control = subscription.control_rx.recv() => {
                subscription.admin_rx = match control? {
                    PulseControl::Host(receiver) => Some(receiver),
                    PulseControl::Guest => None,
                };
            }
            topic = subscription.public_rx.recv() => {
                match topic {
                    Ok(PokeTopic::StatsTick) => {
                        if let Some(frame) = stats_tick_frame(subscription) { return Some(frame); }
                    }
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => return None,
                }
            }
            topic = async {
                match subscription.admin_rx.as_mut() {
                    Some(receiver) => receiver.recv().await,
                    None => std::future::pending().await,
                }
            } => {
                if let Ok(topic) = topic {
                    let memberships = lock_memberships(&subscription.service.bus.memberships);
                    if memberships.get(&subscription.stream_id).is_some_and(stats_attendance_current) {
                        return Some(poke_frame(topic));
                    }
                }
            }
        }
    }
}

fn stats_attendance_current(membership: &PulseMembership) -> bool {
    membership.attendance.is_some() && membership.validated_until > Instant::now()
}

async fn recheck_stats_attendance(subscription: &PulseSubscription) {
    let service = &subscription.service;
    let recheck = {
        let memberships = lock_memberships(&service.bus.memberships);
        let Some(membership) = memberships.get(&subscription.stream_id) else { return; };
        (!stats_attendance_current(membership)).then(|| membership.attendance.clone()).flatten()
    };
    if let Some(attendance) = recheck {
        let client = crate::bands::caduceus_access::CaduceusAccessClient::default();
        let validated = tokio::time::timeout(
            Duration::from_secs(STATS_INTERVAL_SECONDS),
            client.attendance_validate(&attendance.proof, &attendance.document),
        ).await.is_ok_and(|call| call.receipt.ok);
        let mut memberships = lock_memberships(&service.bus.memberships);
        let Some(membership) = memberships.get_mut(&subscription.stream_id) else { return; };
        // Do not revive attendance that was superseded while validation was in flight.
        if membership.attendance.as_ref().is_some_and(|current| Arc::ptr_eq(current, &attendance)) {
            if validated {
                membership.validated_until = Instant::now() + STREAM_ATTENDANCE_RECHECK;
            } else {
                membership.attendance = None;
                let _ = membership.control_tx.send(PulseControl::Guest);
            }
        }
    }
}

fn stats_tick_frame(subscription: &PulseSubscription) -> Option<PulseWireFrame> {
    let service = &subscription.service;
    // The SSE path reads held inputs, never starts a stats collection per viewer.
    let inputs = service.frame_inputs.read().unwrap_or_else(std::sync::PoisonError::into_inner).clone()?;
    let memberships = lock_memberships(&service.bus.memberships);
    let session = if stats_attendance_current(memberships.get(&subscription.stream_id)?) {
        Session::Admin
    } else {
        Session::Guest
    };
    let data = match session {
        Session::Admin => serde_json::to_string(&project_system_stats_admin(&inputs.raw)),
        Session::Guest => serde_json::to_string(&project_system_stats_guest(&inputs.raw, &inputs.facts)),
    }.ok()?;
    Some(PulseWireFrame { event: PokeTopic::StatsTick.wire_name().to_string(), id: None, data })
}

fn poke_frame(topic: PokeTopic) -> PulseWireFrame {
    PulseWireFrame {
        event: topic.wire_name().to_string(),
        id: None,
        data: "{}".to_string(),
    }
}
