use axum::extract::State;
use crate::bands::contracts::AppState;
use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use crate::bands::load_trace;
use crate::bands::caduceus::{
    caduceus_http,
    caduceus_http_json_with_attendance_and_document,
    CaduceusHttpReadback,
};
use crate::bands::caduceus_access::safe_access_code;
use crate::bands::surfaces::{
    is_safe_service_name,
    portal_service_action_allowed,
    portal_service_is_allowlisted,
    read_portals_config,
};
use crate::bands::mutation_authority::mutation_response_status;
use std::net::SocketAddr;
use std::sync::{Mutex, OnceLock};
use super::attendance::{attendance_failure_status, json_content_type, CADUCEUS_SESSION_BODY_MAX};

const AGENT_SERVICE_RATE_LIMIT_MAX: u8 = 5;
const AGENT_SERVICE_RATE_LIMIT_WINDOW: std::time::Duration = std::time::Duration::from_secs(60);
const AGENT_SERVICE_RATE_LIMIT_PEER_CAP: usize = 1024;

#[derive(Default)]
struct AgentServicePeerLimiter {
    peers: std::collections::HashMap<std::net::IpAddr, AgentServicePeerWindow>,
}

struct AgentServicePeerWindow {
    started: std::time::Instant,
    attempts: u8,
}

impl AgentServicePeerLimiter {
    fn allow(&mut self, peer: std::net::IpAddr) -> bool {
        self.allow_at(peer, std::time::Instant::now())
    }

    fn allow_at(&mut self, peer: std::net::IpAddr, now: std::time::Instant) -> bool {
        self.peers.retain(|_, window| {
            now.checked_duration_since(window.started)
                .is_some_and(|elapsed| elapsed < AGENT_SERVICE_RATE_LIMIT_WINDOW)
        });
        let expired = self
            .peers
            .get(&peer)
            .is_some_and(|window| now.checked_duration_since(window.started).is_none());
        if expired {
            self.peers.remove(&peer);
        }
        if let Some(window) = self.peers.get_mut(&peer) {
            if window.attempts >= AGENT_SERVICE_RATE_LIMIT_MAX {
                return false;
            }
            window.attempts += 1;
            return true;
        }
        if self.peers.len() >= AGENT_SERVICE_RATE_LIMIT_PEER_CAP {
            if let Some(oldest) = self
                .peers
                .iter()
                .min_by_key(|(_, window)| window.started)
                .map(|(peer, _)| *peer)
            {
                self.peers.remove(&oldest);
            }
        }
        self.peers.insert(peer, AgentServicePeerWindow { started: now, attempts: 1 });
        true
    }
}

static AGENT_SERVICE_PEER_LIMITER: OnceLock<Mutex<AgentServicePeerLimiter>> = OnceLock::new();

fn agent_service_peer_allowed(connect_info: axum::extract::ConnectInfo<SocketAddr>) -> bool {
    let peer = connect_info.0.ip();
    AGENT_SERVICE_PEER_LIMITER
        .get_or_init(|| Mutex::new(AgentServicePeerLimiter::default()))
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .allow(peer)
}

pub(crate) async fn caduceus_agent_service_route(
    State(state): State<AppState>,
    connect_info: axum::extract::ConnectInfo<SocketAddr>,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    if !json_content_type(&headers) || body.len() > CADUCEUS_SESSION_BODY_MAX || body.is_empty() {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-agent-request-invalid", None, None, None);
    }
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&body) else {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-agent-request-invalid", None, None, None);
    };
    let Some(object) = value.as_object() else {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-agent-request-invalid", None, None, None);
    };
    for field in ["schema", "intent_id", "transition", "version", "timestamp"] {
        if !object.contains_key(field) {
            return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-staff-kernel-missing", None, None, None);
        }
    }
    if object.get("schema").and_then(serde_json::Value::as_str) != Some("caduceus.staff.v1") {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-staff-schema-foreign", None, None, None);
    }
    if object.get("transition").and_then(serde_json::Value::as_str) != Some("exousia.open") {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-agent-transition-invalid", None, None, None);
    }
    let Some(pin) = object
        .get("flags")
        .and_then(serde_json::Value::as_object)
        .and_then(|flags| flags.get("exousia"))
        .and_then(serde_json::Value::as_object)
        .and_then(|exousia| exousia.get("pin"))
        .and_then(serde_json::Value::as_str)
        .filter(|pin| !pin.is_empty() && pin.len() <= 256)
    else {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "exousia-pin-required", None, None, None);
    };
    let _pin_is_process_memory_only = pin;
    let Some(target) = object.get("target").and_then(serde_json::Value::as_object) else {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-agent-target-invalid", None, None, None);
    };
    let Some(service) = target.get("service").and_then(serde_json::Value::as_str).map(str::trim).filter(|service| is_safe_service_name(service) && service.len() <= 128) else {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-agent-service-invalid", None, None, None);
    };
    let Some(action) = target.get("action").and_then(serde_json::Value::as_str).map(str::trim).filter(|action| portal_service_action_allowed(action)) else {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-agent-action-invalid", Some(service), None, None);
    };
    let expected_document = agent_service_document(action);
    let Some(document) = target.get("document").and_then(serde_json::Value::as_str) else {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-agent-document-invalid", Some(service), Some(action), None);
    };
    if document != expected_document {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-agent-target-mismatch", Some(service), Some(action), None);
    }
    let portals = match read_portals_config().await {
        Ok(config) => config.portals,
        Err(signal) => return agent_service_refusal(StatusCode::FORBIDDEN, &signal, Some(service), Some(action), None),
    };
    if !portal_service_is_allowlisted(service, &portals) {
        return agent_service_refusal(
            StatusCode::FORBIDDEN,
            "portal-service-not-allowlisted",
            Some(service),
            Some(action),
            None,
        );
    }
    if !agent_service_peer_allowed(connect_info) {
        return agent_service_refusal(
            StatusCode::TOO_MANY_REQUESTS,
            "coronatio-exousia-agent-rate-limited",
            Some(service),
            Some(action),
            None,
        );
    }

    // Own the scoped attendance until invalidation even if the HTTP caller leaves.
    let (service, action, document) = (service.to_owned(), action.to_owned(), document.to_owned());
    let scope = load_trace::current();
    let work = async move {
        let access = crate::bands::caduceus_access::CaduceusAccessClient::default();
        let opened = access.attendance_open_raw_envelope(&body).await;
        let Some(attendance) = opened.proof else {
            return agent_service_refusal(
                attendance_failure_status(&opened),
                &opened.receipt.code,
                Some(&service),
                Some(&action),
                Some(agent_receipt_from_attendance(&opened)),
            );
        };
        let action_path = format!("/api/v1/appliance/service/{service}/{action}");
        let action_readback = caduceus_http_json_with_attendance_and_document(
            "POST",
            &action_path,
            serde_json::json!({}),
            Some(&attendance),
            Some(&document),
        ).await;
        // This is deliberately unconditional: action refusal is not permission to
        // retain the scoped attendance opened for the sibling agent lane.
        let invalidation = access.attendance_invalidate(&attendance, &document).await;
        state.attendance_cache.bust_attendance_projection(&attendance, &document, "attendance-invalidated");
        agent_service_response(&service, &action, action_readback, invalidation)
    };
    tokio::spawn(async move {
        match scope {
            Some(scope) => load_trace::in_scope(scope, work).await,
            None => work.await,
        }
    }).await.unwrap_or_else(|_| agent_service_refusal(
        StatusCode::SERVICE_UNAVAILABLE, "caduceus-agent-task-failed", None, None, None,
    ))
}

const AGENT_SERVICE_DOCUMENT_PREFIX: &str = "/api/v1/appliance/service/{service}/";

fn agent_service_document(action: &str) -> String {
    format!("{AGENT_SERVICE_DOCUMENT_PREFIX}{action}")
}

fn agent_receipt_from_attendance(call: &crate::bands::caduceus_access::AttendanceCall) -> serde_json::Value {
    serde_json::json!({
        "redacted": true,
        "ok": call.receipt.ok,
        "status": call.receipt.status,
        "first_missing_signal": crate::bands::caduceus::wire_receipt_signal(&safe_access_code(&call.receipt.code)),
    })
}

fn agent_service_refusal(
    status: StatusCode,
    signal: &str,
    service: Option<&str>,
    action: Option<&str>,
    receipt: Option<serde_json::Value>,
) -> Response {
    let mut body = serde_json::json!({
        "schema": "coronatio.exousia.agent.service.v1",
        "ok": false,
        "success": false,
        "active": false,
        "first_missing_signal": crate::bands::caduceus::wire_receipt_signal(&safe_access_code(signal)),
    });
    if let Some(service) = service { body["service"] = serde_json::Value::String(service.to_string()); }
    if let Some(action) = action { body["action"] = serde_json::Value::String(action.to_string()); }
    if let Some(receipt) = receipt { body["receipt"] = receipt; }
    (status, Json(body)).into_response()
}

fn redacted_agent_service_receipt(readback: &CaduceusHttpReadback) -> serde_json::Value {
    let body = &readback.body;
    serde_json::json!({
        "redacted": true,
        "ok": readback.ok,
        "status": readback.status,
        "active": body.get("active").and_then(serde_json::Value::as_bool).unwrap_or(false),
        "first_missing_signal": crate::bands::caduceus::wire_receipt_signal(&safe_access_code(&readback.first_missing_signal)),
    })
}

fn agent_service_response(
    service: &str,
    action: &str,
    action_readback: CaduceusHttpReadback,
    invalidation: crate::bands::caduceus_access::AttendanceCall,
) -> Response {
    let mut success = action_readback.ok;
    let mut signal = if action_readback.ok { "none".to_string() } else { safe_access_code(&action_readback.first_missing_signal) };
    if success && !invalidation.receipt.ok {
        success = false;
        signal = "caduceus-attendance-invalidate-failed".to_string();
    }
    let status = if success {
        StatusCode::OK
    } else if !invalidation.receipt.ok && signal == "caduceus-attendance-invalidate-failed" {
        attendance_failure_status(&invalidation)
    } else if action_readback.status >= 400 && action_readback.status <= 599 {
        StatusCode::from_u16(action_readback.status).unwrap_or(StatusCode::SERVICE_UNAVAILABLE)
    } else {
        mutation_response_status(&action_readback)
    };
    let body = serde_json::json!({
        "schema": "coronatio.exousia.agent.service.v1",
        "ok": success,
        "success": success,
        "service": service,
        "action": action,
        "active": action_readback.body.get("active").and_then(serde_json::Value::as_bool).unwrap_or(false),
        "first_missing_signal": crate::bands::caduceus::wire_receipt_signal(&signal),
        "receipt": redacted_agent_service_receipt(&action_readback),
    });
    (status, Json(body)).into_response()
}

pub(crate) async fn caduceus_agent_posture_route() -> Response {
    let readback = caduceus_http("POST", "/api/v1/appliance/exousia-attendance/read-exousia-posture-bound-or-unbound").await;
    let source = &readback.body;
    let mut body = serde_json::json!({
        "schema": "coronatio.exousia.agent.posture.v1",
        "ok": readback.ok,
        "first_missing_signal": crate::bands::caduceus::wire_receipt_signal(&safe_access_code(&readback.first_missing_signal)),
    });
    if let Some(bound) = source.get("bound").and_then(serde_json::Value::as_bool) {
        body["bound"] = serde_json::Value::Bool(bound);
    }
    for field in ["posture"] {
        if let Some(value) = source.get(field).and_then(serde_json::Value::as_str) {
            body[field] = serde_json::Value::String(value.to_string());
        }
    }
    let status = if readback.status == 0 {
        StatusCode::SERVICE_UNAVAILABLE
    } else {
        StatusCode::from_u16(readback.status).unwrap_or(StatusCode::BAD_GATEWAY)
    };
    (status, Json(body)).into_response()
}
