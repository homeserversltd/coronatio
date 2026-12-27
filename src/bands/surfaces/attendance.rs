use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use crate::bands::caduceus::caduceus_http_json;
use std::time::{Duration, Instant};

const LIMIT_TTL: Duration = Duration::from_secs(60);
struct LimitReadback {
    at: Instant,
    seconds: u64,
    body: serde_json::Value,
}
static LIMIT: tokio::sync::Mutex<Option<LimitReadback>> = tokio::sync::Mutex::const_new(None);

fn fresh_limit(observed: Option<&LimitReadback>) -> Option<&LimitReadback> {
    observed.filter(|limit| limit.at.elapsed() < LIMIT_TTL)
}

pub(crate) fn cached_attendance_limit_seconds() -> Option<u64> {
    // SSR never waits behind an upstream read, even on expiry.
    fresh_limit(LIMIT.try_lock().ok()?.as_ref()).map(|limit| limit.seconds)
}

pub(super) async fn attendance_limit_get_route() -> Response {
    let mut cached = LIMIT.lock().await;
    if let Some(limit) = fresh_limit(cached.as_ref()) {
        return Json(limit.body.clone()).into_response();
    }
    let readback = caduceus_http_json(
        "POST",
        "/api/v1/appliance/exousia-attendance/read-the-attendance-inactivity-limit-in-seconds",
        serde_json::json!({}),
        None,
    ).await;
    let body = match readback {
        readback if (200..300).contains(&readback.status) => serde_json::json!({
            "schema":"coronatio.attendance.limit.v1",
            "ok":readback.body.get("ok"),
            "seconds":readback.body.get("seconds"),
            "firstMissingSignal":readback.body.get("firstMissingSignal")
        }),
        _ => serde_json::json!({
            "schema":"coronatio.attendance.limit.v1","ok":false,"seconds":null,
            "firstMissingSignal":"attendance-limit-unavailable"
        }),
    };
    let positive_limit = body.get("seconds").and_then(serde_json::Value::as_u64)
        .filter(|&seconds| seconds > 0 && body["ok"].as_bool() == Some(true));
    if let Some(seconds) = positive_limit {
        *cached = Some(LimitReadback { at: Instant::now(), seconds, body: body.clone() });
    }
    (StatusCode::OK, Json(body)).into_response()
}
