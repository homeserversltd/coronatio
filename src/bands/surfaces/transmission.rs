use axum::extract::State;
use crate::bands::contracts::AppState;
use axum::Json;
use axum::body::{Body, Bytes};
use axum::http::{header, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use crate::bands::caduceus::{caduceus_http, caduceus_socket_path, CaduceusHttpReadback};
use crate::bands::iris::Session;
use crate::bands::mutation_authority::{
    caduceus_actuate_json_with_timeout, mutation_authority, mutation_response_status,
};
use crate::bands::router_readback::session_projection_from_headers;
use std::time::Duration;

pub(crate) const TRANSMISSION_KEYS_READ_TARGET: &str = "/api/v1/network/transmission-service-keys/read-which-transmission-service-keys-are-present-without-their-values";
pub(crate) const TRANSMISSION_KEYS_REPLACE_TARGET: &str = "/api/v1/network/transmission-service-keys/set-the-username-and-password-of-a-transmission-service-other-than-the-daemon";
const TRANSMISSION_KEYS_ROTATE_TARGET: &str = "/api/v1/network/transmission-service-keys/rotate-the-transmission-daemon-login-password-to-a-newly-generated-one";
const TRANSMISSION_VPN_SETTINGS_READ_TARGET: &str = "/api/v1/settings/transmission-vpn-settings/read-the-transmission-vpn-settings-from-the-appliance-config";
const TRANSMISSION_VPN_SETTINGS_SET_TARGET: &str = "/api/v1/settings/transmission-vpn-settings/set-the-transmission-vpn-settings-in-the-appliance-config-atomically";

pub(super) async fn transmission_vpn_look_route() -> Response {
    let signal = match tokio::time::timeout(Duration::from_secs(3), relay_transmission_vpn_look()).await {
        Ok(Ok(response)) => return response,
        Ok(Err(signal)) => signal,
        Err(_) => "caduceus-vpn-look-timeout",
    };
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(serde_json::json!({"ok": false, "firstMissingSignal": signal})),
    )
        .into_response()
}

async fn relay_transmission_vpn_look() -> Result<Response, &'static str> {
    use http_body_util::{BodyExt, Empty};

    // The JSON helper projects replies. This door carries the upstream bytes intact.
    let stream = tokio::net::UnixStream::connect(caduceus_socket_path())
        .await
        .map_err(|_| "caduceus-unreachable")?;
    let (mut sender, connection) =
        hyper::client::conn::http1::handshake(hyper_util::rt::TokioIo::new(stream))
            .await
            .map_err(|_| "caduceus-vpn-look-transport-failed")?;
    let request = hyper::Request::builder()
        .method(Method::POST)
        .uri("/api/v1/network/transmission-vpn-tunnel/verify-the-transmission-vpn-tunnel-now-through-its-status-look")
        .header(header::HOST, "caduceus.local")
        .header(header::CONNECTION, "close")
        .header(header::CONTENT_LENGTH, "0")
        .body(Empty::<Bytes>::new())
        .expect("fixed VPN look request");
    let reply = async move {
        let (parts, body) = sender.send_request(request).await?.into_parts();
        let mut response = Response::new(Body::from(body.collect().await?.to_bytes()));
        *response.status_mut() = parts.status;
        if let Some(content_type) = parts.headers.get(header::CONTENT_TYPE) {
            response.headers_mut().insert(header::CONTENT_TYPE, content_type.clone());
        }
        Ok(response)
    };
    tokio::try_join!(connection, reply)
        .map(|(_, response)| response)
        .map_err(|_| "caduceus-vpn-look-transport-failed")
}

pub(super) async fn transmission_vpn_settings_get_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    if session_projection_from_headers(&state.attendance_cache, &headers).await != Session::Admin {
        return (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({
                "ok": false,
                "firstMissingSignal": "admin-session-required"
            })),
        ).into_response();
    }
    let readback = caduceus_http("POST", TRANSMISSION_VPN_SETTINGS_READ_TARGET).await;
    let status = if readback.ok {
        StatusCode::OK
    } else if (400..=599).contains(&readback.status) {
        StatusCode::from_u16(readback.status).unwrap_or(StatusCode::SERVICE_UNAVAILABLE)
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (status, Json(readback.body)).into_response()
}

pub(super) async fn transmission_vpn_settings_post_route(State(state): State<AppState>, headers: axum::http::HeaderMap, body: Bytes) -> Response {
    let payload: serde_json::Value = match serde_json::from_slice(&body) {
        Ok(value) => value,
        Err(_) => return transmission_vpn_settings_invalid_request_response(),
    };
    if !payload.is_object() {
        return transmission_vpn_settings_invalid_request_response();
    }
    let request_headers = headers.clone();
    let readback = caduceus_actuate_json_with_timeout(
            &mutation_authority(&state.attendance_cache),
            &request_headers,
            TRANSMISSION_VPN_SETTINGS_SET_TARGET,
            payload,
            std::time::Duration::from_secs(30),
        ).await;
    let local_refusal = readback.body == serde_json::json!({"error": "caduceus-mutation-refused"});
    let status = if readback.ok {
        StatusCode::OK
    } else if !local_refusal && (400..=599).contains(&readback.status) {
        StatusCode::from_u16(readback.status).unwrap_or_else(|_| mutation_response_status(&readback))
    } else {
        mutation_response_status(&readback)
    };
    let failure_signal = (!readback.ok).then(|| transmission_vpn_settings_refusal_signal(&readback));
    let mut body = readback.body;
    if let Some(signal) = failure_signal {
        if let Some(object) = body.as_object_mut() {
            object.insert("firstMissingSignal".to_string(), serde_json::Value::String(signal));
        } else {
            body = serde_json::json!({"readback": body, "firstMissingSignal": signal});
        }
    }
    (status, Json(body)).into_response()
}

fn transmission_vpn_settings_refusal_signal(readback: &CaduceusHttpReadback) -> String {
    let is_safe_named_signal = |candidate: &str| {
        ["caduceus-", "transmission-", "agathodaimon-"]
            .iter()
            .any(|prefix| candidate.starts_with(prefix) && candidate.len() > prefix.len())
            && candidate != "none"
            && candidate.len() <= 160
            && candidate.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
    };
    let body_signal = readback.body.get("firstMissingSignal")
        .or_else(|| readback.body.get("first_missing_signal"))
        .and_then(serde_json::Value::as_str);
    body_signal
        .filter(|candidate| is_safe_named_signal(candidate))
        .or_else(|| is_safe_named_signal(&readback.first_missing_signal).then_some(readback.first_missing_signal.as_str()))
        .unwrap_or("transmission-vpn-settings-refused")
        .to_string()
}

fn transmission_vpn_settings_invalid_request_response() -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(serde_json::json!({
            "ok": false,
            "accepted": false,
            "firstMissingSignal": "transmission-vpn-settings-request-invalid"
        })),
    ).into_response()
}

pub(super) async fn transmission_keys_route() -> Response {
    transmission_keys_read_response(caduceus_http("POST", TRANSMISSION_KEYS_READ_TARGET).await)
}

fn transmission_keys_read_response(readback: CaduceusHttpReadback) -> Response {
    let (pia, transmission) = transmission_keys_presence(&readback.body);
    let complete = pia.is_some() && transmission.is_some();
    let ok = readback.ok && complete;
    let signal = if ok {
        "none".to_string()
    } else if readback.ok {
        "transmission-keys-presence-unavailable".to_string()
    } else {
        transmission_named_signal(&readback.body, &readback.first_missing_signal, &[])
    };
    let status = if ok {
        StatusCode::OK
    } else if (400..=599).contains(&readback.status) {
        StatusCode::from_u16(readback.status).unwrap_or(StatusCode::SERVICE_UNAVAILABLE)
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (
        status,
        Json(serde_json::json!({
            "schema": "coronatio.transmission.keys.read.v1",
            "ok": ok,
            "presence": {"pia": pia, "transmission": transmission},
            "firstMissingSignal": signal
        })),
    ).into_response()
}

pub(crate) fn transmission_keys_presence(body: &serde_json::Value) -> (Option<bool>, Option<bool>) {
    let presence = body.get("presence").or_else(|| body.get("keys")).unwrap_or(body);
    (transmission_key_present(presence.get("pia")), transmission_key_present(presence.get("transmission")))
}

fn transmission_key_present(value: Option<&serde_json::Value>) -> Option<bool> {
    let value = value?;
    if let Some(present) = value.as_bool() {
        return Some(present);
    }
    if let Some(status) = value.as_str() {
        return match status {
            "present" => Some(true),
            "absent" => Some(false),
            _ => None,
        };
    }
    if let Some(present) = value.get("present").and_then(serde_json::Value::as_bool) {
        return Some(present);
    }
    match value.get("status").and_then(serde_json::Value::as_str) {
        Some("present") => Some(true),
        Some("absent") => Some(false),
        _ => None,
    }
}

pub(super) async fn transmission_keys_replace_route(State(state): State<AppState>, headers: axum::http::HeaderMap, body: Bytes) -> Response {
    let payload: serde_json::Value = match serde_json::from_slice(&body) {
        Ok(value) => value,
        Err(_) => return transmission_keys_invalid_request_response(),
    };
    let service = payload.get("service").and_then(serde_json::Value::as_str);
    let username = payload.get("username").and_then(serde_json::Value::as_str);
    let password = payload.get("password").and_then(serde_json::Value::as_str);
    let (Some(service @ ("pia" | "transmission")), Some(username), Some(password)) = (service, username, password) else {
        return transmission_keys_invalid_request_response();
    };
    if username.is_empty() || password.is_empty() {
        return transmission_keys_invalid_request_response();
    }

    let downstream = serde_json::json!({"service":service,"username":username,"password":password});
    let readback = caduceus_actuate_json_with_timeout(
            &mutation_authority(&state.attendance_cache),
            &headers,
            TRANSMISSION_KEYS_REPLACE_TARGET,
            downstream,
            std::time::Duration::from_secs(180),
        ).await;
    transmission_keys_mutation_response(readback, &[username, password])
}

pub(super) async fn transmission_keys_rotate_route(State(state): State<AppState>, headers: axum::http::HeaderMap, _body: Bytes) -> Response {
    let readback = caduceus_actuate_json_with_timeout(
            &mutation_authority(&state.attendance_cache),
            &headers,
            TRANSMISSION_KEYS_ROTATE_TARGET,
            serde_json::json!({"service":"transmission"}),
            std::time::Duration::from_secs(180),
        ).await;
    transmission_keys_mutation_response(readback, &[])
}

fn transmission_keys_invalid_request_response() -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(serde_json::json!({
            "schema": "coronatio.transmission.keys.mutation.v1",
            "ok": false,
            "accepted": false,
            "firstMissingSignal": "transmission-keys-request-invalid"
        })),
    ).into_response()
}

fn transmission_keys_mutation_response(readback: CaduceusHttpReadback, forbidden: &[&str]) -> Response {
    let semantic_success = readback.body.get("ok")
        .and_then(serde_json::Value::as_bool)
        .or_else(|| readback.body.get("success").and_then(serde_json::Value::as_bool))
        .unwrap_or(readback.ok);
    let ok = readback.ok && semantic_success;
    let signal = if ok {
        "none".to_string()
    } else {
        transmission_named_signal(&readback.body, &readback.first_missing_signal, forbidden)
    };
    let status = if ok {
        StatusCode::OK
    } else if (400..=599).contains(&readback.status) {
        StatusCode::from_u16(readback.status).unwrap_or(StatusCode::SERVICE_UNAVAILABLE)
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (
        status,
        Json(serde_json::json!({
            "schema": "coronatio.transmission.keys.mutation.v1",
            "ok": ok,
            "accepted": ok,
            "firstMissingSignal": signal
        })),
    ).into_response()
}

fn transmission_named_signal(body: &serde_json::Value, fallback: &str, forbidden: &[&str]) -> String {
    let candidate = body.get("firstMissingSignal")
        .or_else(|| body.get("first_missing_signal"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or(fallback);
    let named_downstream_signal = ["caduceus-", "transmission-", "agathodaimon-"]
        .iter()
        .any(|prefix| candidate.starts_with(prefix) && candidate.len() > prefix.len());
    let safe = named_downstream_signal
        && !candidate.is_empty()
        && candidate != "none"
        && candidate.len() <= 160
        && candidate.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
        && !forbidden.iter().any(|secret| !secret.is_empty() && candidate.contains(secret));
    if safe { candidate.to_string() } else { "transmission-keys-refused".to_string() }
}
