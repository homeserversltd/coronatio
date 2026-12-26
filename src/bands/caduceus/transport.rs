use std::sync::Arc;
use crate::bands::caduceus_access::AttendanceCacheService;
use axum::Json;
use axum::body::Bytes;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::IntoResponse;
use crate::bands::load_trace;
use crate::bands::mutation_authority::{
    caduceus_actuate, caduceus_actuate_json, mutation_authority, mutation_config_set,
};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

pub(crate) async fn caduceus_status_route(_headers: axum::http::HeaderMap) -> impl IntoResponse {
    let (health, update, staff) = async { (
        caduceus_http("GET", "/health").await,
        caduceus_http("POST", "/api/v1/appliance/harmonia-update-engine/read-the-harmonia-update-profile-state-and-route-presence").await,
        caduceus_http("POST", "/api/v1/appliance/caduceus-doors/read-the-door-route-list-of-the-active-profile").await,
    ) }.await;
    let ok = health.ok && update.ok && staff.ok;
    let first_missing_signal = if ok {
        "none".to_string()
    } else if !health.ok {
        health.first_missing_signal.clone()
    } else if !update.ok {
        update.first_missing_signal.clone()
    } else {
        staff.first_missing_signal.clone()
    };
    (
        if ok {
            StatusCode::OK
        } else {
            StatusCode::SERVICE_UNAVAILABLE
        },
        Json(serde_json::json!({
            "schema": "coronatio.caduceus.status.v1",
            "ok": ok,
            "caduceusBase": caduceus_transport_readback(),
            "health": health,
            "update": update,
            "staff": staff,
            "firstMissingSignal": first_missing_signal
        })),
    )
}

pub(super) async fn caduceus_mutation_readback(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap, path: &str) -> CaduceusHttpReadback {
    caduceus_actuate(
        &mutation_authority(attendance_cache),
        &headers,
        path,
    ).await
}

pub(crate) async fn caduceus_config_set(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap, path: &str, value: serde_json::Value) -> CaduceusHttpReadback {
    mutation_config_set(
        &mutation_authority(attendance_cache),
        &headers,
        path,
        value,
    ).await
}

pub(crate) async fn caduceus_tab_visibility_lkg_read(tab: &str) -> Option<Vec<String>> {
    let readback = caduceus_http_json(
        "POST",
        "/api/v1/appliance/tab-visibility-lkg/read-the-last-known-good-visible-elements-of-one-tab",
        serde_json::json!({"tab": tab}),
        None,
    ).await;
    if !readback.ok || readback.body.get("ok").and_then(serde_json::Value::as_bool) != Some(true)
        || readback.body.get("present").and_then(serde_json::Value::as_bool) != Some(true) {
        return None;
    }
    serde_json::from_value(readback.body.get("elements")?.clone()).ok()
}

pub(crate) async fn caduceus_tab_visibility_lkg_set(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap, tab: &str, elements: &[String]) {
    let readback = caduceus_actuate_json(
        &mutation_authority(attendance_cache), headers,
        "/api/v1/appliance/tab-visibility-lkg/set-the-last-known-good-visible-elements-of-one-tab",
        serde_json::json!({"tab": tab, "elements": elements}),
    ).await;
    if !readback.ok {
        eprintln!("tab visibility LKG set failed: {}", readback.first_missing_signal);
    }
}

pub(crate) async fn caduceus_tab_visibility_lkg_clear(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap, tab: &str) {
    let readback = caduceus_actuate_json(
        &mutation_authority(attendance_cache), headers,
        "/api/v1/appliance/tab-visibility-lkg/clear-the-last-known-good-visible-elements-of-one-tab",
        serde_json::json!({"tab": tab}),
    ).await;
    if !readback.ok {
        eprintln!("tab visibility LKG clear failed: {}", readback.first_missing_signal);
    }
}

// IRIS T01/T02 permits a guest to choose an already guest-visible regular tab.
// This is deliberately separate from caduceus_config_set: every other config
// mutation remains bound to the Coronatio attendance authority.
pub(crate) async fn caduceus_guest_star_set(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap, value: serde_json::Value) -> CaduceusHttpReadback {
    if crate::bands::caduceus_access::attendance_from_headers(headers).is_some() {
        return caduceus_config_set(attendance_cache, headers, "tabs.starred", value).await;
    }
    caduceus_http_json(
        "POST",
        "/api/v1/appliance/household-config/set-one-household-config-value-by-its-path",
        serde_json::json!({"path": "tabs.starred", "value": value}),
        None,
    ).await
}


#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CaduceusHttpReadback {
    pub(crate) ok: bool,
    pub(crate) status: u16,
    pub(crate) path: String,
    pub(crate) body: serde_json::Value,
    pub(crate) first_missing_signal: String,
}

pub(crate) const CADUCEUS_STAFF_RECEIPT_SCHEMA: &str = "caduceus.staff.receipt.v1";

pub(crate) fn caduceus_receipt_matches_path(body: &serde_json::Value, path: &str) -> bool {
    let Some(path) = path.strip_prefix("/api/v1/").filter(|path| !path.is_empty()) else {
        return false;
    };
    let (noun, verb) = path.rsplit_once('/').unwrap_or((path, ""));
    body.get("schema").and_then(serde_json::Value::as_str) == Some(CADUCEUS_STAFF_RECEIPT_SCHEMA)
        && body.pointer("/stop/noun").and_then(serde_json::Value::as_str) == Some(noun)
        && body.pointer("/stop/verb").and_then(serde_json::Value::as_str) == Some(verb)
}

pub(crate) fn caduceus_socket_path() -> std::path::PathBuf {
    crate::bands::caduceus_access::staff_socket_path()
}

fn caduceus_transport_readback() -> &'static str { "caduceus-uds" }

pub(crate) async fn caduceus_http(method: &str, path: &str) -> CaduceusHttpReadback {
    caduceus_http_timeout(method, path, Duration::from_secs(4)).await
}

pub(crate) async fn caduceus_http_timeout(method: &str, path: &str, timeout: Duration) -> CaduceusHttpReadback {
    caduceus_http_with_attendance_and_document_timeout(method, path, None, None, timeout).await
}

pub(crate) async fn caduceus_http_with_attendance_and_document(
    method: &str,
    path: &str,
    attendance: Option<&crate::bands::caduceus_access::AttendanceProof>,
    document: Option<&str>,
) -> CaduceusHttpReadback {
    caduceus_http_with_attendance_and_document_timeout(
        method,
        path,
        attendance,
        document,
        Duration::from_secs(4),
    ).await
}

pub(crate) async fn caduceus_http_with_attendance_and_document_timeout(
    method: &str,
    path: &str,
    attendance: Option<&crate::bands::caduceus_access::AttendanceProof>,
    document: Option<&str>,
    timeout: Duration,
) -> CaduceusHttpReadback {
    caduceus_http_request(method, path, None, attendance, document, timeout).await
}

pub(crate) async fn caduceus_http_json(
    method: &str,
    path: &str,
    body: serde_json::Value,
    attendance: Option<&crate::bands::caduceus_access::AttendanceProof>,
) -> CaduceusHttpReadback {
    caduceus_http_json_with_attendance(method, path, body, attendance).await
}

async fn caduceus_http_json_with_attendance(method: &str, path: &str, body: serde_json::Value, attendance: Option<&crate::bands::caduceus_access::AttendanceProof>) -> CaduceusHttpReadback {
    caduceus_http_json_with_attendance_and_document(method, path, body, attendance, None).await
}

pub(crate) async fn caduceus_http_json_with_attendance_and_document(
    method: &str,
    path: &str,
    body: serde_json::Value,
    attendance: Option<&crate::bands::caduceus_access::AttendanceProof>,
    document: Option<&str>,
) -> CaduceusHttpReadback {
    caduceus_http_json_with_attendance_and_document_timeout(
        method,
        path,
        body,
        attendance,
        document,
        Duration::from_secs(4),
    ).await
}

pub(crate) async fn caduceus_http_json_with_attendance_and_document_timeout(
    method: &str,
    path: &str,
    body: serde_json::Value,
    attendance: Option<&crate::bands::caduceus_access::AttendanceProof>,
    document: Option<&str>,
    timeout: Duration,
) -> CaduceusHttpReadback {
    caduceus_http_request(method, path, Some(body), attendance, document, timeout).await
}

const CADUCEUS_RESPONSE_LIMIT: usize = 16 * 1024 * 1024;

// Hyper owns HTTP framing. Observe write completion only to preserve the
// existing distinction between request-write and response-read failures.
struct CaduceusIo<'a> {
    stream: tokio::net::UnixStream,
    request_flushed: &'a std::sync::atomic::AtomicBool,
}

impl tokio::io::AsyncRead for CaduceusIo<'_> {
    fn poll_read(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::pin::Pin::new(&mut self.stream).poll_read(cx, buf)
    }
}

impl tokio::io::AsyncWrite for CaduceusIo<'_> {
    fn poll_write(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &[u8],
    ) -> std::task::Poll<std::io::Result<usize>> {
        self.request_flushed.store(false, std::sync::atomic::Ordering::Relaxed);
        std::pin::Pin::new(&mut self.stream).poll_write(cx, buf)
    }

    fn poll_flush(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        let result = std::pin::Pin::new(&mut self.stream).poll_flush(cx);
        if matches!(result, std::task::Poll::Ready(Ok(()))) {
            self.request_flushed.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        result
    }

    fn poll_shutdown(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::pin::Pin::new(&mut self.stream).poll_shutdown(cx)
    }
}

async fn caduceus_exchange(
    stream: tokio::net::UnixStream,
    request: hyper::Request<http_body_util::Full<Bytes>>,
    deadline: tokio::time::Instant,
) -> Result<(StatusCode, axum::http::HeaderMap, Vec<u8>), &'static str> {
    use http_body_util::BodyExt;
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

    let request_flushed = AtomicBool::new(false);
    let exchange = async {
        let io = hyper_util::rt::TokioIo::new(CaduceusIo { stream, request_flushed: &request_flushed });
        let (mut sender, connection) = hyper::client::conn::http1::handshake(io)
            .await.map_err(|_| "caduceus-write-failed")?;
        let receive = async {
            let (parts, mut incoming) = sender.send_request(request).await.map_err(|error| {
                if error.is_incomplete_message() || error.is_parse() {
                    "caduceus-empty-response"
                } else if request_flushed.load(Relaxed) {
                    "caduceus-read-failed"
                } else {
                    "caduceus-write-failed"
                }
            })?.into_parts();
            if hyper::body::Body::size_hint(&incoming).lower() > CADUCEUS_RESPONSE_LIMIT as u64 {
                return Err("caduceus-response-too-large");
            }
            let mut body = Vec::new();
            while let Some(frame) = incoming.frame().await {
                if let Ok(data) = frame.map_err(|_| "caduceus-read-failed")?.into_data() {
                    if body.len().saturating_add(data.len()) > CADUCEUS_RESPONSE_LIMIT {
                        return Err("caduceus-response-too-large");
                    }
                    body.extend_from_slice(&data);
                }
            }
            Ok((parts.status, parts.headers, body))
        };
        // Drive the connection in this same future. Cancelling or timing out
        // drops the socket, including while reading the response body.
        tokio::pin!(receive);
        tokio::select! {
            biased;
            result = &mut receive => result,
            _ = connection => receive.await,
        }
    };
    tokio::time::timeout_at(deadline, exchange).await.map_err(|_| {
        if request_flushed.load(Relaxed) { "caduceus-read-timeout" } else { "caduceus-write-timeout" }
    })?
}

async fn caduceus_http_request(
    method: &str,
    path: &str,
    body: Option<serde_json::Value>,
    attendance: Option<&crate::bands::caduceus_access::AttendanceProof>,
    document: Option<&str>,
    timeout: Duration,
) -> CaduceusHttpReadback {
    let started = Instant::now();
    let deadline = tokio::time::Instant::from_std(started) + timeout;
    let stream = match tokio::time::timeout_at(deadline, tokio::net::UnixStream::connect(caduceus_socket_path())).await {
        Ok(Ok(stream)) => stream,
        Err(_) => return failed_caduceus_call(path, "caduceus-connect-timeout", started, None),
        Ok(Err(error)) if error.kind() == std::io::ErrorKind::TimedOut => {
            return failed_caduceus_call(path, "caduceus-connect-timeout", started, None);
        }
        Ok(Err(_)) => return failed_caduceus_call(path, "caduceus-unreachable", started, None),
    };
    let dispatch = load_trace::begin_dispatch();
    let mut request = hyper::Request::builder()
        .method(method)
        .uri(path)
        .version(axum::http::Version::HTTP_11)
        .header(header::HOST, "caduceus.local")
        .header(header::CONNECTION, "close");
    if let Some(document) = document {
        request = request.header("x-caduceus-document", document);
    }
    if let Some(attendance) = attendance {
        let Ok(mut value) = HeaderValue::from_str(attendance.expose()) else {
            return failed_caduceus_call(path, "caduceus-write-failed", started, Some(&dispatch));
        };
        value.set_sensitive(true);
        request = request.header("x-caduceus-attendance", value);
    }
    if let Some(headers) = request.headers_mut() {
        headers.extend(dispatch.headers().clone());
    }
    let body = if let Some(body) = body {
        request = request.header(header::CONTENT_TYPE, "application/json");
        serde_json::to_vec(&body).unwrap_or_else(|_| b"{}".to_vec())
    } else {
        Vec::new()
    };
    let request = request.header(header::CONTENT_LENGTH, body.len())
        .body(http_body_util::Full::new(Bytes::from(body)));
    let Ok(request) = request else {
        return failed_caduceus_call(path, "caduceus-write-failed", started, Some(&dispatch));
    };
    match caduceus_exchange(stream, request, deadline).await {
        Ok((status, headers, body)) => match std::str::from_utf8(&body) {
            Ok(body) => project_caduceus_response(path, status.as_u16(), &headers, body, started.elapsed(), dispatch),
            Err(_) => failed_caduceus_call(path, "caduceus-read-failed", started, Some(&dispatch)),
        },
        Err(signal) => failed_caduceus_call(path, signal, started, Some(&dispatch)),
    }
}

fn project_caduceus_response(
    path: &str,
    status: u16,
    headers: &axum::http::HeaderMap,
    body_text: &str,
    io_duration: Duration,
    dispatch: load_trace::Dispatch,
) -> CaduceusHttpReadback {
    let status_valid = (100..=599).contains(&status);
    let provider = load_trace::parse_provider_headers(headers);
    let decode_started = load_trace::current().and_then(|scope| scope.stage_start());
    let parsed_body = serde_json::from_str(body_text).unwrap_or_else(|_| serde_json::json!({"raw": body_text}));
    let (body, body_context) = load_trace::capture_provider_body(parsed_body);
    let body_ok = body
        .get("ok")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(status_valid && status < 400);
    let ok = status_valid && status < 400 && body_ok;
    let first_missing_signal = if !status_valid {
        "caduceus-http-status-invalid".to_owned()
    } else {
        let door_signal = (!ok)
            .then(|| body.get("doorSignal").and_then(serde_json::Value::as_str))
            .flatten()
            .filter(|signal| *signal != "none");
        door_signal
            .or_else(|| body.get("firstMissingSignal")
                .or_else(|| body.get("first_missing_signal"))
                .and_then(serde_json::Value::as_str))
            .unwrap_or(if status < 400 && body_ok { "none" } else { "caduceus-http-not-ok" })
            .to_string()
    };
    load_trace::record_provider_response(
        &dispatch,
        provider,
        body_context,
        io_duration,
        decode_started.map(|started| started.elapsed()),
        ok,
        (!ok).then_some(first_missing_signal.as_str()),
    );
    CaduceusHttpReadback {
        ok,
        status,
        path: path.to_string(),
        body,
        first_missing_signal,
    }
}

fn failed_caduceus_call(path: &str, signal: &str, started: Instant, dispatch: Option<&load_trace::Dispatch>) -> CaduceusHttpReadback {
    if let Some(dispatch) = dispatch {
        load_trace::record_dispatch_failure(dispatch, started.elapsed(), signal);
    } else {
        load_trace::record_transport_failure(path, started.elapsed(), signal);
    }
    CaduceusHttpReadback {
        ok: false,
        status: 0,
        path: path.to_string(),
        body: serde_json::json!({"error": "caduceus-upstream-failed"}),
        first_missing_signal: signal.to_owned(),
    }
}
