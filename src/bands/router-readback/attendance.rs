use axum::Json;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use crate::bands::{indicators, pulse};
use crate::bands::crown_law::render_plan_tabbar;
use crate::bands::iris::Session;
use crate::bands::shell::render_admin_document_patch;

pub(crate) async fn session_from_headers(headers: &axum::http::HeaderMap) -> Session {
    let (Some(document), Some(attendance)) = (crate::bands::caduceus_access::document_incarnation_from_headers(headers), crate::bands::caduceus_access::attendance_from_headers(headers)) else { return Session::Guest; };
    let call = crate::bands::caduceus_access::CaduceusAccessClient::default().attendance_validate(&attendance, &document).await;
    if !call.receipt.ok { crate::bands::caduceus_access::bust_attendance_projection(&attendance, &document, "validation-refused"); }
    call.receipt.ok.then_some(Session::Admin).unwrap_or(Session::Guest)
}

pub(crate) async fn session_projection_from_headers(headers: &axum::http::HeaderMap) -> Session {
    let (Some(document), Some(attendance)) = (crate::bands::caduceus_access::document_incarnation_from_headers(headers), crate::bands::caduceus_access::attendance_from_headers(headers)) else { return Session::Guest; };
    crate::bands::caduceus_access::attendance_projection_call(attendance, document).await.receipt.ok.then_some(Session::Admin).unwrap_or(Session::Guest)
}

pub(super) const CADUCEUS_SESSION_BODY_MAX: usize = 4 * 1024;

fn session_projection(call: crate::bands::caduceus_access::AttendanceCall) -> serde_json::Value {
    serde_json::json!({"schema":"coronatio.caduceus.attendance.projection.v1","ok":call.receipt.ok,"admin":call.receipt.ok,"attendance":call.proof.map(|proof| proof.0),"firstMissingSignal":call.receipt.code})
}

fn guest_session_projection(signal: &str) -> serde_json::Value {
    serde_json::json!({"schema":"coronatio.caduceus.attendance.projection.v1","ok":false,"admin":false,"firstMissingSignal":crate::bands::caduceus_access::safe_access_code(signal)})
}

async fn document_admission_projection(call: crate::bands::caduceus_access::AttendanceCall) -> serde_json::Value {
    let mut projection = session_projection(call);
    if projection.get("ok").and_then(serde_json::Value::as_bool) == Some(true) {
        let object = projection.as_object_mut().expect("attendance projection object");
        object.insert("adminPatch".to_string(), serde_json::Value::String(render_admin_document_patch().await));
        object.insert("adminTabs".to_string(), serde_json::Value::String(render_plan_tabbar(Session::Admin).await));
    }
    projection
}

pub(super) fn json_content_type(headers: &axum::http::HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .map(str::trim)
        .is_some_and(|value| value.eq_ignore_ascii_case("application/json") || value.to_ascii_lowercase().ends_with("+json"))
}

pub(super) fn attendance_failure_status(call: &crate::bands::caduceus_access::AttendanceCall) -> StatusCode {
    if call.receipt.ok {
        return StatusCode::OK;
    }
    match call.receipt.code.as_str() {
        "caduceus-attendance-wrong-document"
        | "caduceus-attendance-document-wrong"
        | "caduceus-attendance-document-mismatch"
        | "caduceus-attendance-document-incarnation-mismatch" => StatusCode::BAD_REQUEST,
        "caduceus-access-refused"
        | "caduceus-attendance-refused"
        | "caduceus-attendance-pin-refused"
        | "caduceus-attendance-not-current"
        | "caduceus-attendance-invalid"
        | "caduceus-attendance-required"
        | "caduceus-stale-incarnation"
        | "caduceus-attendance-stale-incarnation"
        | "caduceus-attendance-pin-wrong"
        | "exousia-pin-required"
        | "exousia-pin-wrong"
        | "caduceus-attendance-stale-document"
        | "caduceus-attendance-incarnation-stale" => StatusCode::UNAUTHORIZED,
        "caduceus-attendance-unbound"
        | "caduceus-attendance-verifier-unbound"
        | "caduceus-signer-stale-derived"
        | "caduceus-signer-current-bind-unavailable"
        | "caduceus-signer-verification-unavailable" => StatusCode::SERVICE_UNAVAILABLE,
        _ => StatusCode::SERVICE_UNAVAILABLE,
    }
}

fn attendance_projection_response(
    headers: &axum::http::HeaderMap,
    route: &str,
    status: StatusCode,
    projection: serde_json::Value,
    document: Option<&str>,
) -> Response {
    let code = projection.get("firstMissingSignal").and_then(serde_json::Value::as_str).unwrap_or("none");
    let origin = headers.get(header::ORIGIN).and_then(|value| value.to_str().ok());
    eprintln!("{}", serde_json::json!({
        "event": "coronatio.attendance.projection",
        "route": route,
        "upstreamOutcomeCode": code,
        "mappedHttpStatus": status.as_u16(),
        "origin": origin,
        "documentId": document,
    }));
    (status, Json(projection)).into_response()
}

pub(crate) async fn caduceus_attendance_open_route(headers: axum::http::HeaderMap, body: axum::body::Bytes) -> Response {
    const ROUTE: &str = "/api/v1/attendance/open";
    if !json_content_type(&headers) || body.len() > CADUCEUS_SESSION_BODY_MAX {
        return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-access-request-invalid"), None);
    }
    let Ok(body) = serde_json::from_slice::<serde_json::Value>(&body) else {
        return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-access-request-invalid"), None);
    };
    let Some(pin) = body.get("pin").and_then(serde_json::Value::as_str).filter(|pin| !pin.is_empty() && pin.len() <= 256) else {
        return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("exousia-pin-required"), None);
    };
    let Some(document) = crate::bands::caduceus_access::document_incarnation_from_headers(&headers) else { return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-attendance-document-required"), None); };
    let call = crate::bands::caduceus_access::CaduceusAccessClient::default().attendance_open_async(pin.to_string(), document.clone()).await;
    let status = attendance_failure_status(&call);
    attendance_projection_response(&headers, ROUTE, status, document_admission_projection(call).await, Some(&document))
}

pub(crate) async fn caduceus_attendance_validate_route(headers: axum::http::HeaderMap) -> Response {
    const ROUTE: &str = "/api/v1/attendance/validate";
    let Some(document) = crate::bands::caduceus_access::document_incarnation_from_headers(&headers) else { return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-attendance-document-required"), None); };
    let Some(attendance) = crate::bands::caduceus_access::attendance_from_headers(&headers) else { return attendance_projection_response(&headers, ROUTE, StatusCode::UNAUTHORIZED, guest_session_projection("caduceus-attendance-required"), Some(&document)); };
    let call = crate::bands::caduceus_access::attendance_projection_call(attendance, document.clone()).await;
    let status = attendance_failure_status(&call);
    attendance_projection_response(&headers, ROUTE, status, session_projection(call), Some(&document))
}

pub(crate) async fn caduceus_attendance_touch_route(headers: axum::http::HeaderMap) -> Response {
    const ROUTE: &str = "/api/v1/attendance/touch";
    let Some(document) = crate::bands::caduceus_access::document_incarnation_from_headers(&headers) else { return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-attendance-document-required"), None); };
    let Some(attendance) = crate::bands::caduceus_access::attendance_from_headers(&headers) else { return attendance_projection_response(&headers, ROUTE, StatusCode::UNAUTHORIZED, guest_session_projection("caduceus-attendance-required"), Some(&document)); };
    let call = crate::bands::caduceus_access::CaduceusAccessClient::default().attendance_touch_and_bust_async(attendance, document.clone()).await;
    let status = attendance_failure_status(&call);
    attendance_projection_response(&headers, ROUTE, status, session_projection(call), Some(&document))
}

pub(crate) async fn caduceus_attendance_change_pin_route(headers: axum::http::HeaderMap, body: axum::body::Bytes) -> Response {
    const ROUTE: &str = "/api/v1/attendance/change-pin";
    let Some(document) = crate::bands::caduceus_access::document_incarnation_from_headers(&headers) else { return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-attendance-document-required"), None); };
    let Some(attendance) = crate::bands::caduceus_access::attendance_from_headers(&headers) else { return attendance_projection_response(&headers, ROUTE, StatusCode::UNAUTHORIZED, guest_session_projection("caduceus-attendance-required"), Some(&document)); };
    if !json_content_type(&headers) || body.len() > CADUCEUS_SESSION_BODY_MAX {
        return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-attendance-request-invalid"), Some(&document));
    }
    let Ok(body) = serde_json::from_slice::<serde_json::Value>(&body) else {
        return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-attendance-request-invalid"), Some(&document));
    };
    let Some(current_pin) = body.get("currentPin").and_then(serde_json::Value::as_str).filter(|pin| !pin.is_empty() && pin.len() <= 512) else {
        return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-attendance-currentPin-missing"), Some(&document));
    };
    let Some(new_pin) = body.get("newPin").and_then(serde_json::Value::as_str).filter(|pin| !pin.is_empty() && pin.len() <= 512) else {
        return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-attendance-newPin-missing"), Some(&document));
    };
    let call = crate::bands::caduceus_access::CaduceusAccessClient::default().attendance_change_pin_and_bust_async(attendance, document.clone(), current_pin.to_string(), new_pin.to_string()).await;
    let status = attendance_failure_status(&call);
    attendance_projection_response(&headers, ROUTE, status, session_projection(call), Some(&document))
}

pub(crate) async fn caduceus_attendance_invalidate_route(headers: axum::http::HeaderMap) -> Response {
    const ROUTE: &str = "/api/v1/attendance/invalidate";
    let Some(document) = crate::bands::caduceus_access::document_incarnation_from_headers(&headers) else { return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-attendance-document-required"), None); };
    let Some(attendance) = crate::bands::caduceus_access::attendance_from_headers(&headers) else { return attendance_projection_response(&headers, ROUTE, StatusCode::UNAUTHORIZED, guest_session_projection("caduceus-attendance-required"), Some(&document)); };
    crate::bands::caduceus_access::fence_attendance_projection(&attendance, &document);
    let call = crate::bands::caduceus_access::CaduceusAccessClient::default().attendance_invalidate_and_bust_async(attendance, document.clone()).await;
    let invalidated = call.receipt.ok;
    pulse::downgrade_document(&document);
    indicators::downgrade_core_document(&document);
    let status = attendance_failure_status(&call);
    let projection = if invalidated { guest_session_projection("none") } else { session_projection(call) };
    attendance_projection_response(&headers, ROUTE, status, projection, Some(&document))
}
