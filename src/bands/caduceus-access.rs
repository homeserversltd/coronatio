use std::env;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
// Document-attendance projection seam. Coronatio never owns a session, ticket, or capability.
// PIN material crosses this membrane once to Caduceus; the returned attendance proof is
// carried by the current document and its opaque value may appear only in a short-lived,
// non-authoritative process-memory projection key—never persistent storage or mutation authority.
use std::collections::HashMap;
const CADUCEUS_STAFF_SOCKET_DEFAULT: &str = "/run/caduceus/staff.sock";
const CADUCEUS_ACCESS_TIMEOUT: Duration = Duration::from_secs(3);
const ATTENDANCE_PROJECTION_TTL: Duration = Duration::from_secs(5);
const CADUCEUS_ACCESS_MAX_RESPONSE: usize = 16 * 1024;

#[derive(Clone)]
pub(crate) struct CaduceusAccessClient { socket: PathBuf, timeout: Duration }
impl Default for CaduceusAccessClient {
    fn default() -> Self {
        Self::new(staff_socket_path())
    }
}
impl CaduceusAccessClient {
    pub(crate) fn new(socket: impl Into<PathBuf>) -> Self { Self { socket: socket.into(), timeout: CADUCEUS_ACCESS_TIMEOUT } }
    pub(crate) async fn attendance_open_raw_envelope(&self, raw_envelope: &[u8]) -> AttendanceCall { self.call_raw(AttendanceOperation::Open, raw_envelope).await }
    pub(crate) async fn attendance_validate(&self, attendance: &AttendanceProof, document: &str) -> AttendanceCall { self.call(AttendanceOperation::Validate, serde_json::json!({"attendance":attendance.expose(),"documentId":document,"documentIncarnation":document})).await }

    pub(crate) async fn attendance_touch(&self, attendance: &AttendanceProof, document: &str) -> AttendanceCall { self.call(AttendanceOperation::Touch, serde_json::json!({"attendance":attendance.expose(),"documentId":document,"documentIncarnation":document})).await }
    pub(crate) async fn attendance_change_pin(&self, attendance: &AttendanceProof, document: &str, current_pin: &str, new_pin: &str) -> AttendanceCall { self.call(AttendanceOperation::ChangePin, serde_json::json!({"attendance":attendance.expose(),"documentId":document,"documentIncarnation":document,"currentPin":current_pin,"newPin":new_pin})).await }
    pub(crate) async fn attendance_invalidate(&self, attendance: &AttendanceProof, document: &str) -> AttendanceCall { self.call(AttendanceOperation::Invalidate, serde_json::json!({"attendance":attendance.expose(),"documentId":document,"documentIncarnation":document})).await }
    pub(crate) async fn attendance_open_async(&self, pin: String, document: String) -> AttendanceCall {
        self.call(AttendanceOperation::Open, serde_json::json!({"pin":pin,"documentId":document,"documentIncarnation":document})).await
    }
    pub(crate) async fn attendance_validate_async(&self, attendance: AttendanceProof, document: String) -> AttendanceCall {
        self.call(AttendanceOperation::Validate, serde_json::json!({"attendance":attendance.expose(),"documentId":document,"documentIncarnation":document})).await
    }
    pub(crate) async fn attendance_touch_and_bust_async(&self, cache: &Arc<AttendanceCacheService>, attendance: AttendanceProof, document: String) -> AttendanceCall {
        // Complete the attendance/cache transition even if its caller disconnects.
        let client = self.clone();
        let cache = Arc::clone(cache);
        tokio::spawn(async move {
            let call = client.attendance_touch(&attendance, &document).await;
            if !call.receipt.ok { cache.bust_attendance_projection(&attendance, &document, "attendance-ended"); }
            call
        }).await.unwrap_or_else(|_| AttendanceCall::refused(AttendanceOperation::Touch, 0, "caduceus-attendance-task-failed"))
    }
    pub(crate) async fn attendance_change_pin_and_bust_async(&self, cache: &Arc<AttendanceCacheService>, attendance: AttendanceProof, document: String, current_pin: String, new_pin: String) -> AttendanceCall {
        let client = self.clone();
        let cache = Arc::clone(cache);
        tokio::spawn(async move {
            let call = client.attendance_change_pin(&attendance, &document, &current_pin, &new_pin).await;
            if call.receipt.ok { cache.bust_all_attendance_projections("attendance-ended"); }
            call
        }).await.unwrap_or_else(|_| AttendanceCall::refused(AttendanceOperation::ChangePin, 0, "caduceus-attendance-task-failed"))
    }
    pub(crate) async fn attendance_invalidate_and_bust_async(&self, cache: &Arc<AttendanceCacheService>, attendance: AttendanceProof, document: String) -> AttendanceCall {
        let client = self.clone();
        let cache = Arc::clone(cache);
        tokio::spawn(async move {
            let call = client.attendance_invalidate(&attendance, &document).await;
            cache.bust_attendance_projection(&attendance, &document, "attendance-invalidated");
            call
        }).await.unwrap_or_else(|_| AttendanceCall::refused(AttendanceOperation::Invalidate, 0, "caduceus-attendance-task-failed"))
    }
    async fn call(&self, operation: AttendanceOperation, body: serde_json::Value) -> AttendanceCall {
        let encoded = match serde_json::to_vec(&body) { Ok(v) => v, _ => return AttendanceCall::refused(operation, 0, "caduceus-attendance-request-invalid") };
        self.call_raw(operation, &encoded).await
    }
    async fn call_raw(&self, operation: AttendanceOperation, encoded: &[u8]) -> AttendanceCall {
        if encoded.len() > 4096 {
            return AttendanceCall::refused(operation, 0, "caduceus-attendance-request-invalid");
        }
        let mut stream = match tokio::time::timeout(self.timeout, tokio::net::UnixStream::connect(&self.socket)).await {
            Ok(Ok(stream)) => stream,
            Ok(Err(error)) => return AttendanceCall::refused(operation, 0, attendance_io_code("connect", &error)),
            Err(_) => return AttendanceCall::refused(operation, 0, "caduceus-attendance-timeout"),
        };
        let request = format!("POST {} HTTP/1.1\r\nHost: caduceus.local\r\nConnection: close\r\nContent-Type: application/json\r\nAccept: application/json\r\nContent-Length: {}\r\n\r\n", operation.path(), encoded.len());
        let write = async {
            stream.write_all(request.as_bytes()).await?;
            stream.write_all(encoded).await
        };
        match tokio::time::timeout(self.timeout, write).await {
            Ok(Ok(())) => {},
            Ok(Err(error)) => return AttendanceCall::refused(operation, 0, attendance_io_code("write", &error)),
            Err(_) => return AttendanceCall::refused(operation, 0, "caduceus-attendance-timeout"),
        }
        parse_attendance_response(operation, &mut stream, self.timeout).await
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AttendanceOperation { Open, Validate, Touch, ChangePin, Invalidate }
impl AttendanceOperation { fn name(self)->&'static str { match self { Self::Open=>"attendance.open",Self::Validate=>"attendance.validate",Self::Touch=>"attendance.touch",Self::ChangePin=>"attendance.change-pin",Self::Invalidate=>"attendance.invalidate" } } fn path(self)->&'static str { match self { Self::Open=>"/api/v1/appliance/exousia-attendance/open-one-attendance-for-one-document-by-its-pin-and-document-id",Self::Validate=>"/api/v1/appliance/exousia-attendance/validate-the-current-exousia-attendance-without-touching-it",Self::Touch=>"/api/v1/appliance/exousia-attendance/hold-the-current-exousia-attendance-open-by-touching-it",Self::ChangePin=>"/api/v1/appliance/exousia-attendance/change-the-household-pin-under-the-current-exousia-attendance",Self::Invalidate=>"/api/v1/appliance/exousia-attendance/reset-the-exousia-attendance-posture-by-ending-the-current-attendance" } } fn returns_proof(self)->bool { matches!(self,Self::Open) } }
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct AttendanceProof(pub(crate) String);
impl std::fmt::Debug for AttendanceProof { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { f.write_str("AttendanceProof([redacted])") } }
impl AttendanceProof { pub(crate) fn parse(raw:&str)->Option<Self>{ opaque_secret(raw).then(||Self(raw.to_string())) } pub(crate) fn expose(&self)->&str{&self.0} }
fn opaque_secret(raw:&str)->bool { !raw.is_empty() && raw.len()<=1024 && raw.bytes().all(|b| b.is_ascii_alphanumeric()||matches!(b,b'-'|b'_'|b'.')) }
#[derive(Debug,Clone,PartialEq,Eq)]
pub(crate) struct AttendanceReceipt { pub(crate) operation:&'static str,pub(crate) ok:bool,pub(crate) status:u16,pub(crate) code:String }
#[derive(Debug,Clone)]
pub(crate) struct AttendanceCall { pub(crate) receipt:AttendanceReceipt,pub(crate) proof:Option<AttendanceProof> }
impl AttendanceCall {
    fn refused(op:AttendanceOperation,status:u16,code:&str)->Self{Self{receipt:AttendanceReceipt{operation:op.name(),ok:false,status,code:safe_access_code(code)},proof:None}}
}

#[derive(Clone, Hash, PartialEq, Eq)]
struct AttendanceProjectionKey { document: String, attendance: String }

struct AttendanceProjectionEntry { receipt: AttendanceReceipt, expires_at: std::time::Instant }

#[derive(Clone)]
struct AttendanceProjectionResult { receipt: AttendanceReceipt, generation: u64 }

struct AttendanceProjectionFlight { sender: tokio::sync::watch::Sender<Option<AttendanceProjectionResult>> }

struct AttendanceProjectionSlot {
    entry: Option<AttendanceProjectionEntry>,
    flight: Option<Arc<AttendanceProjectionFlight>>,
    generation: u64,
}

fn projection_event(action: &str, reason: &str, document: &str) {
    let safe_reason = match reason {
        "ttl-expired" | "validation-refused" | "attendance-invalidated" | "attendance-ended" | "stream-downgraded" => reason,
        _ => "projection-state-change",
    };
    let safe_document = if document.len() <= 128 && document.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.')) { document } else { "redacted" };
    eprintln!("{}", serde_json::json!({"event":"coronatio.attendance.projection","action":action,"reason":safe_reason,"documentId":safe_document}));
}

fn purge_expired_projection_entries(cache: &mut HashMap<AttendanceProjectionKey, AttendanceProjectionSlot>) {
    let now = std::time::Instant::now();
    let expired_documents = cache.iter_mut().filter_map(|(key, slot)| {
        let expired = slot.entry.as_ref().is_some_and(|entry| entry.expires_at <= now);
        if expired { slot.entry = None; Some(key.document.clone()) } else { None }
    }).collect::<Vec<_>>();
    cache.retain(|_, slot| slot.entry.is_some() || slot.flight.is_some());
    for document in expired_documents { projection_event("expiry", "ttl-expired", &document); }
}

#[derive(Default)]
pub(crate) struct AttendanceCacheService {
    slots: Mutex<HashMap<AttendanceProjectionKey, AttendanceProjectionSlot>>,
}

impl AttendanceCacheService {
    fn clear_attendance_projection(&self, attendance: &AttendanceProof, document: &str) {
        let key = AttendanceProjectionKey { document: document.to_string(), attendance: attendance.expose().to_string() };
        let mut cache = self.slots.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        purge_expired_projection_entries(&mut cache);
        let remove = if let Some(slot) = cache.get_mut(&key) {
            slot.entry = None;
            slot.generation = slot.generation.wrapping_add(1);
            slot.flight.is_none()
        } else {
            false
        };
        if remove { cache.remove(&key); }
    }

    pub(crate) fn fence_attendance_projection(&self, attendance: &AttendanceProof, document: &str) {
        self.clear_attendance_projection(attendance, document);
    }

    pub(crate) fn bust_attendance_projection(&self, attendance: &AttendanceProof, document: &str, reason: &str) {
        self.clear_attendance_projection(attendance, document);
        projection_event("bust", reason, document);
    }

    pub(crate) fn bust_all_attendance_projections(&self, reason: &str) {
        let mut cache = self.slots.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        purge_expired_projection_entries(&mut cache);
        for slot in cache.values_mut() {
            slot.entry = None;
            slot.generation = slot.generation.wrapping_add(1);
        }
        cache.retain(|_, slot| slot.flight.is_some());
        projection_event("bust", reason, "all");
    }

    fn projection_is_current(&self, key: &AttendanceProjectionKey, generation: u64) -> bool {
        let mut cache = self.slots.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        purge_expired_projection_entries(&mut cache);
        cache.get(key).is_some_and(|slot| slot.generation == generation && slot.entry.is_some())
    }

    async fn complete_attendance_projection(
        self: Arc<Self>,
        key: AttendanceProjectionKey,
        attendance: AttendanceProof,
        document: String,
        flight: Arc<AttendanceProjectionFlight>,
        generation: u64,
    ) {
        let call = CaduceusAccessClient::default().attendance_validate_async(attendance, document.clone()).await;
        let mut returned = call.clone();
        let result_generation;
        {
            let mut cache = self.slots.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let mut remove = false;
            if let Some(slot) = cache.get_mut(&key) {
                let same_flight = slot.flight.as_ref().is_some_and(|current| Arc::ptr_eq(current, &flight));
                if same_flight && slot.generation == generation && call.receipt.ok {
                    slot.entry = Some(AttendanceProjectionEntry { receipt: call.receipt.clone(), expires_at: std::time::Instant::now() + ATTENDANCE_PROJECTION_TTL });
                } else if same_flight && slot.generation == generation && !call.receipt.ok {
                    slot.entry = None;
                    slot.generation = slot.generation.wrapping_add(1);
                    projection_event("bust", "validation-refused", &key.document);
                } else if call.receipt.ok {
                    returned = AttendanceCall::refused(AttendanceOperation::Validate, 401, "caduceus-attendance-invalidated");
                }
                result_generation = slot.generation;
                if same_flight { slot.flight = None; }
                remove = slot.entry.is_none() && slot.flight.is_none();
            } else {
                result_generation = generation;
                returned = AttendanceCall::refused(AttendanceOperation::Validate, 401, "caduceus-attendance-invalidated");
            }
            if remove { cache.remove(&key); }
        }
        flight.sender.send_replace(Some(AttendanceProjectionResult { receipt: returned.receipt, generation: result_generation }));
    }

    pub(crate) async fn attendance_projection_call(self: &Arc<Self>, attendance: AttendanceProof, document: String) -> AttendanceCall {
        let key = AttendanceProjectionKey { document: document.clone(), attendance: attendance.expose().to_string() };
        let (flight, leader, generation) = {
            let mut cache = self.slots.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            purge_expired_projection_entries(&mut cache);
            let slot = cache.entry(key.clone()).or_insert_with(|| AttendanceProjectionSlot { entry: None, flight: None, generation: 0 });
            if let Some(entry) = slot.entry.as_ref().filter(|entry| entry.expires_at > std::time::Instant::now()) {
                return AttendanceCall { receipt: entry.receipt.clone(), proof: None };
            }
            if let Some(flight) = slot.flight.as_ref() {
                (Arc::clone(flight), false, slot.generation)
            } else {
                let (sender, _) = tokio::sync::watch::channel(None);
                let flight = Arc::new(AttendanceProjectionFlight { sender });
                let generation = slot.generation;
                slot.flight = Some(Arc::clone(&flight));
                (flight, true, generation)
            }
        };
        if leader {
            let flight_for_task = Arc::clone(&flight);
            tokio::spawn(Arc::clone(self).complete_attendance_projection(key.clone(), attendance, document, flight_for_task, generation));
        }
        let mut receiver = flight.sender.subscribe();
        let pending = receiver.borrow().is_none();
        if pending && receiver.changed().await.is_err() {
            return AttendanceCall::refused(AttendanceOperation::Validate, 503, "caduceus-attendance-projection-coalescing-failed");
        }
        let Some(result) = receiver.borrow().clone() else { return AttendanceCall::refused(AttendanceOperation::Validate, 503, "caduceus-attendance-projection-coalescing-failed"); };
        let receipt = if result.receipt.ok && !self.projection_is_current(&key, result.generation) { AttendanceCall::refused(AttendanceOperation::Validate, 401, "caduceus-attendance-invalidated").receipt } else { result.receipt };
        AttendanceCall { receipt, proof: None }
    }
}

pub(crate) fn safe_access_code(value:&str)->String { if value.len()<=100&&value.bytes().all(|b|b.is_ascii_alphabetic()||b.is_ascii_digit()||b==b'-'){value.to_string()}else{"caduceus-attendance-refused".to_string()} }
fn attendance_io_code(stage: &str, error: &std::io::Error) -> &'static str {
    match error.kind() {
        std::io::ErrorKind::ConnectionRefused if stage == "connect" => "caduceus-attendance-connect-refused",
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => "caduceus-attendance-timeout",
        _ if stage == "connect" => "caduceus-attendance-connect-failed",
        _ => "caduceus-attendance-write-failed",
    }
}

fn read_failure_code(error: &std::io::Error) -> &'static str {
    match error.kind() {
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => "caduceus-attendance-timeout",
        _ => "caduceus-attendance-bad-receipt",
    }
}

async fn parse_attendance_response(op: AttendanceOperation, stream: &mut tokio::net::UnixStream, timeout: Duration) -> AttendanceCall {
    let mut reader = BufReader::new(stream).take((8192 + CADUCEUS_ACCESS_MAX_RESPONSE) as u64);
    let mut status_line = String::new();
    match tokio::time::timeout(timeout, reader.read_line(&mut status_line)).await {
        Ok(Ok(n)) if (1..=4096).contains(&n) => {}
        Ok(Ok(_)) => return AttendanceCall::refused(op, 0, "caduceus-attendance-bad-receipt"),
        Ok(Err(error)) => return AttendanceCall::refused(op, 0, read_failure_code(&error)),
        Err(_) => return AttendanceCall::refused(op, 0, "caduceus-attendance-timeout"),
    }
    let status = status_line.split_whitespace().nth(1).and_then(|value| value.parse().ok()).unwrap_or(0);
    if status == 0 {
        return AttendanceCall::refused(op, 0, "caduceus-attendance-bad-receipt");
    }
    let mut length = None;
    let mut header_bytes = 0;
    loop {
        let mut line = String::new();
        match tokio::time::timeout(timeout, reader.read_line(&mut line)).await {
            Ok(Ok(0)) => return AttendanceCall::refused(op, status, "caduceus-attendance-bad-receipt"),
            Ok(Err(error)) => return AttendanceCall::refused(op, status, read_failure_code(&error)),
            Err(_) => return AttendanceCall::refused(op, status, "caduceus-attendance-timeout"),
            Ok(Ok(_)) => {}
        }
        header_bytes += line.len();
        if header_bytes > 4096 {
            return AttendanceCall::refused(op, status, "caduceus-attendance-bad-receipt");
        }
        if line == "\r\n" {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse().ok();
            }
        }
    }
    let Some(length) = length else { return AttendanceCall::refused(op, status, "caduceus-attendance-bad-receipt"); };
    if length > CADUCEUS_ACCESS_MAX_RESPONSE {
        return AttendanceCall::refused(op, status, "caduceus-attendance-bad-receipt");
    }
    let mut body = vec![0; length];
    match tokio::time::timeout(timeout, reader.read_exact(&mut body)).await {
        Ok(Ok(_)) => {},
        Ok(Err(error)) => return AttendanceCall::refused(op, status, read_failure_code(&error)),
        Err(_) => return AttendanceCall::refused(op, status, "caduceus-attendance-timeout"),
    }
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&body) else { return AttendanceCall::refused(op, status, "caduceus-attendance-bad-receipt"); };
    let Some(object) = value.as_object() else { return AttendanceCall::refused(op, status, "caduceus-attendance-bad-receipt"); };
    let ok = object.get("ok").and_then(|value| value.as_bool()).unwrap_or(false);
    let code = object
        .get("code")
        .or_else(|| object.get("firstMissingSignal"))
        .or_else(|| object.get("first_missing_signal"))
        .and_then(|value| value.as_str())
        .unwrap_or(if ok { "none" } else { "caduceus-attendance-refused" });
    if status < 200 || status >= 300 || !ok {
        return AttendanceCall::refused(op, status, code);
    }
    let proof = if op.returns_proof() {
        object.get("attendance").or_else(|| object.get("proof")).and_then(|value| value.as_str()).and_then(AttendanceProof::parse)
    } else {
        None
    };
    if op.returns_proof() && proof.is_none() {
        return AttendanceCall::refused(op, status, "caduceus-attendance-bad-receipt");
    }
    AttendanceCall { receipt: AttendanceReceipt { operation: op.name(), ok: true, status, code: "none".to_string() }, proof }
}
pub(crate) fn staff_socket_path() -> PathBuf {
    if let Some(path) = env::var_os("CADUCEUS_STAFF_SOCKET").filter(|value| !value.is_empty()) {
        return PathBuf::from(path);
    }
    PathBuf::from(CADUCEUS_STAFF_SOCKET_DEFAULT)
}

pub(crate) fn document_incarnation_from_headers(headers:&axum::http::HeaderMap)->Option<String>{headers.get("x-caduceus-document").and_then(|v|v.to_str().ok()).map(str::trim).filter(|v|!v.is_empty()&&v.len()<=128&&v.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'-'|b'_'|b'.'))).map(ToOwned::to_owned)}
pub(crate) fn attendance_from_headers(headers:&axum::http::HeaderMap)->Option<AttendanceProof>{headers.get("x-caduceus-attendance").and_then(|v|v.to_str().ok()).and_then(AttendanceProof::parse)}
