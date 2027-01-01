use axum::extract::State;
use crate::bands::contracts::AppState;
use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use crate::bands::caduceus::{
    caduceus_http_json_with_attendance_and_document_timeout, caduceus_http_timeout,
};
use crate::bands::mutation_authority::{
    mutation_authority, mutation_refusal_readback, mutation_response_status, MutationRequestContext,
};
use super::device_identity::device_identity_admin;
use super::firewall::firewall_admin;

fn network_health_reading(sample: &serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    if !sample.is_object()
        || sample.get("ok").and_then(Value::as_bool) == Some(false)
        || ["/load/one", "/memory/usedBytes", "/memory/MemTotal"]
            .iter().any(|path| !sample.pointer(path).is_some_and(Value::is_number))
    {
        return Value::Null;
    }
    let root = sample.pointer("/disk/usage").and_then(Value::as_array)
        .and_then(|entries| entries.iter().find(|entry| entry.get("path").and_then(Value::as_str) == Some("/")));
    let cpu_celsius = sample.pointer("/temperature/bySource").and_then(Value::as_array)
        .into_iter().flatten()
        .filter(|entry| entry.get("label").and_then(Value::as_str) == Some("cpu"))
        .filter(|entry| matches!(entry.get("status"), None | Some(Value::Null)) || entry.get("status").and_then(Value::as_str) == Some("valid"))
        .filter_map(|entry| entry.get("celsius").and_then(Value::as_f64))
        .reduce(f64::max);
    let value = |path: &str| sample.pointer(path).cloned().unwrap_or(Value::Null);
    serde_json::json!({
        "loadOne": value("/load/one"),
        "cpuPercent": value("/cpu/usagePercent"),
        "memoryUsedBytes": value("/memory/usedBytes"),
        "memoryTotalBytes": value("/memory/MemTotal"),
        "rootUsedBytes": root.and_then(|r| r.get("usedBytes")).cloned(),
        "rootTotalBytes": root.and_then(|r| r.get("totalBytes")).cloned(),
        "rxBytesPerSecond": value("/network/throughput/rxBytesPerSecond"),
        "txBytesPerSecond": value("/network/throughput/txBytesPerSecond"),
        "cpuCelsius": cpu_celsius,
        "ts": value("/ts"),
        "uptimeSeconds": value("/uptime/seconds"),
        "update": {
            "checkedAt": value("/update/checked_at"),
            "pending": value("/update/answer/pending"),
            "modulesPending": value("/update/answer/modules/pending"),
            "proposals": value("/update/answer/config/proposals"),
            "unobserved": value("/update/answer/modules/unobserved"),
            "converged": value("/update/answer/last_run/converged")
        }
    })
}

fn network_health_body(body: &serde_json::Value, seat: bool) -> serde_json::Value {
    let field = |name: &str| body.get(name).cloned().unwrap_or(serde_json::Value::Null);
    serde_json::json!({
        "hostname": field("hostname"),
        "profile": if seat { serde_json::Value::Null } else { field("profile") },
        "face": if seat { serde_json::Value::Null } else { field("gui_face") },
        "seat": seat,
        "signal": field("stats_signal"),
        "reading": network_health_reading(&field("stats"))
    })
}

pub(super) async fn network_health_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    if let Some(refusal) = firewall_admin(&state.attendance_cache, &headers, "/api/network/health").await {
        return refusal;
    }
    let asked_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default().as_secs();
    let readback = caduceus_http_timeout("GET", "/api/v1/ruyi?stats=1", std::time::Duration::from_secs(25)).await;
    if readback.status == 0 {
        return network_health_failure(asked_at, &readback.first_missing_signal);
    }
    let roll = &readback.body;
    let seat = roll.get("seat").filter(|v| v.is_object());
    let seat_mac = seat.and_then(|v| v.get("mac")).and_then(serde_json::Value::as_str).filter(|v| !v.is_empty());
    let staves = roll.get("staves").and_then(serde_json::Value::as_array);
    if !readback.ok
        || !matches!(
            roll.get("schema").and_then(serde_json::Value::as_str),
            Some("caduceus.ruyi.v1" | "caduceus.staff.receipt.v1")
        )
        || roll.get("ok").and_then(serde_json::Value::as_bool) != Some(true)
    {
        return network_health_failure(asked_at, "roll-call-unreadable");
    }
    let (Some(seat_mac), Some(seat), Some(staves)) = (seat_mac, seat, staves) else {
        return network_health_failure(asked_at, "roll-call-unreadable");
    };
    let mut bodies = serde_json::Map::new();
    bodies.insert(seat_mac.to_string(), network_health_body(seat, true));
    for stave in staves {
        let Some(mac) = stave.get("mac").and_then(serde_json::Value::as_str).filter(|v| !v.is_empty()) else { continue };
        let entry = network_health_body(stave, false);
        if let Some(existing) = bodies.get_mut(mac) {
            if let (Some(existing), Some(incoming)) = (existing.as_object_mut(), entry.as_object()) {
                for field in ["hostname", "profile", "face", "signal", "reading"] {
                    if existing.get(field).is_none_or(serde_json::Value::is_null) {
                        if let Some(value) = incoming.get(field) { existing.insert(field.to_string(), value.clone()); }
                    }
                }
            }
        } else {
            bodies.insert(mac.to_string(), entry);
        }
    }
    for body in bodies.values_mut() {
        if let Some(fields) = body.as_object_mut() {
            let seat = fields.get("seat").and_then(serde_json::Value::as_bool) == Some(true);
            if fields.get("hostname").and_then(serde_json::Value::as_str).is_none_or(str::is_empty) {
                fields.insert("hostname".into(), serde_json::json!(if seat { "homeserver" } else { "unknown device" }));
            }
            if seat && fields.get("profile").and_then(serde_json::Value::as_str).is_none_or(str::is_empty) {
                fields.insert("profile".into(), serde_json::json!("homeserver"));
            }
        }
    }
    (StatusCode::OK, Json(serde_json::json!({
        "ok": true,
        "askedAt": asked_at, "bodies": bodies, "first_missing_signal": null
    }))).into_response()
}

fn network_health_failure(asked_at: u64, signal: &str) -> Response {
    (StatusCode::SERVICE_UNAVAILABLE, Json(serde_json::json!({
        "ok": false,
        "askedAt": asked_at, "bodies": {}, "first_missing_signal": signal
    }))).into_response()
}

pub(super) async fn internet_speedtest_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    let path = "/api/status/internet/speedtest";
    if let Some(refusal) = device_identity_admin(&state.attendance_cache, &headers, path).await {
        return refusal;
    }
    // Caduceus answers the named POST speedtest door with caduceus.network.speedtest.v1:
    // ok, download and upload in Mbps, latency in ms, mutationPerformed false,
    // firstMissingSignal. The face reads exactly download, upload, latency and
    // firstMissingSignal, so the receipt passes through unchanged. Coronatio's
    // own door stays POST behind the admin session; the downstream verb is
    // the actuator's, not a reason to relax the caller's gate.
    let readback = async {
        let target = "/api/v1/network/seat-bandwidth/capture-a-speedtest-of-download-upload-and-latency-from-this-seat";
        let context = MutationRequestContext::from_headers(&headers);
        match mutation_authority(&state.attendance_cache).authorize(&context).await {
            Ok(attendance) => caduceus_http_json_with_attendance_and_document_timeout(
                "POST", target, serde_json::json!({}),
                Some(&attendance.proof), Some(&attendance.document),
                std::time::Duration::from_secs(120),
            ).await,
            Err(refusal) => mutation_refusal_readback(target, refusal),
        }
    }.await;
    if readback.ok {
        return (StatusCode::OK, Json(readback.body)).into_response();
    }
    (mutation_response_status(&readback), Json(readback.body)).into_response()
}
