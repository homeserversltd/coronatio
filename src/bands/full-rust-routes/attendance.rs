use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use crate::bands::caduceus::caduceus_http_json;

pub(super) async fn attendance_limit_get_route() -> Response {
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
    (StatusCode::OK, Json(body)).into_response()
}
