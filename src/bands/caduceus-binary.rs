use axum::extract::State;
use crate::bands::contracts::AppState;
use axum::Json;
use axum::extract::Query;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use crate::bands::caduceus::{caduceus_http_json, caduceus_socket_path};
use crate::bands::mutation_authority::{
    caduceus_actuate_json_with_timeout, mutation_authority, mutation_response_status,
};
use serde::{Deserialize, Serialize};
use std::time::Duration;

const HESTIA_BUNDLE_HEADER_LIMIT: usize = 32 * 1024;
const HESTIA_BUNDLE_BODY_LIMIT: usize = 1024 * 1024;
const HESTIA_STATUS_PATH: &str = "/api/v1/network/house-ca/status-the-house-ca-root-and-leaf-certificates-and-their-validity";
const HESTIA_ROTATE_PATH: &str = "/api/v1/network/house-ca/rotate-the-house-ca-root-key-and-certificate";
const HESTIA_ROTATE_UPSTREAM_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HestiaPlatform {
    Windows,
    Android,
    ChromeOs,
    Linux,
    MacOs,
}

impl HestiaPlatform {
    fn parse(value: Option<&str>) -> Option<Self> {
        match value.unwrap_or("linux") {
            "windows" => Some(Self::Windows),
            "android" => Some(Self::Android),
            "chromeos" => Some(Self::ChromeOs),
            "linux" => Some(Self::Linux),
            // iOS uses the same public PEM certificate as macOS.
            "macos" | "ios" => Some(Self::MacOs),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Windows => "windows",
            Self::Android => "android",
            Self::ChromeOs => "chromeos",
            Self::Linux => "linux",
            Self::MacOs => "macos",
        }
    }

    fn filename(self) -> String {
        let suffix = if self == Self::Windows {
            ".cer"
        } else {
            ".crt"
        };
        format!("homeserver-house-ca-{}{suffix}", self.as_str())
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct HestiaBundleQuery {
    platform: Option<String>,
}

#[derive(Debug)]
struct HestiaUpstreamResponse {
    status: u16,
    body: Vec<u8>,
}

#[derive(Deserialize)]
struct HestiaBundleReceipt {
    ok: bool,
    #[serde(flatten)]
    receipt_fields: serde_json::Value,
    filename: String,
    mime_type: String,
    content_base64: String,
}

fn hestia_public_failure(status: StatusCode, signal: &'static str) -> Response {
    (
        status,
        Json(serde_json::json!({
            "ok": false,
            "message": "The household certificate bundle is unavailable.",
            "first_missing_signal": signal,
        })),
    )
        .into_response()
}

fn hestia_parse_head(
    head: &[u8],
) -> Result<(u16, Vec<(&'static str, HeaderValue)>, Option<usize>), &'static str> {
    let head = std::str::from_utf8(head).map_err(|_| "caduceus-response-invalid")?;
    let mut lines = head.split("\r\n");
    let status = lines
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.parse::<u16>().ok())
        .ok_or("caduceus-response-invalid")?;
    let mut forwarded = Vec::new();
    let mut content_length = None;
    for line in lines {
        let (name, value) = line.split_once(':').ok_or("caduceus-response-invalid")?;
        let value = value.trim();
        match name.to_ascii_lowercase().as_str() {
            "content-type" => forwarded.push((
                "content-type",
                HeaderValue::from_str(value).map_err(|_| "caduceus-response-invalid")?,
            )),
            "content-disposition" => forwarded.push((
                "content-disposition",
                HeaderValue::from_str(value).map_err(|_| "caduceus-response-invalid")?,
            )),
            "content-length" => {
                if content_length.is_some() {
                    return Err("caduceus-response-invalid");
                }
                let length = value
                    .parse::<usize>()
                    .map_err(|_| "caduceus-response-invalid")?;
                content_length = Some(length);
                forwarded.push((
                    "content-length",
                    HeaderValue::from_str(value).map_err(|_| "caduceus-response-invalid")?,
                ));
            }
            "transfer-encoding" => return Err("caduceus-response-framing-unsupported"),
            _ => {}
        }
    }
    Ok((status, forwarded, content_length))
}

async fn hestia_read_upstream(stream: &mut tokio::net::UnixStream) -> Result<HestiaUpstreamResponse, &'static str> {
    use tokio::io::AsyncReadExt;
    let mut raw = Vec::new();
    let mut buffer = [0_u8; 8192];
    let head_end = loop {
        let count = stream
            .read(&mut buffer).await
            .map_err(|_| "caduceus-read-failed")?;
        if count == 0 {
            return Err("caduceus-response-invalid");
        }
        raw.extend_from_slice(&buffer[..count]);
        if let Some(index) = raw.windows(4).position(|window| window == b"\r\n\r\n") {
            break index;
        }
        if raw.len() > HESTIA_BUNDLE_HEADER_LIMIT {
            return Err("caduceus-response-headers-too-large");
        }
    };
    if head_end > HESTIA_BUNDLE_HEADER_LIMIT {
        return Err("caduceus-response-headers-too-large");
    }
    let (status, _headers, content_length) = hestia_parse_head(&raw[..head_end])?;
    if content_length.is_some_and(|length| length > HESTIA_BUNDLE_BODY_LIMIT) {
        return Err("caduceus-response-too-large");
    }
    let mut body = raw[(head_end + 4)..].to_vec();
    if body.len() > HESTIA_BUNDLE_BODY_LIMIT
        || content_length.is_some_and(|length| body.len() > length)
    {
        return Err("caduceus-response-too-large");
    }
    loop {
        if content_length.is_some_and(|length| body.len() == length) {
            break;
        }
        let count = stream
            .read(&mut buffer).await
            .map_err(|_| "caduceus-read-failed")?;
        if count == 0 {
            break;
        }
        body.extend_from_slice(&buffer[..count]);
        if body.len() > HESTIA_BUNDLE_BODY_LIMIT
            || content_length.is_some_and(|length| body.len() > length)
        {
            return Err("caduceus-response-too-large");
        }
    }
    if content_length.is_some_and(|length| body.len() != length) {
        return Err("caduceus-response-invalid");
    }
    Ok(HestiaUpstreamResponse {
        status,
        body,
    })
}

async fn caduceus_hestia_bundle_read(
    platform: HestiaPlatform,
) -> Result<HestiaUpstreamResponse, &'static str> {
    use tokio::io::AsyncWriteExt;
    let timeout = Duration::from_secs(4);
    let mut stream = tokio::time::timeout(timeout, tokio::net::UnixStream::connect(caduceus_socket_path()))
        .await.map_err(|_| "caduceus-unreachable")?.map_err(|_| "caduceus-unreachable")?;
    let body = serde_json::json!({"platform": platform.as_str()}).to_string();
    let path = "/api/v1/network/house-ca/read-the-house-ca-trust-bundle-for-one-platform-by-its-platform";
    let request = format!("POST {path} HTTP/1.1\r\nHost: caduceus.local\r\nConnection: close\r\nAccept: application/x-x509-ca-cert\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", body.len());
    tokio::time::timeout(timeout, stream.write_all(request.as_bytes()))
        .await.map_err(|_| "caduceus-write-failed")?.map_err(|_| "caduceus-write-failed")?;
    tokio::time::timeout(timeout, hestia_read_upstream(&mut stream))
        .await.map_err(|_| "caduceus-read-failed")?
}

pub(crate) async fn hestia_bundle_download_route(Query(query): Query<HestiaBundleQuery>) -> Response {
    let Some(platform) = HestiaPlatform::parse(query.platform.as_deref()) else {
        return hestia_public_failure(StatusCode::BAD_REQUEST, "certificate-platform-invalid");
    };
    let upstream = match caduceus_hestia_bundle_read(platform).await {
        Ok(upstream) => upstream,
        Err(signal) => {
            let status = if signal.starts_with("caduceus-response-") {
                StatusCode::BAD_GATEWAY
            } else {
                StatusCode::SERVICE_UNAVAILABLE
            };
            return hestia_public_failure(status, signal);
        }
    };
    let status = StatusCode::from_u16(upstream.status).unwrap_or(StatusCode::BAD_GATEWAY);
    if !status.is_success() {
        return hestia_public_failure(
            if status.is_client_error() || status.is_server_error() {
                status
            } else {
                StatusCode::BAD_GATEWAY
            },
            "caduceus-bundle-refused",
        );
    }
    let Ok(receipt) = serde_json::from_slice::<HestiaBundleReceipt>(&upstream.body) else {
        return hestia_public_failure(StatusCode::BAD_GATEWAY, "caduceus-response-invalid");
    };
    let signal = receipt.receipt_fields.as_object()
        .and_then(crate::bands::caduceus::caduceus_signal_field);
    let unblocked = match signal {
        Some(serde_json::Value::Null) => true,
        Some(serde_json::Value::String(signal)) => matches!(signal.as_str(), "" | "none"),
        _ => false,
    };
    if status != StatusCode::OK
        || !receipt.ok
        || !unblocked
        || receipt.mime_type != "application/x-x509-ca-cert"
        || receipt.filename != platform.filename()
    {
        return hestia_public_failure(StatusCode::BAD_GATEWAY, "caduceus-response-invalid");
    }
    use base64::Engine as _;
    let Ok(body) = base64::engine::general_purpose::STANDARD.decode(&receipt.content_base64) else {
        return hestia_public_failure(StatusCode::BAD_GATEWAY, "caduceus-response-invalid");
    };
    if body.is_empty() {
        return hestia_public_failure(StatusCode::BAD_GATEWAY, "caduceus-response-invalid");
    }
    let disposition = format!("attachment; filename=\"{}\"", platform.filename());
    let mut response = (status, body).into_response();
    response.headers_mut().insert(
        "content-type",
        HeaderValue::from_static("application/x-x509-ca-cert"),
    );
    response.headers_mut().insert(
        "content-disposition",
        HeaderValue::from_str(&disposition).expect("platform filename is a valid header"),
    );
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

// Only public certificate metadata crosses into the browser.
#[derive(Default, Deserialize, Serialize)]
struct HestiaCertificateStatus {
    ok: bool,
    root_present: bool,
    ca_fingerprint: Option<String>,
    ca_not_after: Option<String>,
    ca_days_remaining: Option<i64>,
    nearest_leaf_identity: Option<String>,
    nearest_leaf_not_after: Option<String>,
    nearest_leaf_days_remaining: Option<i64>,
}

pub(crate) async fn hestia_certificate_status_route() -> impl IntoResponse {
    let readback = caduceus_http_json("POST", HESTIA_STATUS_PATH, serde_json::json!({}), None).await;
    let (status, body) = match readback {
        readback if readback.ok => {
            match serde_json::from_value::<HestiaCertificateStatus>(readback.body) {
                Ok(body) if body.ok => (StatusCode::OK, body),
                _ => (StatusCode::BAD_GATEWAY, HestiaCertificateStatus::default()),
            }
        }
        _ => (StatusCode::SERVICE_UNAVAILABLE, HestiaCertificateStatus::default()),
    };
    (status, [(header::CACHE_CONTROL, "no-store")], Json(body))
}

pub(crate) async fn hestia_refresh_root_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> impl IntoResponse {
    let readback = caduceus_actuate_json_with_timeout(
            &mutation_authority(&state.attendance_cache),
            &headers,
            HESTIA_ROTATE_PATH,
            serde_json::json!({"i-understand-clients-reinstall": true}),
            HESTIA_ROTATE_UPSTREAM_TIMEOUT,
        ).await;

    let reply_ok = readback.body.get("ok").and_then(serde_json::Value::as_bool);
    if readback.ok {
        return if reply_ok == Some(true) {
            (StatusCode::OK, Json(readback.body))
        } else {
            (StatusCode::BAD_GATEWAY, Json(serde_json::json!({
                "ok": false, "first_missing_signal": "caduceus-response-invalid",
            })))
        };
    }
    let signal = readback.first_missing_signal.as_str();
    let status = match (readback.status, signal) {
        (401, _) | (_, "caduceus-attendance-document-required") => StatusCode::UNAUTHORIZED,
        (403, _) => StatusCode::FORBIDDEN,
        _ => mutation_response_status(&readback),
    };
    let body = if reply_ok == Some(false) {
        readback.body
    } else {
        serde_json::json!({"ok": false, "first_missing_signal": signal})
    };
    (status, Json(body))
}
