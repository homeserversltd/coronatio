use crate::bands::iris::Session;
use crate::bands::pulse::PokeTopic;
use crate::bands::router_readback::session_projection_from_headers;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use super::super::notifications::{notifications_snapshot, NOTIFICATIONS_TOPIC};
use super::super::registry::catalog;
use super::super::stats_cache::{peek_caduceus_stats_sample, ScopedAdminStatsCache};
use futures_util::{stream, StreamExt};
use serde::Deserialize;
use std::{collections::HashMap, time::Instant};
use tokio::sync::broadcast;
use super::collector::{
    collect_stats_indicator_topic_from_readbacks, project_core_stats_topic, read_core_pulse_batch,
    unavailable_topic_sample, CoreAdminContext, CoreLiveProjection, CorePulseBatch,
};

const CORE_LEASE_SECONDS: u64 = 30;
#[derive(Default)]
pub(crate) struct CoreStreamService {
    memberships: Mutex<HashMap<String, CoreMembership>>,
}

impl CoreStreamService {
    fn lock_memberships(&self) -> std::sync::MutexGuard<'_, HashMap<String, CoreMembership>> {
        self.memberships.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

struct CoreMembership {
    deadline: Instant,
    session: Session,
    document: Option<String>,
    parent_attendance: Option<crate::bands::caduceus_access::AttendanceProof>,
    admin_stats_cache: Option<std::sync::Arc<ScopedAdminStatsCache>>,
    fallback_signal: Option<String>,
    generation: u64,
    upgrading: bool,
    control_tx: tokio::sync::mpsc::UnboundedSender<CoreControl>,
}

#[derive(Clone, Copy)]
enum CoreControl {
    Set(Session),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CoreRenewQuery {
    stream_id: String,
}

struct CoreStreamState {
    service: Arc<CoreStreamService>,
    stream_id: String,
    session: Session,
    generation: u64,
    control_rx: tokio::sync::mpsc::UnboundedReceiver<CoreControl>,
    public_pokes: broadcast::Receiver<PokeTopic>,
    next_cycle_at: Option<tokio::time::Instant>,
    index: usize,
    opened: bool,
    last_collected: HashMap<&'static str, Instant>,
    last_payload: HashMap<&'static str, String>,
    pulse_batch: Option<CorePulseBatch>,
}

impl Drop for CoreStreamState {
    fn drop(&mut self) {
        remove_core_membership(&self.service, &self.stream_id, "stream-dropped");
    }
}

pub(crate) async fn subscribe_core_stream(
    service: &Arc<CoreStreamService>,
    public_pokes: broadcast::Receiver<PokeTopic>,
    session: Session,
    lease: Duration,
) -> (String, stream::BoxStream<'static, (String, String, String)>) {
    let stream_id = format!("core-{}", uuid::Uuid::new_v4());
    let (control_tx, control_rx) = tokio::sync::mpsc::unbounded_channel();
    service.lock_memberships().insert(
        stream_id.clone(),
        CoreMembership {
            deadline: Instant::now() + lease,
            session,
            document: None,
            parent_attendance: None,
            admin_stats_cache: None,
            fallback_signal: None,
            generation: 0,
            upgrading: false,
            control_tx,
        },
    );
    let state = CoreStreamState {
        service: Arc::clone(service),
        stream_id: stream_id.clone(),
        session,
        generation: 0,
        control_rx,
        public_pokes,
        next_cycle_at: None,
        index: 0,
        opened: false,
        last_collected: HashMap::new(),
        last_payload: HashMap::new(),
        pulse_batch: None,
    };
    let frames = stream::unfold(Some(state), move |state| async move {
        let mut state = state?;
        while let Ok(CoreControl::Set(session)) = state.control_rx.try_recv() {
            if state.session != session {
                state.session = session;
                state.last_collected.clear();
                state.last_payload.clear();
            }
        }
        let Some(live) = core_live_projection(&state.service, &state.stream_id) else {
            let id = state.stream_id.clone();
            remove_core_membership(&state.service, &id, "lease-expired");
            return Some((
                (
                    "core.expired".into(),
                    id.clone(),
                    serde_json::json!({"streamId":id,"status":"expired"}).to_string(),
                ),
                None,
            ));
        };
        reconcile_core_stream_state(&mut state, &live);
        if !state.opened {
            state.opened = true;
            let id = state.stream_id.clone();
            let data = serde_json::json!({
                "schema":"coronatio.core.events.v1",
                "streamId":id,
                "leaseSeconds":CORE_LEASE_SECONDS,
                "renewRoute":format!("/api/core/pulse/renew?streamId={}", state.stream_id),
                "topics":catalog().iter().map(|entry| entry.topic_id).collect::<Vec<_>>()
            })
            .to_string();
            return Some((("core.open".into(), id, data), Some(state)));
        }
        if state.index >= catalog().len() {
            // Invalidation frames do not restart the core collection interval.
            let deadline = *state.next_cycle_at.get_or_insert_with(|| {
                tokio::time::Instant::now() + Duration::from_secs(1)
            });
            let sleep = tokio::time::sleep_until(deadline);
            tokio::pin!(sleep);
            loop {
                tokio::select! {
                    biased;
                    _ = &mut sleep => break,
                    poke = state.public_pokes.recv() => match poke {
                        Ok(topic @ (PokeTopic::TabsChanged | PokeTopic::ElementsChanged)) => {
                            return Some(((topic.wire_name().into(), state.stream_id.clone(), "{}".into()), Some(state)));
                        }
                        Ok(PokeTopic::StatsTick) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                        Err(broadcast::error::RecvError::Closed) => {
                            sleep.await;
                            break;
                        }
                    }
                }
            }
            state.next_cycle_at = None;
            state.index = 0;
            state.pulse_batch = None;
            while let Ok(CoreControl::Set(session)) = state.control_rx.try_recv() {
                if state.session != session {
                    state.session = session;
                    state.last_collected.clear();
                    state.last_payload.clear();
                }
            }
        }
        let Some(live) = core_live_projection(&state.service, &state.stream_id) else {
            let id = state.stream_id.clone();
            remove_core_membership(&state.service, &id, "lease-expired");
            return Some((
                (
                    "core.expired".into(),
                    id.clone(),
                    serde_json::json!({"streamId":id,"status":"expired"}).to_string(),
                ),
                None,
            ));
        };
        reconcile_core_stream_state(&mut state, &live);
        let entry = catalog()[state.index];
        state.index += 1;
        if entry.topic_id == NOTIFICATIONS_TOPIC {
            // The revision identifies the invalidation, not notification content.
            // All viewers share the band's coalesced TTL, rather than a door call per tick.
            let revision = notifications_snapshot(false).await.1.to_string();
            let changed = state.last_payload.get(entry.topic_id) != Some(&revision);
            let (event, data) = if changed {
                let data = serde_json::json!({"revision": revision}).to_string();
                state.last_payload.insert(entry.topic_id, revision);
                (entry.topic_id, data)
            } else {
                ("core.keepalive", "{}".to_owned())
            };
            return Some(((event.to_owned(), format!("{}:{}", state.stream_id, state.index), data), Some(state)));
        }
        if entry.topic_id == "internet.status" {
            // The shared stats collector owns reads; internet only reflects its cache.
            let Some(current) = peek_caduceus_stats_sample() else {
                return Some((("core.keepalive".to_owned(), format!("{}:{}", state.stream_id, state.index), "{}".to_owned()), Some(state)));
            };
            let admin = if let Some(context) = live.admin.as_ref() {
                let Ok(cache) = context.stats_cache.state.try_lock() else {
                    return Some((("core.keepalive".to_owned(), format!("{}:{}", state.stream_id, state.index), "{}".to_owned()), Some(state)));
                };
                cache.value.as_ref().map(|(_, value)| value.clone())
            } else {
                None
            };
            let admin_signal = admin.as_ref().filter(|readback| !readback.ok)
                .map(|readback| readback.first_missing_signal.clone());
            let sample = collect_stats_indicator_topic_from_readbacks(
                entry.topic_id, live.session, current, admin, admin_signal, live.fallback_signal.clone(),
            ).await;
            let mut envelope = serde_json::json!({
                "schema":"coronatio.core.topic.v1",
                "topicId":entry.topic_id,
                "status":if sample.unavailable_signal.is_some() { "unavailable" } else { "snapshot" },
                "snapshot":sample.snapshot
            });
            if let Some(signal) = sample.unavailable_signal {
                envelope["firstMissingSignal"] = serde_json::Value::String(signal);
            }
            let payload = envelope.to_string();
            if !core_live_projection(&state.service, &state.stream_id).is_some_and(|current| current.generation == live.generation) {
                state.last_payload.clear();
                state.pulse_batch = None;
                return Some((("core.keepalive".to_owned(), format!("{}:{}", state.stream_id, state.index), "{}".to_owned()), Some(state)));
            }
            let changed = state.last_payload.get(entry.topic_id) != Some(&payload);
            if changed {
                state.last_payload.insert(entry.topic_id, payload.clone());
            }
            let event = if changed { entry.topic_id } else { "core.keepalive" };
            return Some(((event.to_owned(), format!("{}:{}", state.stream_id, state.index), if changed { payload } else { "{}".to_owned() }), Some(state)));
        }
        let now = Instant::now();
        let refresh_due = state
            .last_collected
            .get(entry.topic_id)
            .map(|last| now.duration_since(*last) >= minimum_refresh_interval(entry.topic_id))
            .unwrap_or(true);
        let cached_payload = state.last_payload.get(entry.topic_id).filter(|_| !refresh_due);
        let mut payload = if let Some(payload) = cached_payload {
            payload.clone()
        } else {
            tracing::debug!(target: "coronatio::indicators", topic_id = entry.topic_id, "collecting core indicator topic");
            let topic_id = entry.topic_id;
            if state.pulse_batch.as_ref().is_none_or(|batch| batch.generation != live.generation) {
                let batch_live = live.clone();
                let batch = read_core_pulse_batch(&batch_live).await;
                state.pulse_batch = Some(batch);
            }
            let stats_batch = state.pulse_batch.clone();
            let topic_session = live.session;
            let collected = if let Some(batch) = stats_batch.clone() {
                Ok(project_core_stats_topic(topic_id, topic_session, batch).await)
            } else { Err("caduceus-stats-collector-task-failed".to_owned()) };
            let still_current = core_live_projection(&state.service, &state.stream_id)
                .is_some_and(|current| current.generation == live.generation);
            let mut collected = collected;
            if !still_current {
                state.last_collected.clear();
                state.last_payload.clear();
                state.pulse_batch = None;
                let guest = if let Some(batch) = stats_batch {
                    async {
                        let signal = Some("caduceus-attendance-session-transitioned".to_owned());
                        Ok(project_core_stats_topic(
                            topic_id,
                            Session::Guest,
                            CorePulseBatch {
                                current: batch.current,
                                admin: None,
                                admin_signal: None,
                                fallback_signal: signal,
                                ..batch
                            },
                        ).await)
                    }.await
                } else {
                    Err("caduceus-attendance-session-transitioned".to_owned())
                };
                collected = guest;
                if let Some(current) = core_live_projection(&state.service, &state.stream_id) {
                    reconcile_core_stream_state(&mut state, &current);
                } else {
                    remove_core_membership(&state.service, &state.stream_id, "lease-expired");
                    return None;
                }
            }
            let payload = match collected {
                Ok(sample) => {
                    let unavailable = sample.unavailable_signal;
                    let mut envelope = serde_json::json!({
                        "schema":"coronatio.core.topic.v1",
                        "topicId":entry.topic_id,
                        "status":if unavailable.is_some() { "unavailable" } else { "snapshot" },
                        "snapshot":sample.snapshot
                    });
                    if let Some(signal) = unavailable {
                        envelope["firstMissingSignal"] = serde_json::Value::String(signal);
                    }
                    if let Some(indicator_state) = sample.indicator_state {
                        envelope["indicatorState"] = serde_json::Value::String(
                            if envelope["status"] == "unavailable" {
                                "unavailable".to_string()
                            } else {
                                indicator_state.to_string()
                            },
                        );
                    }
                    envelope.to_string()
                }
                Err(signal) => {
                    let mut envelope = serde_json::json!({
                        "schema":"coronatio.core.topic.v1",
                        "topicId":entry.topic_id,
                        "status":"unavailable",
                        "firstMissingSignal":signal
                    });
                    if entry.topic_id == "vpn.status" {
                        envelope["indicatorState"] = serde_json::Value::String("unavailable".to_owned());
                    }
                    envelope.to_string()
                }
            };
            state.last_collected.insert(entry.topic_id, now);
            state.last_payload.insert(entry.topic_id, payload.clone());
            payload
        };
        let Some(current) = core_live_projection(&state.service, &state.stream_id) else {
            state.last_collected.clear();
            state.last_payload.clear();
            state.pulse_batch = None;
            remove_core_membership_if_generation(&state.service, &state.stream_id, state.generation, "lease-expired");
            return None;
        };
        if current.generation != state.generation {
            state.last_collected.clear();
            state.last_payload.clear();
            state.pulse_batch = None;
            reconcile_core_stream_state(&mut state, &current);
            let sample = unavailable_topic_sample(
                entry.topic_id,
                "caduceus-attendance-session-transitioned".to_owned(),
            );
            let mut envelope = serde_json::json!({
                "schema":"coronatio.core.topic.v1",
                "topicId":entry.topic_id,
                "status":"unavailable",
                "firstMissingSignal":"caduceus-attendance-session-transitioned",
                "snapshot":sample.snapshot
            });
            if let Some(indicator_state) = sample.indicator_state {
                envelope["indicatorState"] = serde_json::Value::String(indicator_state.to_owned());
            }
            payload = envelope.to_string();
        }
        Some((
            (
                entry.topic_id.into(),
                format!("{}:{}", state.stream_id, state.index),
                payload,
            ),
            Some(state),
        ))
    })
    .boxed();
    (stream_id, frames)
}

fn reconcile_core_stream_state(state: &mut CoreStreamState, live: &CoreLiveProjection) {
    if state.session != live.session || state.generation != live.generation {
        state.session = live.session;
        state.generation = live.generation;
        state.last_collected.clear();
        state.last_payload.clear();
        state.pulse_batch = None;
    }
}

fn minimum_refresh_interval(topic_id: &str) -> Duration {
    match topic_id {
        "tailscale.status" | "vpn.status" | "services.status" => Duration::from_secs(5),
        _ => Duration::from_secs(1),
    }
}

pub(crate) fn renew_core_stream(service: &CoreStreamService, stream_id: &str, lease: Duration) -> bool {
    let now = Instant::now();
    {
        let mut memberships = service.lock_memberships();
        if memberships
            .get(stream_id)
            .is_some_and(|membership| membership.deadline > now)
        {
            if let Some(membership) = memberships.get_mut(stream_id) {
                membership.deadline = now + lease;
                return true;
            }
        }
        let _ = memberships.remove(stream_id);
    }
    false
}

async fn upgrade_core_stream_attended(
    service: &CoreStreamService,
    stream_id: &str,
    document: String,
    parent: crate::bands::caduceus_access::AttendanceProof,
) -> Result<(), String> {
    let generation = match begin_core_upgrade(service, stream_id, &document, &parent)? {
        Some(generation) => generation,
        None => return Ok(()),
    };
    let call = crate::bands::caduceus_access::CaduceusAccessClient::default()
        .attendance_validate_async(parent.clone(), document.clone())
        .await;
    if !call.receipt.ok {
        let signal = call.receipt.code;
        fail_core_upgrade(service, stream_id, generation, signal.clone());
        return Err(signal);
    }
    if finish_core_upgrade(service, stream_id, generation, document, parent) {
        Ok(())
    } else {
        Err("caduceus-attendance-session-transitioned".to_owned())
    }
}

fn begin_core_upgrade(
    service: &CoreStreamService,
    stream_id: &str,
    document: &str,
    parent: &crate::bands::caduceus_access::AttendanceProof,
) -> Result<Option<u64>, String> {
    let mut memberships = service.lock_memberships();
    let Some(membership) = memberships.get_mut(stream_id) else {
        return Err("unknown-stream".to_owned());
    };
    if membership.deadline <= Instant::now() {
        return Err("unknown-stream".to_owned());
    }
    if membership.upgrading {
        return Err("caduceus-attendance-upgrade-in-flight".to_owned());
    }
    if membership.session == Session::Admin
        && membership.document.as_deref() == Some(document)
        && membership.parent_attendance.as_ref() == Some(parent)
        && membership.admin_stats_cache.is_some()
    {
        return Ok(None);
    }
    membership.admin_stats_cache = None;
    membership.document = Some(document.to_owned());
    membership.parent_attendance = Some(parent.clone());
    membership.fallback_signal = None;
    if membership.session != Session::Guest {
        membership.session = Session::Guest;
        let _ = membership.control_tx.send(CoreControl::Set(Session::Guest));
    }
    membership.upgrading = true;
    membership.generation = membership.generation.wrapping_add(1);
    Ok(Some(membership.generation))
}

fn finish_core_upgrade(
    service: &CoreStreamService,
    stream_id: &str,
    generation: u64,
    document: String,
    parent: crate::bands::caduceus_access::AttendanceProof,
) -> bool {
    let mut memberships = service.lock_memberships();
    let Some(membership) = memberships.get_mut(stream_id) else {
        return false;
    };
    if membership.generation != generation
        || !membership.upgrading
        || membership.deadline <= Instant::now()
    {
        return false;
    }
    membership.session = Session::Admin;
    membership.document = Some(document);
    membership.parent_attendance = Some(parent);
    membership.admin_stats_cache = Some(std::sync::Arc::new(ScopedAdminStatsCache::default()));
    membership.fallback_signal = None;
    membership.upgrading = false;
    let _ = membership.control_tx.send(CoreControl::Set(Session::Admin));
    true
}

fn fail_core_upgrade(service: &CoreStreamService, stream_id: &str, generation: u64, signal: String) {
    if let Some(membership) = service.lock_memberships().get_mut(stream_id) {
        if membership.generation == generation {
            membership.session = Session::Guest;
            membership.document = None;
            membership.parent_attendance = None;
            membership.admin_stats_cache = None;
            membership.fallback_signal = Some(signal);
            membership.upgrading = false;
            let _ = membership.control_tx.send(CoreControl::Set(Session::Guest));
        }
    }
}

pub(crate) fn downgrade_core_stream(service: &CoreStreamService, stream_id: &str, document: Option<&str>) -> bool {
    let mut memberships = service.lock_memberships();
    let Some(membership) = memberships.get_mut(stream_id) else {
        return false;
    };
    if document.is_some() && membership.document.as_deref() != document {
        return false;
    }
    membership.session = Session::Guest;
    membership.document = None;
    membership.parent_attendance = None;
    membership.admin_stats_cache = None;
    membership.fallback_signal = None;
    membership.upgrading = false;
    membership.generation = membership.generation.wrapping_add(1);
    let _ = membership.control_tx.send(CoreControl::Set(Session::Guest));
    true
}

pub(crate) fn downgrade_core_document(service: &CoreStreamService, document: &str) {
    let mut memberships = service.lock_memberships();
    for membership in memberships
        .values_mut()
        .filter(|membership| membership.document.as_deref() == Some(document))
    {
        membership.session = Session::Guest;
        membership.document = None;
        membership.parent_attendance = None;
        membership.admin_stats_cache = None;
        membership.fallback_signal = None;
        membership.upgrading = false;
        membership.generation = membership.generation.wrapping_add(1);
        let _ = membership.control_tx.send(CoreControl::Set(Session::Guest));
    }
}

fn core_live_projection(service: &CoreStreamService, stream_id: &str) -> Option<CoreLiveProjection> {
    let memberships = service.lock_memberships();
    let membership = memberships.get(stream_id)?;
    if membership.deadline <= Instant::now() {
        return None;
    }
    let admin = match (
        membership.session,
        membership.document.as_ref(),
        membership.parent_attendance.as_ref(),
        membership.admin_stats_cache.as_ref(),
    ) {
        (Session::Admin, Some(document), Some(attendance), Some(stats_cache)) => Some(CoreAdminContext {
            attendance: attendance.clone(),
            document: document.clone(),
            stats_cache: stats_cache.clone(),
            generation: membership.generation,
        }),
        _ => None,
    };
    Some(CoreLiveProjection {
        session: if admin.is_some() { Session::Admin } else { Session::Guest },
        generation: membership.generation,
        admin,
        fallback_signal: membership.fallback_signal.clone(),
    })
}

fn remove_core_membership(service: &CoreStreamService, stream_id: &str, _reason: &str) {
    let _ = service.lock_memberships().remove(stream_id);
}

fn remove_core_membership_if_generation(service: &CoreStreamService, stream_id: &str, generation: u64, _reason: &str) {
    let mut memberships = service.lock_memberships();
    if memberships
        .get(stream_id)
        .is_some_and(|membership| membership.generation == generation)
    {
        let _ = memberships.remove(stream_id);
    }
}

async fn validate_core_host_membership(
    service: &CoreStreamService,
    attendance_cache: &Arc<crate::bands::caduceus_access::AttendanceCacheService>,
    stream_id: &str,
    headers: &axum::http::HeaderMap,
) -> bool {
    let is_host = service.lock_memberships()
        .get(stream_id)
        .is_some_and(|membership| membership.session == Session::Admin);
    if is_host && session_projection_from_headers(attendance_cache, headers).await != Session::Admin {
        downgrade_core_stream(service, stream_id, None);
        false
    } else {
        true
    }
}

pub(crate) use routes::{
    core_pulse_downgrade_route, core_pulse_renew_route, core_pulse_route, core_pulse_upgrade_route,
};

mod routes {
    use crate::bands::contracts::AppState;
    use axum::extract::State;
    use super::super::{downgrade_core_stream, renew_core_stream, subscribe_core_stream, CoreRenewQuery};
    use super::{upgrade_core_stream_attended, validate_core_host_membership, CORE_LEASE_SECONDS};
    use axum::extract::Query;
    use axum::http::StatusCode;
    use axum::response::sse::{Event, KeepAlive, Sse};
    use axum::response::{IntoResponse, Response};
    use axum::Json;
    use crate::bands::iris::Session;
    use crate::bands::router_readback::session_projection_from_headers;
    use futures_util::StreamExt;
    use std::{convert::Infallible, time::Duration};

    pub(crate) async fn core_pulse_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
        let session = session_projection_from_headers(&state.attendance_cache, &headers).await;
        let (stream_id, frames) = subscribe_core_stream(
            &state.core_stream,
            state.stats_pulse.subscribe_public_pokes(),
            Session::Guest,
            Duration::from_secs(CORE_LEASE_SECONDS),
        ).await;
        if session == Session::Admin {
            if let (Some(document), Some(parent)) = (
                crate::bands::caduceus_access::document_incarnation_from_headers(&headers),
                crate::bands::caduceus_access::attendance_from_headers(&headers),
            ) {
                let _ = upgrade_core_stream_attended(&state.core_stream, &stream_id, document, parent).await;
            }
        }
        Sse::new(frames.map(|frame| {
            Ok::<Event, Infallible>(Event::default().event(frame.0).id(frame.1).data(frame.2))
        }))
        .keep_alive(KeepAlive::new().interval(Duration::from_secs(10)).text("core.keepalive"))
        .into_response()
    }

    pub(crate) async fn core_pulse_renew_route(
        State(state): State<AppState>,
        headers: axum::http::HeaderMap,
        Query(query): Query<CoreRenewQuery>,
    ) -> Response {
        if !validate_core_host_membership(&state.core_stream, &state.attendance_cache, &query.stream_id, &headers).await {
            return core_membership_response(
                StatusCode::UNAUTHORIZED,
                &query.stream_id,
                "attendance-refused",
            );
        }
        if renew_core_stream(&state.core_stream, &query.stream_id, Duration::from_secs(CORE_LEASE_SECONDS)) {
            Json(serde_json::json!({
                "schema":"coronatio.core.events.renewal.v1",
                "streamId":query.stream_id,
                "status":"renewed",
                "leaseSeconds":CORE_LEASE_SECONDS
            }))
            .into_response()
        } else {
            (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "schema":"coronatio.core.events.renewal.v1",
                    "streamId":query.stream_id,
                    "status":"unknown-stream"
                })),
            )
                .into_response()
        }
    }

    pub(crate) async fn core_pulse_upgrade_route(
        State(state): State<AppState>,
        headers: axum::http::HeaderMap,
        Query(query): Query<CoreRenewQuery>,
    ) -> Response {
        let Some(document) = crate::bands::caduceus_access::document_incarnation_from_headers(&headers)
        else {
            return core_membership_response(StatusCode::BAD_REQUEST, &query.stream_id, "document-required");
        };
        if session_projection_from_headers(&state.attendance_cache, &headers).await != Session::Admin {
            downgrade_core_stream(&state.core_stream, &query.stream_id, None);
            return core_membership_response(
                StatusCode::UNAUTHORIZED,
                &query.stream_id,
                "attendance-refused",
            );
        }
        let Some(parent) = crate::bands::caduceus_access::attendance_from_headers(&headers) else {
            downgrade_core_stream(&state.core_stream, &query.stream_id, Some(&document));
            return core_membership_response(
                StatusCode::UNAUTHORIZED,
                &query.stream_id,
                "attendance-refused",
            );
        };
        match upgrade_core_stream_attended(&state.core_stream, &query.stream_id, document, parent).await {
            Ok(()) => core_membership_response(StatusCode::OK, &query.stream_id, "upgraded"),
            Err(signal) if signal == "unknown-stream" => {
                core_membership_response(StatusCode::NOT_FOUND, &query.stream_id, "unknown-stream")
            }
            Err(signal) => (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(serde_json::json!({
                    "schema":"coronatio.core.events.membership.v1",
                    "streamId":query.stream_id,
                    "status":"attendance-refused",
                    "firstMissingSignal":signal
                })),
            )
                .into_response(),
        }
    }

    pub(crate) async fn core_pulse_downgrade_route(
        State(state): State<AppState>,
        headers: axum::http::HeaderMap,
        Query(query): Query<CoreRenewQuery>,
    ) -> Response {
        let Some(document) = crate::bands::caduceus_access::document_incarnation_from_headers(&headers)
        else {
            return core_membership_response(StatusCode::BAD_REQUEST, &query.stream_id, "document-required");
        };
        if let Some(attendance) = crate::bands::caduceus_access::attendance_from_headers(&headers) {
            state.attendance_cache.bust_attendance_projection(
                &attendance,
                &document,
                "stream-downgraded",
            );
        }
        if downgrade_core_stream(&state.core_stream, &query.stream_id, Some(&document)) {
            core_membership_response(StatusCode::OK, &query.stream_id, "downgraded")
        } else {
            core_membership_response(StatusCode::NOT_FOUND, &query.stream_id, "unknown-stream")
        }
    }

    fn core_membership_response(
        status: StatusCode,
        stream_id: &str,
        membership_status: &str,
    ) -> Response {
        (
            status,
            Json(serde_json::json!({
                "schema":"coronatio.core.events.membership.v1",
                "streamId":stream_id,
                "status":membership_status
            })),
        )
            .into_response()
    }
}
