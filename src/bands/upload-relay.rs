use axum::response::IntoResponse;
use crate::bands::caduceus_access::safe_access_code;

pub(crate) const UPLOAD_CHUNK_BODY_LIMIT: usize = 8_454_144;
const UPLOAD_RELAY_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(3);
const UPLOAD_RELAY_ANSWER_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(300);
const UPLOAD_START_BODY_LIMIT: usize = 2_097_152;
const UPLOAD_COMPLETION_BODY_CAPTURE_LIMIT: usize = 2 * 1024;
pub(crate) const UPLOAD_RESPONSE_BODY_CAPTURE_LIMIT: usize = 64 * 1024;

pub(crate) async fn capture_upload_body(
    body: axum::body::Body,
    limit: usize,
) -> (axum::body::Body, Option<axum::body::Bytes>) {
    use futures_util::StreamExt as _;
    let mut stream = body.into_data_stream();
    let mut buffered = Vec::new();
    let mut buffered_len = 0usize;
    while let Some(frame) = stream.next().await {
        match frame {
            Ok(bytes) if bytes.is_empty() => {}
            Ok(bytes) if bytes.len() <= limit.saturating_sub(buffered_len) => {
                buffered_len += bytes.len();
                buffered.push(bytes);
            }
            Ok(bytes) => {
                let replay = futures_util::stream::iter(
                    buffered
                        .into_iter()
                        .map(Ok::<axum::body::Bytes, axum::Error>),
                )
                .chain(futures_util::stream::once(async move {
                    Ok::<axum::body::Bytes, axum::Error>(bytes)
                }))
                .chain(stream);
                return (axum::body::Body::from_stream(replay), None);
            }
            Err(error) => {
                let replay = futures_util::stream::iter(
                    buffered
                        .into_iter()
                        .map(Ok::<axum::body::Bytes, axum::Error>),
                )
                .chain(futures_util::stream::once(async move {
                    Err::<axum::body::Bytes, axum::Error>(error)
                }))
                .chain(stream);
                return (axum::body::Body::from_stream(replay), None);
            }
        }
    }
    let mut combined = Vec::with_capacity(buffered_len);
    for frame in buffered {
        combined.extend_from_slice(&frame);
    }
    let bytes = axum::body::Bytes::from(combined);
    (axum::body::Body::from(bytes.clone()), Some(bytes))
}

async fn upload_session_completion_body(
    body: axum::body::Body,
    headers: &mut axum::http::HeaderMap,
    upload_id: &str,
) -> axum::body::Body {
    let (body, bytes) = capture_upload_body(body, UPLOAD_COMPLETION_BODY_CAPTURE_LIMIT).await;
    let Some(bytes) = bytes else {
        return body;
    };
    let mut object = if bytes.is_empty() {
        serde_json::Map::new()
    } else {
        match serde_json::from_slice::<serde_json::Value>(&bytes) {
            Ok(serde_json::Value::Object(object)) => object,
            _ => return body,
        }
    };
    object.insert("upload_id".to_string(), serde_json::Value::String(upload_id.to_string()));
    headers.remove(axum::http::header::CONTENT_LENGTH);
    headers.insert(axum::http::header::CONTENT_TYPE, axum::http::HeaderValue::from_static("application/json"));
    axum::body::Body::from(serde_json::Value::Object(object).to_string())
}

fn upload_session_chunk_path(upload_id: &str, index: &str) -> String {
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("upload_id", upload_id)
        .append_pair("index", index)
        .finish();
    format!("/api/v1/storage/nas-ingress-upload-session/send-one-indexed-chunk-into-an-upload-session-by-its-upload-id-and-by-its-index?{query}")
}

pub(crate) async fn capture_upload_response(
    response: axum::response::Response,
) -> (axum::response::Response, Option<serde_json::Value>) {
    let (parts, body) = response.into_parts();
    let (body, bytes) = capture_upload_body(body, UPLOAD_RESPONSE_BODY_CAPTURE_LIMIT).await;
    let value = bytes
        .as_ref()
        .and_then(|bytes| serde_json::from_slice(bytes).ok());
    (axum::http::Response::from_parts(parts, body), value)
}

pub(crate) fn upload_response_ok(status: axum::http::StatusCode, value: Option<&serde_json::Value>) -> bool {
    status.is_success()
        && value
            .and_then(|value| value.get("ok"))
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(true)
}

pub(crate) fn upload_refusal_signal(value: Option<&serde_json::Value>) -> String {
    value
        .and_then(|value| value.get("firstMissingSignal"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or("caduceus-upload-relay-refused")
        .to_string()
}

fn authorize_upload(
    headers: &axum::http::HeaderMap,
) -> Result<(), axum::response::Response> {
    let document = headers.get("x-caduceus-document")
        .and_then(|value| value.to_str().ok())
        .filter(|value| !value.trim().is_empty());
    if document.is_none() {
        return Err((axum::http::StatusCode::BAD_REQUEST, axum::Json(serde_json::json!({
            "ok": false, "firstMissingSignal": "caduceus-attendance-document-required"
        }))).into_response());
    }
    Ok(())
}

fn upload_relay_headers(
    source: &axum::http::HeaderMap,
    _attendance: &(),
) -> axum::http::HeaderMap {
    let mut headers = axum::http::HeaderMap::new();
    for (name, value) in source {
        if matches!(
            name.as_str(),
            "connection" | "host" | "keep-alive" | "proxy-authenticate" | "proxy-authorization"
                | "te" | "trailer" | "transfer-encoding" | "upgrade"
        ) {
            continue;
        }
        headers.append(name.clone(), value.clone());
    }
    headers.insert(
        axum::http::header::HOST,
        axum::http::HeaderValue::from_static("caduceus.local"),
    );
    headers
}

pub(crate) async fn relay_upload_body(
    method: &str,
    path: &str,
    source_headers: &axum::http::HeaderMap,
    attendance: &(),
    body: axum::body::Body,
) -> Result<axum::response::Response, String> {
    let socket = crate::bands::caduceus_access::staff_socket_path();
    let stream = tokio::time::timeout(UPLOAD_RELAY_TIMEOUT, tokio::net::UnixStream::connect(socket))
        .await
        .map_err(|_| "caduceus-upload-relay-timeout".to_string())?
        .map_err(|error| format!("caduceus-upload-relay-connect:{error}"))?;
    let io = hyper_util::rt::TokioIo::new(stream);
    let (mut sender, connection) = hyper::client::conn::http1::handshake(io)
        .await
        .map_err(|error| format!("caduceus-upload-relay-handshake:{error}"))?;
    tokio::spawn(async move {
        let _ = connection.await;
    });

    let mut request = hyper::Request::new(body);
    *request.method_mut() = method
        .parse()
        .map_err(|_| "caduceus-upload-relay-method-invalid".to_string())?;
    *request.uri_mut() = path
        .parse()
        .map_err(|_| "caduceus-upload-relay-path-invalid".to_string())?;
    *request.headers_mut() = upload_relay_headers(source_headers, attendance);
    let response = tokio::time::timeout(UPLOAD_RELAY_ANSWER_TIMEOUT, sender.send_request(request))
        .await
        .map_err(|_| "caduceus-upload-relay-answer-timeout".to_string())?
        .map_err(|error| format!("caduceus-upload-relay-request:{error}"))?;
    let (parts, body) = response.into_parts();
    Ok(axum::http::Response::from_parts(
        parts,
        axum::body::Body::new(body),
    ))
}

fn upload_relay_failure_response(error: &str) -> axum::response::Response {
    (
        axum::http::StatusCode::SERVICE_UNAVAILABLE,
        axum::Json(serde_json::json!({
            "ok": false,
            "accepted": false,
            "error": "caduceus-upload-relay-unavailable",
            "firstMissingSignal": safe_access_code(error)
        })),
    )
        .into_response()
}

async fn upload_relay_response(
    method: &str,
    path: String,
    headers: axum::http::HeaderMap,
    attendance: (),
    body: axum::body::Body,
) -> axum::response::Response {
    match relay_upload_body(method, &path, &headers, &attendance, body).await {
        Ok(response) => response,
        Err(error) => upload_relay_failure_response(&error),
    }
}

fn normalize_upload_start(bytes: &[u8]) -> Option<axum::body::Body> {
    let mut body: serde_json::Map<String, serde_json::Value> = serde_json::from_slice(bytes).ok()?;
    let mut changed = false;
    for (canonical, aliases) in [
        ("total_size", &["totalSize", "bytes", "size"][..]),
        ("target_dir", &["targetDir", "destination"][..]),
    ] {
        let explicit = body.contains_key(canonical);
        let mut selected = None;
        for alias in aliases {
            if let Some(value) = body.remove(*alias) {
                changed = true;
                if !explicit {
                    // Do not pick between conflicting spellings by iteration order.
                    if selected.as_ref().is_some_and(|previous| previous != &value) {
                        return None;
                    }
                    selected = Some(value);
                }
            }
        }
        if let Some(value) = selected {
            body.insert(canonical.to_owned(), value);
        }
    }
    changed.then(|| axum::body::Body::from(serde_json::Value::Object(body).to_string()))
}

pub(crate) async fn upload_start_route(
    mut headers: axum::http::HeaderMap,
    body: axum::body::Body,
) -> axum::response::Response {
    let attendance = match authorize_upload(&headers) {
        Ok(attendance) => attendance,
        Err(response) => return response,
    };
    let (body, captured) = capture_upload_body(body, UPLOAD_START_BODY_LIMIT).await;
    let body = match captured.as_deref().and_then(normalize_upload_start) {
        Some(normalized) => {
            headers.remove(axum::http::header::CONTENT_LENGTH);
            normalized
        }
        None => body,
    };
    upload_relay_response(
        "POST",
        "/api/v1/storage/nas-ingress-upload-session/start-a-chunked-upload-session-for-a-named-filename-total-size-and-target-directory".to_string(),
        headers,
        attendance,
        body,
    ).await
}

pub(crate) async fn upload_chunk_route(
    axum::extract::Path((upload_id, index)): axum::extract::Path<(String, String)>,
    headers: axum::http::HeaderMap,
    body: axum::body::Body,
) -> axum::response::Response {
    let attendance = match authorize_upload(&headers) {
        Ok(attendance) => attendance,
        Err(response) => return response,
    };
    upload_relay_response("POST", upload_session_chunk_path(&upload_id, &index), headers, attendance, body).await
}

pub(crate) async fn upload_complete_route(
    axum::extract::Path(upload_id): axum::extract::Path<String>,
    mut headers: axum::http::HeaderMap,
    body: axum::body::Body,
) -> axum::response::Response {
    let attendance = match authorize_upload(&headers) {
        Ok(attendance) => attendance,
        Err(response) => return response,
    };
    let body = upload_session_completion_body(body, &mut headers, &upload_id).await;
    upload_relay_response(
        "POST",
        "/api/v1/storage/nas-ingress-upload-session/complete-an-upload-session-by-its-upload-id-and-install-its-spool-file-at-its-target".to_string(),
        headers,
        attendance,
        body,
    ).await
}

pub(crate) async fn upload_delete_route(
    axum::extract::Path(upload_id): axum::extract::Path<String>,
    mut headers: axum::http::HeaderMap,
    _body: axum::body::Body,
) -> axum::response::Response {
    let attendance = match authorize_upload(&headers) {
        Ok(attendance) => attendance,
        Err(response) => return response,
    };
    headers.remove(axum::http::header::CONTENT_LENGTH);
    headers.insert(axum::http::header::CONTENT_TYPE, axum::http::HeaderValue::from_static("application/json"));
    let body = axum::body::Body::from(serde_json::json!({"upload_id": upload_id}).to_string());
    upload_relay_response(
        "POST",
        "/api/v1/storage/nas-ingress-upload-session/remove-an-upload-session-and-its-spool-file-by-its-upload-id".to_string(),
        headers,
        attendance,
        body,
    )
    .await
}
