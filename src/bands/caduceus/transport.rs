use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use crate::bands::caduceus_access::AttendanceCacheService;
use axum::Json;
use axum::body::Bytes;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::IntoResponse;
use crate::bands::load_trace;
use crate::bands::mutation_authority::{
    caduceus_actuate, caduceus_actuate_json, mutation_authority, mutation_config_set,
};
use serde::Serialize;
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
            "ok": ok,
            "caduceusBase": caduceus_transport_readback(),
            "health": health,
            "update": update,
            "staff": staff,
            "first_missing_signal": wire_receipt_signal(&first_missing_signal)
        })),
    )
}

pub(crate) fn caduceus_signal_field(
    body: &serde_json::Map<String, serde_json::Value>,
) -> Option<&serde_json::Value> {
    // A present canonical null is authoritative, not a request for a legacy value.
    body.get("first_missing_signal").or_else(|| body.get("firstMissingSignal"))
}

// Coronatio's own wire receipts have no string sentinel for an unblocked signal.
pub(crate) fn wire_receipt_signal(signal: &str) -> Option<&str> {
    (!matches!(signal, "" | "none")).then_some(signal)
}

fn serialize_wire_receipt_signal<S: serde::Serializer>(signal: &str, serializer: S) -> Result<S::Ok, S::Error> {
    wire_receipt_signal(signal).serialize(serializer)
}

fn named_receipt_signal(value: &serde_json::Value) -> Option<&str> {
    value.as_str().filter(|signal| !matches!(*signal, "" | "none"))
}

pub(crate) fn caduceus_body_signal(body: &serde_json::Value) -> Option<&str> {
    body.as_object().and_then(caduceus_signal_field).and_then(named_receipt_signal)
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
        tracing::warn!("tab visibility LKG set failed: {}", readback.first_missing_signal);
    }
}

pub(crate) async fn caduceus_tab_visibility_lkg_clear(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap, tab: &str) {
    let readback = caduceus_actuate_json(
        &mutation_authority(attendance_cache), headers,
        "/api/v1/appliance/tab-visibility-lkg/clear-the-last-known-good-visible-elements-of-one-tab",
        serde_json::json!({"tab": tab}),
    ).await;
    if !readback.ok {
        tracing::warn!("tab visibility LKG clear failed: {}", readback.first_missing_signal);
    }
}


#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub(crate) struct CaduceusHttpReadback {
    pub(crate) ok: bool,
    pub(crate) status: u16,
    pub(crate) path: String,
    pub(crate) body: serde_json::Value,
    #[serde(serialize_with = "serialize_wire_receipt_signal")]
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
const CADUCEUS_IDLE_LIMIT: usize = 8;
const CADUCEUS_IDLE_TTL: Duration = Duration::from_secs(5);

type CaduceusRequestBody = http_body_util::Full<Bytes>;
type CaduceusWireReply = (StatusCode, axum::http::HeaderMap, Vec<u8>);

#[derive(Default)]
struct RequestWrites {
    sent: AtomicBool,
    flushed: AtomicBool,
}

// Hyper owns framing; observe successful writes separately from flushes.
struct CaduceusIo {
    stream: tokio::net::UnixStream,
    writes: Arc<RequestWrites>,
}

type CaduceusDriver = hyper::client::conn::http1::Connection<
    hyper_util::rt::TokioIo<CaduceusIo>, CaduceusRequestBody,
>;

struct CaduceusConnection {
    sender: hyper::client::conn::http1::SendRequest<CaduceusRequestBody>,
    driver: CaduceusDriver,
    writes: Arc<RequestWrites>,
}

struct IdleConnection {
    path: PathBuf,
    since: Instant,
    connection: CaduceusConnection,
}

static CADUCEUS_IDLE: Mutex<Vec<IdleConnection>> = Mutex::new(Vec::new());

fn take_caduceus_connection(path: &Path) -> Option<CaduceusConnection> {
    let mut idle = CADUCEUS_IDLE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    idle.retain(|entry| entry.since.elapsed() < CADUCEUS_IDLE_TTL && !entry.connection.sender.is_closed());
    let index = idle.iter().rposition(|entry| entry.path == path)?;
    Some(idle.remove(index).connection)
}

fn return_caduceus_connection(path: PathBuf, connection: CaduceusConnection) {
    let mut idle = CADUCEUS_IDLE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if idle.len() == CADUCEUS_IDLE_LIMIT {
        idle.remove(0);
    }
    idle.push(IdleConnection { path, since: Instant::now(), connection });
}

impl tokio::io::AsyncRead for CaduceusIo {
    fn poll_read(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::pin::Pin::new(&mut self.stream).poll_read(cx, buf)
    }
}

impl tokio::io::AsyncWrite for CaduceusIo {
    fn poll_write(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &[u8],
    ) -> std::task::Poll<std::io::Result<usize>> {
        let result = std::pin::Pin::new(&mut self.stream).poll_write(cx, buf);
        if matches!(result, std::task::Poll::Ready(Ok(n)) if n > 0) {
            self.writes.sent.store(true, Relaxed);
            self.writes.flushed.store(false, Relaxed);
        }
        result
    }

    fn poll_flush(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        let result = std::pin::Pin::new(&mut self.stream).poll_flush(cx);
        if matches!(result, std::task::Poll::Ready(Ok(()))) {
            self.writes.flushed.store(true, Relaxed);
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

enum ConnectFailure {
    Socket(std::io::ErrorKind),
    ConnectTimeout,
    HandshakeTimeout,
    Handshake,
}

impl ConnectFailure {
    fn signal(self) -> &'static str {
        match self {
            Self::ConnectTimeout | Self::Socket(std::io::ErrorKind::TimedOut) => "caduceus-connect-timeout",
            Self::Socket(_) => "caduceus-unreachable",
            Self::HandshakeTimeout => "caduceus-write-timeout",
            Self::Handshake => "caduceus-write-failed",
        }
    }
}

async fn connect_caduceus(
    path: &Path,
    deadline: tokio::time::Instant,
) -> Result<CaduceusConnection, ConnectFailure> {
    let stream = tokio::time::timeout_at(deadline, tokio::net::UnixStream::connect(path))
        .await.map_err(|_| ConnectFailure::ConnectTimeout)?
        .map_err(|error| ConnectFailure::Socket(error.kind()))?;
    let writes = Arc::new(RequestWrites::default());
    let io = hyper_util::rt::TokioIo::new(CaduceusIo { stream, writes: Arc::clone(&writes) });
    let (sender, driver) = tokio::time::timeout_at(deadline, hyper::client::conn::http1::handshake(io))
        .await.map_err(|_| ConnectFailure::HandshakeTimeout)?.map_err(|_| ConnectFailure::Handshake)?;
    Ok(CaduceusConnection { sender, driver, writes })
}

struct ExchangeFailure {
    signal: &'static str,
    stale_candidate: bool,
}

fn reply_has_close(headers: &axum::http::HeaderMap) -> bool {
    headers.get_all(header::CONNECTION).iter().any(|value| {
        value.as_bytes().split(|byte| *byte == b',')
            .any(|token| token.trim_ascii().eq_ignore_ascii_case(b"close"))
    })
}

async fn caduceus_exchange(
    sender: &mut hyper::client::conn::http1::SendRequest<CaduceusRequestBody>,
    mut driver: CaduceusDriver,
    writes: &RequestWrites,
    request: hyper::Request<CaduceusRequestBody>,
    deadline: tokio::time::Instant,
    response_limit: usize,
) -> Result<(CaduceusWireReply, Option<CaduceusDriver>), (u16, ExchangeFailure)> {
    use http_body_util::BodyExt;
    use hyper::body::Body;

    writes.sent.store(false, Relaxed);
    writes.flushed.store(false, Relaxed);
    let close_after_exchange = reply_has_close(request.headers());
    let mut response_status = 0;
    let receive = async {
        sender.ready().await.map_err(|_| ExchangeFailure {
            signal: "caduceus-write-failed", stale_candidate: true,
        })?;
        // Once ready, any subsequent writes belong to this request alone.
        writes.sent.store(false, Relaxed);
        writes.flushed.store(false, Relaxed);
        let (parts, mut incoming) = sender.send_request(request).await.map_err(|error| ExchangeFailure {
            signal: if error.is_incomplete_message() || error.is_parse() {
                "caduceus-empty-response"
            } else if writes.flushed.load(Relaxed) {
                "caduceus-read-failed"
            } else {
                "caduceus-write-failed"
            },
            stale_candidate: !error.is_parse(),
        })?.into_parts();
        response_status = parts.status.as_u16();
        let size = incoming.size_hint();
        let self_delimited = size.exact().is_some() || parts.headers.get_all(header::TRANSFER_ENCODING)
            .iter().flat_map(|value| value.as_bytes().split(|byte| *byte == b','))
            .last().is_some_and(|token| token.trim_ascii().eq_ignore_ascii_case(b"chunked"));
        if close_after_exchange && !self_delimited {
            return Err(ExchangeFailure { signal: "caduceus-read-failed", stale_candidate: false });
        }
        let persistent = !close_after_exchange && parts.version == axum::http::Version::HTTP_11
            && !parts.status.is_informational() && self_delimited && !reply_has_close(&parts.headers);
        let over_limit = || ExchangeFailure { signal: "caduceus-response-too-large", stale_candidate: false };
        if size.lower() > response_limit as u64 {
            return Err(over_limit());
        }
        let mut body = Vec::new();
        while let Some(frame) = incoming.frame().await {
            let frame = frame.map_err(|_| ExchangeFailure {
                signal: "caduceus-read-failed", stale_candidate: false,
            })?;
            if let Ok(data) = frame.into_data() {
                if body.len().saturating_add(data.len()) > response_limit {
                    return Err(over_limit());
                }
                body.extend_from_slice(&data);
            }
        }
        Ok(((parts.status, parts.headers, body), persistent))
    };
    // An idle socket owns its driver, but no detached task. On error, timeout or
    // cancellation the checkout is dropped along with both halves of the exchange.
    let exchange = async {
        tokio::pin!(receive);
        tokio::select! {
            biased;
            result = &mut receive => result.map(|(reply, persistent)| (reply, persistent.then_some(driver))),
            _ = &mut driver => {
                drop(driver);
                receive.await.map(|(reply, _)| (reply, None))
            }
        }
    };
    tokio::time::timeout_at(deadline, exchange).await.unwrap_or_else(|_| Err(ExchangeFailure {
        signal: if writes.flushed.load(Relaxed) { "caduceus-read-timeout" } else { "caduceus-write-timeout" },
        stale_candidate: false,
    })).map_err(|failure| (response_status, failure))
}

// Attendance carries sensitive raw bytes: use a fresh socket and never trace,
// pool, or replay this request. Keep the response body opaque to transport.
pub(crate) async fn caduceus_attendance_exchange(
    socket: &Path,
    path: &str,
    body: &[u8],
    timeout: Duration,
    response_limit: usize,
) -> Result<(u16, Vec<u8>), (u16, &'static str)> {
    let deadline = tokio::time::Instant::now() + timeout;
    let request = hyper::Request::builder()
        .method("POST")
        .uri(path)
        .version(axum::http::Version::HTTP_11)
        .header(header::HOST, "caduceus.local")
        .header(header::CONNECTION, "close")
        .header(header::ACCEPT, "application/json")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::CONTENT_LENGTH, body.len())
        .body(http_body_util::Full::new(Bytes::copy_from_slice(body)))
        .map_err(|_| (0, "caduceus-attendance-request-invalid"))?;
    let CaduceusConnection { mut sender, driver, writes } = connect_caduceus(socket, deadline)
        .await.map_err(|failure| (0, match failure {
            ConnectFailure::Socket(std::io::ErrorKind::ConnectionRefused) => "caduceus-attendance-connect-refused",
            ConnectFailure::Socket(std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock)
            | ConnectFailure::ConnectTimeout | ConnectFailure::HandshakeTimeout => "caduceus-attendance-timeout",
            ConnectFailure::Socket(_) => "caduceus-attendance-connect-failed",
            ConnectFailure::Handshake => "caduceus-attendance-write-failed",
        }))?;
    caduceus_exchange(&mut sender, driver, &writes, request, deadline, response_limit).await
        .map(|((status, _, body), _)| (status.as_u16(), body))
        .map_err(|(status, failure)| (status, match failure.signal {
            "caduceus-read-timeout" | "caduceus-write-timeout" => "caduceus-attendance-timeout",
            "caduceus-write-failed" => "caduceus-attendance-write-failed",
            _ => "caduceus-attendance-bad-receipt",
        }))
}

// Fail closed for non-GET verbs unless this exact route is a known read.
fn caduceus_replay_safe(method: &str, path: &str) -> bool {
    method == "GET" || (method == "POST" && matches!(path,
        "/api/v1/appliance/exousia-attendance/status-vault-unlock-and-pin-required-in-one-read"
        | "/api/v1/appliance/household-config/read-the-whole-public-household-config"
        | "/api/v1/appliance/guest-cartridge-registry/list-all-guest-cartridges-from-the-registry-file"
        | "/api/v1/appliance/xenia-guest-register/list-all-guest-xenoi-with-runtime-status"
    ))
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
    let dispatch = load_trace::begin_dispatch();
    let mut request = hyper::Request::builder()
        .method(method)
        .uri(path)
        .version(axum::http::Version::HTTP_11)
        .header(header::HOST, "caduceus.local")
        .header(header::CONNECTION, "keep-alive");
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
    let mut request = Some(request);
    let socket_path = caduceus_socket_path();
    let mut pooled = take_caduceus_connection(&socket_path);
    let result = loop {
        let reused = pooled.is_some();
        let CaduceusConnection { mut sender, driver, writes } = match pooled.take() {
            Some(connection) => connection,
            None => match connect_caduceus(&socket_path, deadline).await {
                Ok(connection) => connection,
                Err(failure) => break Err(failure.signal()),
            },
        };
        let attempt = if reused {
            request.as_ref().expect("pooled attempt precedes fresh attempt").clone()
        } else {
            request.take().expect("one fresh attempt per exchange")
        };
        match caduceus_exchange(&mut sender, driver, &writes, attempt, deadline, CADUCEUS_RESPONSE_LIMIT).await {
            Ok((reply, driver)) => {
                if let Some(driver) = driver.filter(|_| !sender.is_closed()) {
                    return_caduceus_connection(socket_path, CaduceusConnection { sender, driver, writes });
                }
                break Ok(reply);
            }
            Err((_, failure)) if reused && failure.stale_candidate && tokio::time::Instant::now() < deadline
                && (!writes.sent.load(Relaxed) || caduceus_replay_safe(method, path)) => continue,
            Err((_, failure)) => break Err(failure.signal),
        }
    };
    match result {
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
            .then(|| body.get("door_signal").or_else(|| body.get("doorSignal")).and_then(named_receipt_signal))
            .flatten();
        door_signal
            .or_else(|| caduceus_body_signal(&body))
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
