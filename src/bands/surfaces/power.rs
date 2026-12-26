use std::sync::Arc;
use crate::bands::caduceus_access::AttendanceCacheService;
use axum::extract::State;
use crate::bands::contracts::AppState;
use axum::Json;
use axum::body::Bytes;
use axum::http::{Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use crate::bands::indicators;
use crate::bands::caduceus::{caduceus_http_json, CaduceusHttpReadback};
use crate::bands::iris::Session;
use crate::bands::mutation_authority::{caduceus_actuate_json_with_timeout, mutation_authority};
use crate::bands::router_readback::session_projection_from_headers;
use super::read::caduceus_source_status;

pub(super) async fn power_usage_route(State(state): State<AppState>, headers: axum::http::HeaderMap, method: Method, uri: Uri) -> Response {
    let method = method.to_string();
    power_usage_response(&state.attendance_cache, &headers, &method, uri.path()).await
}

async fn power_usage_response(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap, method: &str, path: &str) -> Response {
    let (_, sample) = indicators::collect_indicator_topic_for_request(attendance_cache, "power.status", headers).await;
    let unavailable = sample.unavailable_signal;
    let mut body = sample.snapshot;
    if let Some(object) = body.as_object_mut() {
        object.insert("schema".to_owned(), serde_json::Value::String("coronatio.power.usage.v1".to_owned()));
        object.insert("ok".to_owned(), serde_json::Value::Bool(unavailable.is_none()));
        object.insert("success".to_owned(), serde_json::Value::Bool(unavailable.is_none()));
        object.insert("method".to_owned(), serde_json::Value::String(method.to_owned()));
        object.insert("path".to_owned(), serde_json::Value::String(path.to_owned()));
        object.insert("family".to_owned(), serde_json::Value::String("power-monitor".to_owned()));
        object.insert("authority".to_owned(), serde_json::Value::String("Caduceus appliance stats and raw stats history".to_owned()));
        let has_signal = object.get("firstMissingSignal")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|signal| !signal.is_empty() && signal != "none");
        if !has_signal {
            object.insert(
                "firstMissingSignal".to_owned(),
                serde_json::Value::String(unavailable.clone().unwrap_or_else(|| "none".to_owned())),
            );
        }
    } else {
        return power_usage_unavailable_response(method, path, "caduceus-stats-power-projection-invalid");
    }
    (
        if unavailable.is_some() { StatusCode::SERVICE_UNAVAILABLE } else { StatusCode::OK },
        Json(body),
    ).into_response()
}

fn power_usage_unavailable_response(method: &str, path: &str, signal: &str) -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(serde_json::json!({
            "schema":"coronatio.power.usage.v1","ok":false,"success":false,
            "method":method,"path":path,"family":"power-monitor",
            "authority":"Caduceus appliance stats and raw stats history",
            "current":null,"historical":[],"averages":{"5s":null,"30s":null,"60s":null},
            "calibration":1.0,"unit":"W","timestamp":null,"status":"unavailable",
            "firstMissingSignal":signal
        })),
    ).into_response()
}

pub(super) async fn power_calibration_get_route() -> Response {
    let readback = caduceus_http_json(
        "POST",
        "/api/v1/appliance/power-calibration/read-the-power-calibration-factor-and-its-allowed-range",
        serde_json::json!({}),
        None,
    ).await;
    let body = match readback {
        readback if (200..300).contains(&readback.status) => {
            let metadata = |key: &str, unavailable: serde_json::Value| {
                if readback.ok { readback.body[key].clone() } else { unavailable }
            };
            serde_json::json!({
                "schema":"coronatio.power.calibration.v1",
                "ok":readback.body.get("ok"),
                "factor":readback.body.get("factor"),
                "default":metadata("default", serde_json::Value::Null),
                "processor":metadata("processor", "".into()),
                "known":metadata("known", false.into()),
                "overridden":metadata("overridden", false.into()),
                "minimum":readback.body.get("minimum"),
                "maximum":readback.body.get("maximum"),
                "firstMissingSignal":readback.body.get("firstMissingSignal")
            })
        },
        _ => serde_json::json!({
            "schema":"coronatio.power.calibration.v1","ok":false,"factor":1.0,
            "default":null,"processor":"","known":false,"overridden":false,
            "minimum":null,"maximum":null,"firstMissingSignal":"power-calibration-config-unavailable"
        }),
    };
    (StatusCode::OK, Json(body)).into_response()
}

static POWER_CALIBRATION_WRITE_TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn actuate_power_calibration_write(
    attendance_cache: &Arc<AttendanceCacheService>,
    headers: axum::http::HeaderMap,
    path: &'static str,
    payload: serde_json::Value,
) -> Result<CaduceusHttpReadback, tokio::task::JoinError> {
    let turn = POWER_CALIBRATION_WRITE_TURN.lock().await;
    let authority = mutation_authority(attendance_cache);
    tokio::spawn(async move {
        // Keep the turn through staff readback even if the browser drops its request.
        let _turn = turn;
        caduceus_actuate_json_with_timeout(
            &authority, &headers, path, payload, std::time::Duration::from_secs(30),
        ).await
    }).await
}

pub(super) async fn power_calibration_post_route(State(state): State<AppState>, headers: axum::http::HeaderMap, body: Bytes) -> Response {
    if session_projection_from_headers(&state.attendance_cache, &headers).await != Session::Admin {
        return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({
            "schema":"coronatio.power.calibration.v1","ok":false,"accepted":false,
            "firstMissingSignal":"admin-session-required"
        }))).into_response();
    }
    let payload = match serde_json::from_slice::<serde_json::Value>(&body) {
        Ok(value) => value,
        Err(_) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({
            "schema":"coronatio.power.calibration.v1","ok":false,"accepted":false,
            "firstMissingSignal":"power-calibration-payload-invalid"
        }))).into_response(),
    };
    let door_payload = match payload.get("factor") {
        Some(factor) => serde_json::json!({"factor": factor}),
        None => payload,
    };
    let readback = actuate_power_calibration_write(
        &state.attendance_cache,
        headers,
        "/api/v1/appliance/power-calibration/set-the-power-calibration-factor-by-its-value",
        door_payload,
    ).await;
    let readback = match readback {
        Ok(readback) => readback,
        Err(_) => return (StatusCode::SERVICE_UNAVAILABLE, Json(serde_json::json!({
            "schema":"coronatio.power.calibration.v1","ok":false,"accepted":false,
            "firstMissingSignal":"caduceus-config-set-task-failed"
        }))).into_response(),
    };
    if readback.ok { indicators::invalidate_indicator_household_config(); }
    let status = caduceus_source_status(&readback);
    (status, Json(readback.body)).into_response()
}

pub(super) async fn power_calibration_reset_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    if session_projection_from_headers(&state.attendance_cache, &headers).await != Session::Admin {
        return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({
            "schema":"coronatio.power.calibration.v1","ok":false,"accepted":false,
            "firstMissingSignal":"admin-session-required"
        }))).into_response();
    }
    let readback = actuate_power_calibration_write(
        &state.attendance_cache,
        headers,
        "/api/v1/appliance/power-calibration/reset-the-power-calibration-factor-to-the-processor-default",
        serde_json::json!({}),
    ).await;
    let readback = match readback {
        Ok(readback) => readback,
        Err(_) => return (StatusCode::SERVICE_UNAVAILABLE, Json(serde_json::json!({
            "schema":"coronatio.power.calibration.v1","ok":false,"accepted":false,
            "firstMissingSignal":"power-calibration-reset-task-failed"
        }))).into_response(),
    };
    if readback.ok { indicators::invalidate_indicator_household_config(); }
    (caduceus_source_status(&readback), Json(readback.body)).into_response()
}
