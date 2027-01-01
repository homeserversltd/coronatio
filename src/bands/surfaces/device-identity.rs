use std::sync::Arc;
use crate::bands::caduceus_access::AttendanceCacheService;
use axum::extract::State;
use crate::bands::contracts::AppState;
use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use crate::bands::caduceus::{
    caduceus_http, caduceus_http_json, caduceus_http_json_with_attendance_and_document,
};
use crate::bands::caduceus_access::{attendance_from_headers, document_incarnation_from_headers};
use crate::bands::iris::Session;
use crate::bands::mutation_authority::{
    caduceus_actuate_json, mutation_authority, mutation_response_status,
    translation_debt_readback,
};
use crate::bands::router_readback::session_from_headers;
use super::OptionalJson;

fn device_identity_refusal(path: &str) -> Response {
    (StatusCode::UNAUTHORIZED, Json(serde_json::json!({
        "ok": false,
        "error": "admin-session-required", "first_missing_signal": "admin-session-required", "path": path
    }))).into_response()
}

pub(super) async fn device_identity_admin(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap, path: &str) -> Option<Response> {
    (session_from_headers(attendance_cache, headers).await != Session::Admin).then(|| device_identity_refusal(path))
}

// Caduceus recast routes carry successful results in the actuator envelope.
// Coronatio owns this crossing and returns only the stable client projection.
pub(crate) fn device_identity_payload(body: serde_json::Value) -> serde_json::Value {
    body.get("payload")
        .and_then(|payload| {
            payload
                .get("result")
                .cloned()
                .or_else(|| Some(payload.clone()))
        })
        .unwrap_or(body)
}

async fn device_identity_read(attendance_cache: &Arc<AttendanceCacheService>, path: &str, target: Option<&str>, headers: &axum::http::HeaderMap) -> Response {
    if let Some(refusal) = device_identity_admin(attendance_cache, headers, path).await {
        return refusal;
    }
    let verbatim = matches!(path, "/api/network/device" | "/api/network/dhcp/boundary" | "/api/network/dns/read");
    let readback = match target {
        Some(target) if path == "/api/network/dhcp/reservations" => caduceus_http_json_with_attendance_and_document(
            "POST", target, serde_json::json!({}), attendance_from_headers(headers).as_ref(),
            document_incarnation_from_headers(headers).as_deref(),
        ).await,
        Some(target) if path == "/api/network/dhcp/leases" => caduceus_http_json("POST", target, serde_json::json!({}), None).await,
        Some(target) if verbatim => caduceus_http_json("POST", target, serde_json::json!({}), None).await,
        Some(target) => caduceus_http("GET", target).await,
        None => translation_debt_readback(
            "GET",
            path,
            match path {
                "/api/network/device" => Some("/api/v1/network/device"),
                "/api/network/dhcp/reservations" => Some("/api/v1/network/dhcp/reservations"),
                _ => None,
            },
            None,
        ),
    };
    if readback.ok {
        let payload = if verbatim {
            readback.body.get("result").cloned().unwrap_or(readback.body)
        } else {
            device_identity_payload(readback.body)
        };
        let payload = if path == "/api/network/dhcp/boundary" {
            payload
                .as_array()
                .filter(|entries| entries.len() == 1)
                .and_then(|entries| entries.first())
                .filter(|entry| entry.is_object())
                .cloned()
                .unwrap_or(payload)
        } else {
            payload
        };
        return (StatusCode::OK, Json(payload)).into_response();
    }
    (StatusCode::SERVICE_UNAVAILABLE, Json(serde_json::json!({
        "ok": false, "path": path,
        "authority": "Caduceus network identity", "first_missing_signal": crate::bands::caduceus::wire_receipt_signal(&readback.first_missing_signal)
    }))).into_response()
}

pub(super) async fn device_roster_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    device_identity_read(&state.attendance_cache, "/api/network/device", Some("/api/v1/network/identity/device/list"), &headers).await
}
pub(super) async fn device_boundary_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    device_identity_read(&state.attendance_cache, "/api/network/dhcp/boundary", Some("/api/v1/network/kea-dhcp/read-the-pool-boundary-of-the-kea-dhcp4-subnet"), &headers).await
}
pub(super) async fn device_leases_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    device_identity_read(&state.attendance_cache, "/api/network/dhcp/leases", Some("/api/v1/network/kea-dhcp/list-the-dhcp-leases-from-the-kea-lease-file"), &headers).await
}
pub(super) async fn device_reservations_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    device_identity_read(&state.attendance_cache, "/api/network/dhcp/reservations", Some("/api/v1/network/kea-dhcp/list-the-dhcp-reservations-from-the-kea-configuration"), &headers).await
}
pub(super) async fn device_dns_read_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    device_identity_read(&state.attendance_cache, "/api/network/dns/read", Some("/api/v1/network/unbound-dns-records/list-every-local-dns-record-with-where-it-is-declared"), &headers).await
}

pub(super) async fn device_claim_route(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    OptionalJson(payload): OptionalJson<serde_json::Value>,
) -> Response {
    let path = "/api/network/device/claim";
    let direct_path = "/api/v1/network/identity/claim";
    if let Some(refusal) = device_identity_admin(&state.attendance_cache, &headers, path).await {
        return refusal;
    }
    let page = payload.map(|Json(v)| v).unwrap_or_else(|| serde_json::json!({}));
    let mut claim = serde_json::Map::new();
    for key in ["mac", "hostname"] {
        if let Some(value) = page.get(key) {
            claim.insert(key.to_owned(), value.clone());
        }
    }
    if let Some(ip) = page.get("ip").filter(|ip| ip.as_str().is_some_and(|s| !s.is_empty())) {
        claim.insert("ip".to_owned(), ip.clone());
    }
    if page.get("autoIp").and_then(|v| v.as_bool()) == Some(true) {
        claim.insert("auto-ip".to_owned(), serde_json::json!(true));
    }
    let readback = caduceus_actuate_json(
        &mutation_authority(&state.attendance_cache),
        &headers,
        direct_path,
        serde_json::Value::Object(claim),
    ).await;
    if readback.ok {
        crate::bands::crown_law::invalidate_stats_identity_roster_cache();
        return (StatusCode::OK, Json(device_identity_payload(readback.body))).into_response();
    }
    (mutation_response_status(&readback), Json(readback.body)).into_response()
}
