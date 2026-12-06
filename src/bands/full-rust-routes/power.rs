async fn power_usage_route(headers: axum::http::HeaderMap, method: Method, uri: Uri) -> Response {
    let method = method.to_string();
    power_usage_response(&headers, &method, uri.path()).await
}

async fn power_usage_response(headers: &axum::http::HeaderMap, method: &str, path: &str) -> Response {
    let (_, sample) = indicators::collect_indicator_topic_for_request("power.status", headers).await;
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

async fn power_calibration_get_route() -> Response {
    let result = tokio::task::spawn_blocking(|| caduceus_http_json(
        "POST",
        "/api/v1/appliance/power-calibration/read-the-power-calibration-factor-and-its-allowed-range",
        serde_json::json!({}),
        None,
    )).await;
    let body = match result {
        Ok(readback) if (200..300).contains(&readback.status) => {
            let metadata = readback.ok.then_some(&readback.body);
            serde_json::json!({
                "schema":"coronatio.power.calibration.v1",
                "ok":readback.body.get("ok"),
                "factor":readback.body.get("factor"),
                "default":metadata.and_then(|body| body.get("default")),
                "processor":metadata.and_then(|body| body["processor"].as_str()).unwrap_or_default(),
                "known":metadata.and_then(|body| body["known"].as_bool()).unwrap_or(false),
                "overridden":metadata.and_then(|body| body["overridden"].as_bool()).unwrap_or(false),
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

async fn power_calibration_post_route(headers: axum::http::HeaderMap, body: Bytes) -> Response {
    if session_projection_from_headers(&headers).await != Session::Admin {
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
    let request_headers = headers.clone();
    // The set door receives the viewer's validated document attendance unchanged.
    let readback = tokio::task::spawn_blocking(move || caduceus_actuate_json_with_timeout(
        &mutation_authority(), &request_headers,
        "/api/v1/appliance/power-calibration/set-the-power-calibration-factor-by-its-value",
        door_payload,
        std::time::Duration::from_secs(30),
    )).await;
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

async fn power_calibration_reset_route(headers: axum::http::HeaderMap) -> Response {
    if session_projection_from_headers(&headers).await != Session::Admin {
        return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({
            "schema":"coronatio.power.calibration.v1","ok":false,"accepted":false,
            "firstMissingSignal":"admin-session-required"
        }))).into_response();
    }
    let readback = tokio::task::spawn_blocking(move || caduceus_actuate_json_with_timeout(
        &mutation_authority(), &headers,
        "/api/v1/appliance/power-calibration/reset-the-power-calibration-factor-to-the-processor-default",
        serde_json::json!({}),
        std::time::Duration::from_secs(30),
    )).await;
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
