use std::sync::Arc;
use crate::bands::caduceus_access::AttendanceCacheService;
use axum::extract::State;
use crate::bands::contracts::AppState;
use axum::Json;
use axum::body::Bytes;
use axum::http::{Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use crate::bands::indicators;
use crate::bands::caduceus::{CaduceusHttpReadback, hyalos_tail_readback};
use crate::bands::indicators::{collect_indicator_topic_for_request, IndicatorTopicSample};
use crate::bands::iris::Session;
use crate::bands::mutation_authority::{
    caduceus_actuate_json_with_timeout, caduceus_actuate_with_timeout, mutation_authority,
    mutation_response_status,
};
use crate::bands::router_readback::session_projection_from_headers;
use std::time::Duration;

// Axum 0.7 treated any JSON extraction failure as a missing optional body.
// Keep that policy for handlers that supply their own defaults or refusals.
pub(super) struct OptionalJson<T>(pub(super) Option<Json<T>>);

impl<T, S> axum::extract::FromRequest<S> for OptionalJson<T>
where
    T: serde::de::DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = std::convert::Infallible;

    async fn from_request(request: axum::extract::Request, state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(Json::<T>::from_request(request, state).await.ok()))
    }
}

pub(super) async fn homeserver_logs_hyalos_route(State(state): State<AppState>, headers: axum::http::HeaderMap, method: Method, uri: Uri) -> Response {
    let path = uri.path();
    match session_projection_from_headers(&state.attendance_cache, &headers).await {
        Session::Admin => {
            let readback = hyalos_tail_readback(None, 100).await;
            let events = readback
                .body
                .get("events")
                .and_then(serde_json::Value::as_array)
                .cloned()
                .unwrap_or_default();
            let logs = events
                .iter()
                .filter_map(|event| event.get("message").and_then(serde_json::Value::as_str))
                .collect::<Vec<_>>()
                .join("\n");
            let ok = readback.ok;
            (
                if ok { StatusCode::OK } else { StatusCode::SERVICE_UNAVAILABLE },
                Json(serde_json::json!({
                    "schema": "coronatio.admin.logs.homeserver.v1",
                    "ok": ok,
                    "success": ok,
                    "method": method.as_str(),
                    "path": path,
                    "family": homeserver_route_family(path),
                    "logs": logs,
                    "events": events,
                    "authority": "Caduceus Hyalos tail membrane",
                    "caduceus": readback,
                    "firstMissingSignal": if ok { "none" } else { readback.first_missing_signal.as_str() }
                })),
            )
                .into_response()
        }
        Session::Guest => (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({
                "schema": "coronatio.admin.logs.homeserver.v1",
                "ok": false,
                "success": false,
                "firstMissingSignal": "caduceus-attendance-admin-scope-required",
            })),
        )
            .into_response(),
    }
}

pub(super) async fn indicator_legacy_read_route(State(state): State<AppState>, headers: axum::http::HeaderMap, uri: Uri) -> Response {
    let path = uri.path();
    let topic = match path {
        "/api/status/services" => "services.status",
        "/api/status/tailscale" => "tailscale.status",
        "/api/status/vpn/pia" | "/api/status/vpn/transmission" => "vpn.status",
        _ => return (StatusCode::NOT_FOUND, Json(serde_json::json!({"firstMissingSignal":"coronatio-indicator-route-unknown"}))).into_response(),
    };
    let (session, sample) = collect_indicator_topic_for_request(&state.attendance_cache, topic, &headers).await;
    indicator_projection_response(path, topic, session, sample)
}

pub(super) async fn internet_status_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    let (session, sample) = collect_indicator_topic_for_request(&state.attendance_cache, "internet.status", &headers).await;
    indicator_projection_response("/api/status", "internet.status", session, sample)
}

pub(super) fn caduceus_source_status(readback: &CaduceusHttpReadback) -> StatusCode {
    if readback.status != 0 {
        StatusCode::from_u16(readback.status).unwrap_or(StatusCode::SERVICE_UNAVAILABLE)
    } else {
        mutation_response_status(readback)
    }
}

fn indicator_projection_response(path: &str, topic: &str, session: Session, sample: IndicatorTopicSample) -> Response {
    let unavailable = sample.unavailable_signal;
    let mut body = sample.snapshot;
    if let Some(object) = body.as_object_mut() {
        object.insert("schema".to_owned(), serde_json::Value::String("coronatio.indicator.topic.v1".to_owned()));
        object.insert("ok".to_owned(), serde_json::Value::Bool(unavailable.is_none()));
        object.insert("success".to_owned(), serde_json::Value::Bool(unavailable.is_none()));
        object.insert("topicId".to_owned(), serde_json::Value::String(topic.to_owned()));
        object.insert("path".to_owned(), serde_json::Value::String(path.to_owned()));
        if topic == "vpn.status" {
            if let Some(state) = sample.indicator_state {
                object.insert("indicatorState".to_owned(), serde_json::Value::String(state.to_owned()));
            }
        }
        if let Some(signal) = unavailable.as_ref() {
            let existing = object.get("firstMissingSignal").and_then(serde_json::Value::as_str);
            if existing.is_none_or(|value| value.is_empty() || value == "none") {
                object.insert("firstMissingSignal".to_owned(), serde_json::Value::String(signal.clone()));
            } else if session == Session::Admin {
                object.insert("adminFirstMissingSignal".to_owned(), serde_json::Value::String(signal.clone()));
            }
        }
        object.entry("firstMissingSignal".to_owned()).or_insert(serde_json::Value::String("none".to_owned()));
    }
    (
        if unavailable.is_some() { StatusCode::SERVICE_UNAVAILABLE } else { StatusCode::OK },
        Json(body),
    ).into_response()
}

pub(super) async fn tailscale_config_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    tailscale_config_read_response(&state.attendance_cache, &headers).await
}

async fn tailscale_config_read_response(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap) -> Response {
    let (session, sample) = collect_indicator_topic_for_request(attendance_cache, "tailscale.status", headers).await;
    if session != Session::Admin {
        return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({
            "schema":"coronatio.tailscale.config.v1","ok":false,"tailnet":null,
            "firstMissingSignal":sample.unavailable_signal.unwrap_or_else(|| "caduceus-attendance-admin-scope-required".to_owned())
        }))).into_response();
    }
    let signal = sample.unavailable_signal;
    let tailnet = sample.snapshot.get("tailnet").cloned().unwrap_or(serde_json::Value::Null);
    let ok = signal.is_none() && !tailnet.is_null();
    (
        if ok { StatusCode::OK } else { StatusCode::SERVICE_UNAVAILABLE },
        Json(serde_json::json!({
            "schema":"coronatio.tailscale.config.v1","ok":ok,"tailnet":tailnet,
            "firstMissingSignal":signal.unwrap_or_else(|| if tailnet.is_null() { "caduceus-stats-tailscale-tailnet-unavailable".to_owned() } else { "none".to_owned() })
        })),
    ).into_response()
}

pub(super) async fn tailscale_mutation_route(State(state): State<AppState>, headers: axum::http::HeaderMap, uri: Uri, body: Bytes) -> Response {
    let mut authkey_for_redaction = None;
    let (action, caduceus_path, request_body) = match uri.path() {
        "/api/status/tailscale/connect" => ("connect", "/api/v1/network/tailscaled/on-the-tailscaled-link-and-offer-the-home-network-route", None),
        "/api/status/tailscale/disconnect" => ("disconnect", "/api/v1/network/tailscaled/off-the-tailscaled-link", None),
        "/api/status/tailscale/enable" => ("enable", "/api/v1/network/tailscaled/enable-the-tailscaled-unit", None),
        "/api/status/tailscale/disable" => ("disable", "/api/v1/network/tailscaled/disable-the-tailscaled-unit", None),
        "/api/status/tailscale/authkey" => {
            let payload = match serde_json::from_slice::<serde_json::Value>(&body) {
                Ok(value) => value,
                Err(_) => return tailscale_mutation_refusal("tailscale-authkey-payload-invalid"),
            };
            let key = payload.get("authKey").or_else(|| payload.get("key")).and_then(serde_json::Value::as_str);
            let Some(key) = key.filter(|value| !value.is_empty()) else { return tailscale_mutation_refusal("tailscale-authkey-required"); };
            authkey_for_redaction = Some(key.to_owned());
            ("authkey", "/api/v1/network/tailscaled/connect-the-tailscaled-link-to-the-tailnet-with-an-auth-key-read-from-stdin", Some(serde_json::json!({"key":key})))
        }
        "/api/status/tailscale/update-tailnet" | "/api/status/tailscale/config" => {
            let payload = match serde_json::from_slice::<serde_json::Value>(&body) {
                Ok(value) => value,
                Err(_) => return tailscale_mutation_refusal("tailscale-tailnet-payload-invalid"),
            };
            let name = payload.get("tailnetName").and_then(serde_json::Value::as_str).filter(|value| !value.trim().is_empty())
                .or_else(|| payload.get("name").and_then(serde_json::Value::as_str).filter(|value| !value.trim().is_empty()));
            let request = match name {
                Some(name) => serde_json::json!({"name":name}),
                None => serde_json::json!({}),
            };
            ("update-tailnet", "/api/v1/network/tailscaled/sync-the-appliance-config-and-nginx-sources-to-the-live-tailnet-name", Some(request))
        }
        _ => return tailscale_mutation_refusal("coronatio-tailscale-mutation-route-unknown"),
    };
    let timeout = match action {
        "authkey" => Duration::from_secs(35),
        "update-tailnet" => Duration::from_secs(365),
        "enable" | "disable" => Duration::from_secs(70),
        _ => Duration::from_secs(40),
    };
    let headers = headers.clone();
    let caduceus_path = caduceus_path.to_owned();
    let readback = {
        let authority = mutation_authority(&state.attendance_cache);
        match request_body {
            Some(request_body) => caduceus_actuate_json_with_timeout(
                &authority, &headers, &caduceus_path, request_body, timeout,
            ).await,
            None => caduceus_actuate_with_timeout(
                &authority, &headers, &caduceus_path, timeout,
            ).await,
        }
    };
    if readback.ok {
        indicators::invalidate_caduceus_stats_sample();
        if action == "update-tailnet" {
            indicators::invalidate_indicator_metadata();
        }
    }
    let status = caduceus_source_status(&readback);
    let ok = readback.ok;
    let real_signal = readback.first_missing_signal.clone();
    let body = if let Some(key) = authkey_for_redaction.as_deref() {
        // Keep the real refusal signal; only the submitted key is redacted.
        let body = redact_tailscale_authkey_value(readback.body, key);
        if !ok && !body.is_object() {
            serde_json::json!({"ok":false,"receipt":body,"firstMissingSignal":redact_tailscale_authkey_value(serde_json::Value::String(real_signal), key)})
        } else {
            body
        }
    } else {
        readback.body
    };
    (status, Json(body)).into_response()
}

fn redact_tailscale_authkey_value(value: serde_json::Value, key: &str) -> serde_json::Value {
    match value {
        serde_json::Value::String(value) => serde_json::Value::String(value.replace(key, "[redacted]")),
        serde_json::Value::Array(values) => serde_json::Value::Array(
            values.into_iter().map(|value| redact_tailscale_authkey_value(value, key)).collect(),
        ),
        serde_json::Value::Object(values) => serde_json::Value::Object(
            values.into_iter()
                .map(|(name, value)| (
                    name.replace(key, "[redacted]"),
                    redact_tailscale_authkey_value(value, key),
                ))
                .collect(),
        ),
        value => value,
    }
}


fn tailscale_mutation_refusal(signal: &str) -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(serde_json::json!({"schema":"coronatio.tailscale.mutation.v1","ok":false,"success":false,"firstMissingSignal":signal})),
    ).into_response()
}

pub(super) async fn uptime_route() -> impl IntoResponse {
    let readback = indicators::caduceus_stats_sample().await;
    let (uptime_seconds, first_missing_signal) = match readback {
        sample if sample.ok => {
            let seconds = sample.body.get("uptime")
                .and_then(|uptime| uptime.get("seconds"))
                .and_then(serde_json::Value::as_f64)
                .map(|seconds| seconds.round() as u64);
            let signal = if seconds.is_some() { "none" } else { "uptime-unavailable" };
            (seconds, signal.to_string())
        }
        sample => (None, sample.first_missing_signal),
    };
    let uptime = uptime_seconds
        .map(format_duration)
        .unwrap_or_else(|| "uptime unavailable".to_string());
    (
        StatusCode::OK,
        Json(serde_json::json!({
            "schema": "coronatio.uptime.v1",
            "ok": uptime_seconds.is_some(),
            "path": "/api/uptime",
            "uptime": uptime,
            "uptimeSeconds": uptime_seconds,
            "firstMissingSignal": first_missing_signal
        })),
    )
        .into_response()
}

fn format_duration(mut seconds: u64) -> String {
    let days = seconds / 86_400;
    seconds %= 86_400;
    let hours = seconds / 3_600;
    seconds %= 3_600;
    let minutes = seconds / 60;
    if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else {
        format!("{minutes}m")
    }
}

pub(crate) fn homeserver_route_family(path: &str) -> &'static str {
    if path.contains("/storage/") || path.contains("/vault") || path.contains("/crypto") || path.contains("/keyman") {
        "admin-storage"
    } else if path.contains("/updates") || path.contains("/system/update") || path.contains("/backup") {
        "update-and-backup"
    } else if path.contains("tailscale") || path.contains("vpn") || path.contains("network") || path.contains("dhcp") || path.contains("kea") || path.contains("wakeonlan") {
        "network-control"
    } else if path.contains("upload") || path.contains("files") {
        "file-ingress"
    } else if path.contains("portals") || path.contains("service/control") {
        "portal-service"
    } else if path.contains("tabs") || path.contains("setstarredtab") {
        "tab-registry"
    } else {
        "crown-route"
    }
}
