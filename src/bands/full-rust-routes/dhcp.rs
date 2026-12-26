use axum::Json;
use axum::extract::Path;
use axum::http::{StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use crate::bands::caduceus::{
    caduceus_http_json, caduceus_receipt_matches_path, CADUCEUS_STAFF_RECEIPT_SCHEMA,
    CaduceusHttpReadback,
};
use crate::bands::iris::Session;
use crate::bands::mutation_authority::{
    admin_fragment_caduceus_json_request, mutation_response_status, translation_debt_readback,
};
use crate::bands::router_readback::{session_from_headers, session_projection_from_headers};
use super::OptionalJson;
use super::device_identity::device_identity_payload;

fn dhcp_guest_refusal(path: &str) -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(serde_json::json!({
            "schema": "coronatio.dhcp.read.refusal.v1",
            "ok": false,
            "success": false,
            "path": path,
            "error": "admin-session-required",
            "firstMissingSignal": "admin-session-required"
        })),
    )
        .into_response()
}

async fn dhcp_readback(_headers: &axum::http::HeaderMap, path: &str) -> CaduceusHttpReadback {
    let Some(target) = (match path {
        "/api/dhcp/status" => Some("/api/v1/network/kea-dhcp/status-the-kea-dhcp4-server-unit-and-its-configuration-validity"),
        "/api/dhcp/leases" => Some("/api/v1/network/kea-dhcp/list-the-dhcp-leases-from-the-kea-lease-file"),
        "/api/dhcp/health" => Some("/api/v1/network/kea-dhcp/verify-the-health-of-the-kea-dhcp4-service-and-its-configuration"),
        "/api/dhcp/statistics" => Some("/api/v1/network/kea-dhcp/read-the-pool-usage-statistics-of-kea-dhcp4"),
        "/api/dhcp/pool-boundary" => Some("/api/v1/network/kea-dhcp/read-the-pool-boundary-of-the-kea-dhcp4-subnet"),
        _ => None,
    }) else {
        let historical_target = match path {
            "/api/dhcp/reservations" => Some("/api/v1/network/dhcp/reservations"),
            "/api/dhcp/config" => Some("/api/v1/network/dhcp"),
            _ => None,
        };
        return translation_debt_readback("GET", path, historical_target, None);
    };
    caduceus_http_json("POST", target, serde_json::json!({}), None).await
}

fn strip_dhcp_identity(value: &serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(fields) => serde_json::Value::Object(
            fields
                .iter()
                .filter(|(key, _)| {
                    !matches!(
                        key.as_str(),
                        "hostname"
                            | "hostName"
                            | "mac"
                            | "macAddress"
                            | "hw-address"
                            | "hwAddress"
                            | "ip"
                            | "ipAddress"
                            | "clientId"
                            | "reservationId"
                            | "leases"
                            | "reservations"
                    )
                })
                .map(|(key, value)| (key.clone(), strip_dhcp_identity(value)))
                .collect(),
        ),
        serde_json::Value::Array(values) => {
            serde_json::Value::Array(values.iter().map(strip_dhcp_identity).collect())
        }
        other => other.clone(),
    }
}

fn dhcp_read_payload(path: &str, readback: CaduceusHttpReadback) -> serde_json::Value {
    // Keep a foreign-stop receipt intact so the pool reader can reject it;
    // unwrapping its legacy payload here would hide the stop before that check.
    if path == "/api/dhcp/pool-boundary"
        && readback.body.get("schema").and_then(serde_json::Value::as_str) == Some(CADUCEUS_STAFF_RECEIPT_SCHEMA)
        && !caduceus_receipt_matches_path(&readback.body, &readback.path)
    {
        return readback.body;
    }
    if path == "/api/dhcp/leases" {
        device_identity_payload(readback.body)
    } else {
        readback.body.get("result").cloned().unwrap_or(readback.body)
    }
}

pub(super) async fn dhcp_read_route(headers: axum::http::HeaderMap, uri: Uri) -> Response {
    let path = uri.path();
    let session = session_projection_from_headers(&headers).await;
    if session == Session::Guest
        && matches!(
            path,
            "/api/dhcp/leases"
                | "/api/dhcp/reservations"
                | "/api/dhcp/config"
                | "/api/dhcp/pool-boundary"
        )
    {
        return dhcp_guest_refusal(path);
    }

    let readback = dhcp_readback(&headers, path).await;
    if !readback.ok {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({
                "schema": "coronatio.dhcp.read.error.v1",
                "ok": false,
                "success": false,
                "path": path,
                "authority": "Caduceus network dhcp",
                "caduceusStatus": readback.status,
                "firstMissingSignal": readback.first_missing_signal
            })),
        )
            .into_response();
    }

    let body = dhcp_read_payload(path, readback);
    let body = match session {
        Session::Admin => body,
        Session::Guest => strip_dhcp_identity(&body),
    };
    (StatusCode::OK, Json(body)).into_response()
}

async fn dhcp_mutation_response(
    headers: &axum::http::HeaderMap,
    method: &str,
    path: &str,
    target: &str,
    metadata: serde_json::Value,
) -> Response {
    if session_from_headers(headers).await != Session::Admin {
        return dhcp_guest_refusal(path);
    }
    let readback = admin_fragment_caduceus_json_request(headers, "POST", target, metadata).await;
    dhcp_mutation_result_response(method, path, readback)
}

fn dhcp_mutation_result_response(
    method: &str,
    path: &str,
    readback: CaduceusHttpReadback,
) -> Response {
    if readback.ok {
        return (StatusCode::OK, Json(device_identity_payload(readback.body))).into_response();
    }
    if readback.status > 0 && readback.body != serde_json::json!({"error": "caduceus-mutation-refused"}) {
        let status = StatusCode::from_u16(readback.status)
            .ok()
            .filter(|status| status.is_client_error() || status.is_server_error())
            .unwrap_or(StatusCode::BAD_GATEWAY);
        return (status, Json(readback.body)).into_response();
    }
    (
        mutation_response_status(&readback),
        Json(serde_json::json!({
            "schema": "coronatio.dhcp.mutation.error.v1",
            "ok": false,
            "success": false,
            "accepted": false,
            "method": method,
            "path": path,
            "authority": "Caduceus DHCP staff execution",
            "caduceusStatus": readback.status,
            "firstMissingSignal": readback.first_missing_signal
        })),
    )
        .into_response()
}

pub(super) async fn dhcp_reservation_create_route(
    headers: axum::http::HeaderMap,
    OptionalJson(payload): OptionalJson<serde_json::Value>,
) -> Response {
    let input = payload.map(|Json(value)| value).unwrap_or_else(|| serde_json::json!({}));
    let mut body = serde_json::json!({});
    for (source, target) in [("mac", "hw_address"), ("ip", "ip_address"), ("hostname", "hostname")] {
        if let Some(value) = input.get(source) {
            body[target] = value.clone();
        }
    }
    dhcp_mutation_response(
        &headers,
        "POST",
        "/api/dhcp/reservations",
        "/api/v1/network/kea-dhcp/add-one-reservation-by-its-mac-with-its-ip-and-hostname",
        body,
    ).await
}

pub(super) async fn dhcp_reservation_update_route(
    Path(reservation_id): Path<String>,
    headers: axum::http::HeaderMap,
    OptionalJson(payload): OptionalJson<serde_json::Value>,
) -> Response {
    let path = format!("/api/dhcp/reservations/{reservation_id}");
    let input = payload
        .map(|Json(value)| value)
        .unwrap_or_else(|| serde_json::json!({}));
    let mut body = serde_json::json!({"identifier": reservation_id});
    if let Some(ip) = input.get("ip") {
        body["new_ip"] = ip.clone();
    }
    dhcp_mutation_response(&headers, "PUT", &path, "/api/v1/network/kea-dhcp/set-the-ip-of-one-reservation-by-its-identifier", body).await
}

pub(super) async fn dhcp_reservation_delete_route(
    Path(reservation_id): Path<String>,
    headers: axum::http::HeaderMap,
) -> Response {
    let path = format!("/api/dhcp/reservations/{reservation_id}");
    dhcp_mutation_response(&headers, "DELETE", &path, "/api/v1/network/kea-dhcp/remove-one-reservation-by-its-identifier", serde_json::json!({"identifier": reservation_id})).await
}

pub(super) async fn dhcp_pool_boundary_route(
    headers: axum::http::HeaderMap,
    OptionalJson(payload): OptionalJson<serde_json::Value>,
) -> Response {
    let input = payload.map(|Json(value)| value).unwrap_or_else(|| serde_json::json!({}));
    let mut body = serde_json::json!({});
    if let Some(value) = input.get("max_reservations") {
        body["max_reservations"] = value.clone();
    }
    dhcp_mutation_response(
        &headers,
        "POST",
        "/api/dhcp/pool-boundary",
        "/api/v1/network/kea-dhcp/set-the-max-reservations-of-the-kea-dhcp4-pool-boundary",
        body,
    ).await
}
