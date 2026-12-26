use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderValue, Method, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use crate::bands::{indicators, iris, load_trace, pulse, xenia_discovery};
use crate::bands::caduceus::{
    caduceus_http, caduceus_http_json_with_attendance_and_document,
    caduceus_hyalos_reflect_best_effort, CaduceusHttpReadback,
};
use crate::bands::caduceus_access::safe_access_code;
use crate::bands::contracts::{AppState, CoronatioTabContract, TabList, TabManifest};
use crate::bands::crown_law::{
    boundary_readback, frontend_storage_readback, html_escape, load_iris_facts_sync,
    monitor_pulse_readback, native_crown_panes, registry_readback, render_plan_tabbar,
    render_stats_elements_fragment, topic_catalog_readback, validate_tab_manifest,
};
use crate::bands::full_rust_routes::{
    is_safe_service_name, linker_fragment_route, LinkerQuery, portal_service_action_allowed,
    portal_service_is_allowlisted, read_portals_config,
};
use crate::bands::iris::{RenderState, Session};
use crate::bands::mutation_authority::mutation_response_status;
use crate::bands::routes::{
    appliance_cartridge, ApplianceCartridge, build_tab_contracts, load_appliance_cartridges,
    registry_config_value, safe_cartridge_url, xenia_status,
};
use crate::bands::shell::{
    admin_pane_body, backblaze_pane_body, CROWN_CONTENT_SECURITY_POLICY, devices_pane_body,
    is_safe_tab_id, linker_pane_body, portals_pane_body, render_admin_document_patch,
    render_crown_shell, stats_pane_body, upload_pane_body,
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::fs;

pub(crate) async fn topics_route() -> impl IntoResponse {
    Json(topic_catalog_readback())
}

pub(crate) async fn monitor_pulse_route() -> impl IntoResponse {
    Json(monitor_pulse_readback())
}

pub(crate) async fn frontend_storage_route() -> impl IntoResponse {
    Json(frontend_storage_readback())
}

pub(crate) async fn boundary_route() -> impl IntoResponse {
    Json(boundary_readback())
}

async fn route_boundary_fallback(method: Method, uri: Uri) -> impl IntoResponse {
    let normalized = uri.path().to_string();
    if normalized.starts_with("/api/") {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "schema": "coronatio.api.error.v1",
                "error": "api route not found",
                "path": normalized,
                "method": method.as_str(),
                "policy": "API clients receive JSON 404; website endpoints must be explicitly registered Rust routes"
            })),
        )
            .into_response();
    }
    Html(render_crown_shell().await).into_response()
}

pub(crate) async fn pane_route(Path(pane_id): Path<String>) -> impl IntoResponse {
    if !is_safe_tab_id(&pane_id) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "invalid pane id"})),
        )
            .into_response();
    }

    match native_crown_panes()
        .into_iter()
        .find(|pane| pane.id == pane_id)
    {
        Some(pane) => Json(pane).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "pane not found"})),
        )
            .into_response(),
    }
}

pub(crate) async fn tabs_route(State(state): State<AppState>) -> impl IntoResponse {
    match load_tab_manifests(&state.tab_root).await {
        Ok(tabs) => Json(TabList {
            schema: "coronatio.tabs.v1".to_string(),
            tab_root: state.tab_root.display().to_string(),
            native_panes: native_crown_panes(),
            tabs,
            native_tab_contracts: registry_readback().await.native_tab_contracts,
        })
        .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": error.to_string()})),
        )
            .into_response(),
    }
}

pub(crate) async fn tab_manifest_route(
    State(state): State<AppState>,
    Path(tab_id): Path<String>,
) -> Response {
    if !is_safe_tab_id(&tab_id) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "invalid tab id"})),
        )
            .into_response();
    }

    match load_tab_manifest(&state.tab_root, &tab_id).await {
        Ok(Some(manifest)) => Json(manifest).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "tab not found"})),
        )
            .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": error.to_string()})),
        )
            .into_response(),
    }
}

async fn load_tab_manifests(tab_root: &PathBuf) -> Result<Vec<TabManifest>, std::io::Error> {
    let mut tabs = Vec::new();
    let mut entries = match fs::read_dir(tab_root).await {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(tabs),
        Err(error) => return Err(error),
    };

    while let Some(entry) = entries.next_entry().await? {
        if !entry.file_type().await?.is_dir() {
            continue;
        }
        let tab_id = entry.file_name().to_string_lossy().to_string();
        if !is_safe_tab_id(&tab_id) {
            continue;
        }
        if let Some(manifest) = load_tab_manifest(tab_root, &tab_id).await? {
            tabs.push(manifest);
        }
    }
    tabs.sort_by(|left, right| left.order.cmp(&right.order).then(left.id.cmp(&right.id)));
    Ok(tabs)
}

async fn load_tab_manifest(
    tab_root: &std::path::Path,
    tab_id: &str,
) -> Result<Option<TabManifest>, std::io::Error> {
    let manifest_path = tab_root.join(tab_id).join("tab.json");
    let raw = match fs::read_to_string(manifest_path).await {
        Ok(raw) => raw,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let manifest = serde_json::from_str::<TabManifest>(&raw)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    if manifest.id != tab_id || !is_safe_tab_id(&manifest.id) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "tab id mismatch or unsafe tab id",
        ));
    }
    validate_tab_manifest(&manifest)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    Ok(Some(manifest))
}


#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum CartridgeFaultKind {
    Timeout,
    UpstreamError,
    TabNotFound,
    ProxyUnreachable,
    PackCssRefused,
}

impl CartridgeFaultKind {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Timeout => "timeout",
            Self::UpstreamError => "upstream-error",
            Self::TabNotFound => "tab-not-found",
            Self::ProxyUnreachable => "proxy-unreachable",
            Self::PackCssRefused => "pack-css-refused",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CartridgeFaultReceipt {
    tab_id: String,
    fault_kind: CartridgeFaultKind,
    occurred_at: u64,
    first_missing_signal: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    probe_signal: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    probe_endpoint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct CartridgeFaultReadback {
    schema: String,
    readback_lane: String,
    capacity: usize,
    receipts: Vec<CartridgeFaultReceipt>,
}

const CARTRIDGE_FAULT_RECEIPT_CAPACITY: usize = 32;
static CARTRIDGE_FAULT_RECEIPTS: OnceLock<Mutex<VecDeque<CartridgeFaultReceipt>>> = OnceLock::new();

fn cartridge_fault_receipts() -> &'static Mutex<VecDeque<CartridgeFaultReceipt>> {
    CARTRIDGE_FAULT_RECEIPTS.get_or_init(|| Mutex::new(VecDeque::with_capacity(CARTRIDGE_FAULT_RECEIPT_CAPACITY)))
}

fn record_cartridge_fault(tab_id: &str, fault_kind: CartridgeFaultKind) -> CartridgeFaultReceipt {
    let signal = fault_kind.as_str().to_string();
    record_cartridge_fault_signal(tab_id, fault_kind, &signal)
}

pub(crate) fn record_cartridge_fault_signal(tab_id: &str, fault_kind: CartridgeFaultKind, first_missing_signal: &str) -> CartridgeFaultReceipt {
    record_cartridge_fault_details(tab_id, fault_kind, first_missing_signal, None, None)
}

fn record_cartridge_probe_fault(tab_id: &str, fault_kind: CartridgeFaultKind, rung: &str, probe_signal: &str, probe_endpoint: &str) -> CartridgeFaultReceipt {
    record_cartridge_fault_details(tab_id, fault_kind, rung, Some(probe_signal), Some(probe_endpoint))
}

fn record_cartridge_fault_details(tab_id: &str, fault_kind: CartridgeFaultKind, first_missing_signal: &str, probe_signal: Option<&str>, probe_endpoint: Option<&str>) -> CartridgeFaultReceipt {
    let receipt = CartridgeFaultReceipt {
        tab_id: tab_id.to_string(),
        fault_kind,
        occurred_at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0),
        first_missing_signal: first_missing_signal.to_string(),
        probe_signal: probe_signal.map(str::to_string),
        probe_endpoint: probe_endpoint.map(str::to_string),
    };
    let mut payload = serde_json::json!({
        "fault_kind": receipt.fault_kind.as_str(),
        "first_missing_signal": receipt.first_missing_signal,
        "occurred_at": receipt.occurred_at,
        "phase": "cartridge-fault",
    });
    if let Some(signal) = receipt.probe_signal.as_deref() { payload["probe_signal"] = serde_json::Value::String(signal.to_string()); }
    if let Some(endpoint) = receipt.probe_endpoint.as_deref() { payload["probe_endpoint"] = serde_json::Value::String(endpoint.to_string()); }
    caduceus_hyalos_reflect_best_effort(
        if native_crown_panes().into_iter().any(|pane| pane.id == tab_id) {
            "crown-cartridge-fault"
        } else {
            "xenia"
        },
        "error".to_string(),
        format!("cartridge fault: {}", receipt.fault_kind.as_str()),
        Some(tab_id.to_string()),
        Some(payload),
    );
    let mut receipts = cartridge_fault_receipts().lock().expect("cartridge fault receipts lock");
    while receipts.len() >= CARTRIDGE_FAULT_RECEIPT_CAPACITY { receipts.pop_front(); }
    receipts.push_back(receipt.clone());
    receipt
}

pub(crate) async fn faults_route() -> impl IntoResponse {
    let receipts = cartridge_fault_receipts()
        .lock()
        .expect("cartridge fault receipts lock")
        .iter()
        .cloned()
        .collect();
    Json(CartridgeFaultReadback {
        schema: "coronatio.cartridge-faults.v1".to_string(),
        readback_lane: "occurred_at-unix-seconds".to_string(),
        capacity: CARTRIDGE_FAULT_RECEIPT_CAPACITY,
        receipts,
    })
}

fn xenia_text(tab: &CoronatioTabContract, field: &str) -> Option<String> {
    tab.xenia_entry.as_ref()?.get(field)?.as_str().map(str::to_string)
}

fn xenia_kind(tab: &CoronatioTabContract) -> Option<String> {
    tab.kind.as_ref().and_then(serde_json::Value::as_str).map(str::to_string)
}

fn xenia_client_class(tab: &CoronatioTabContract) -> Option<String> {
    tab.client_class.as_ref().and_then(serde_json::Value::as_str).map(str::to_string)
}

fn xenia_static_dir(tab: &CoronatioTabContract) -> Option<String> {
    let entry = tab.xenia_entry.as_ref()?;
    entry.get("static_dir").or_else(|| entry.get("staticDir"))
        .or_else(|| entry.get("install").and_then(|install| install.get("static_dir").or_else(|| install.get("staticDir"))))
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty() && !value.starts_with('/') && !value.split('/').any(|part| part == ".."))
        .map(str::to_string)
}

async fn xenia_row_url(tab_id: &str) -> Option<String> {
    let value = registry_config_value().await;
    let row = value.get("tabs")?.get(tab_id)?;
    row.get("url").or_else(|| row.get("config").and_then(|config| config.get("url")))
        .and_then(serde_json::Value::as_str).and_then(safe_cartridge_url)
}

fn xenia_static_url(tab_id: &str, static_dir: &str, leaf: &str) -> String {
    let leaf = leaf.trim_start_matches('/');
    format!("/tabs/{}/{}/{}", tab_id, static_dir, leaf)
}

fn xenia_visible_recovery(tab_id: &str, rung: &str, message: &str) -> Response {
    let kind = if rung.contains("timeout") {
        CartridgeFaultKind::Timeout
    } else if rung == "pack-css" || rung.starts_with("pack-css-") {
        CartridgeFaultKind::PackCssRefused
    } else if matches!(rung, "declared" | "listening" | "probe") || rung.contains("unreachable") {
        CartridgeFaultKind::ProxyUnreachable
    } else {
        CartridgeFaultKind::UpstreamError
    };
    if rung == "probe" {
        if let Some((probe_signal, probe_endpoint)) = parse_probe_detail(message) {
            fragment_probe_fault(StatusCode::SERVICE_UNAVAILABLE, tab_id, CartridgeFaultKind::ProxyUnreachable, "probe", probe_signal, probe_endpoint, "The guest process could not be reached. Try again shortly.")
        } else {
            fragment_fault_with_signal(StatusCode::SERVICE_UNAVAILABLE, tab_id, CartridgeFaultKind::ProxyUnreachable, "probe", "The guest process could not be reached. Try again shortly.")
        }
    } else {
        fragment_fault_with_signal(StatusCode::SERVICE_UNAVAILABLE, tab_id, kind, rung, message)
    }
}

fn parse_probe_detail(detail: &str) -> Option<(&str, &str)> {
    let (probe_signal, endpoint) = detail.split_once(";endpoint=")?;
    (!probe_signal.is_empty() && !endpoint.is_empty()).then_some((probe_signal, endpoint))
}

fn xenia_response_has_mime(response: &Response, expected: &str) -> bool {
    response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|value| value.trim().eq_ignore_ascii_case(expected))
}

async fn xenia_read_proxy_body_bounded(mut body: Body) -> Result<Bytes, &'static str> {
    tokio::time::timeout(xenia_discovery::PROXY_TIMEOUT, async {
        let mut bytes = Vec::new();
        while let Some(frame) = http_body_util::BodyExt::frame(&mut body).await {
            let frame = frame.map_err(|_| "proxy-read-failed")?;
            if let Ok(data) = frame.into_data() {
                if bytes.len().saturating_add(data.len()) > xenia_discovery::MAX_BODY {
                    return Err("response-body-too-large");
                }
                bytes.extend_from_slice(&data);
            }
        }
        Ok::<Bytes, &'static str>(Bytes::from(bytes))
    })
    .await
    .map_err(|_| "proxy-timeout")?
}

fn xenia_style_sheet_recovery(tab_id: &str, signal: &str, message: &str) -> Response {
    let rung = format!("style-sheet-{signal}");
    xenia_visible_recovery(tab_id, &rung, message)
}

fn xenia_unknown_style_mode(tab_id: &str, mode: &str) {
    caduceus_hyalos_reflect_best_effort(
        "xenia",
        "error".to_string(),
        format!("Unsupported Xenia style mode: {mode}"),
        Some(tab_id.to_string()),
        Some(serde_json::json!({"phase": "admit-style", "mode": mode})),
    );
}

fn xenia_pack_css_refused(tab_id: &str, offender: &str, already_recorded: bool) -> Response {
    let signal = format!("pack-css-refused:{offender}");
    let message = format!("PackCssRefused: {offender}");
    let mut response = if already_recorded {
        let receipt = CartridgeFaultReceipt {
            tab_id: tab_id.to_string(),
            fault_kind: CartridgeFaultKind::PackCssRefused,
            occurred_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_secs())
                .unwrap_or(0),
            first_missing_signal: signal.clone(),
            probe_signal: None,
            probe_endpoint: None,
        };
        render_fragment_fault(
            StatusCode::UNPROCESSABLE_ENTITY,
            tab_id,
            &receipt,
            &signal,
            &message,
        )
    } else {
        fragment_fault_with_signal(
            StatusCode::UNPROCESSABLE_ENTITY,
            tab_id,
            CartridgeFaultKind::PackCssRefused,
            &signal,
            &message,
        )
    };
    response.headers_mut().insert(
        "x-coronatio-fault",
        HeaderValue::from_static("pack-css-refused"),
    );
    response
}

async fn admit_process_fragment(
    tab: &CoronatioTabContract,
    endpoint: &str,
    path: &str,
    fragment_handoff: Option<Response>,
) -> Response {
    let response = match fragment_handoff {
        Some(response) => Ok(response),
        None => xenia_discovery::proxy(
            &tab.id,
            endpoint,
            Method::GET,
            path,
            &axum::http::HeaderMap::new(),
            Body::empty(),
        )
        .await,
    };
    let fragment_response = match response {
        Ok(response) if response.status().is_redirection() => {
            return xenia_visible_recovery(
                &tab.id,
                "redirect-refused",
                "The guest fragment route attempted a redirect.",
            );
        }
        Ok(response)
            if response.status().is_success()
                && response
                    .headers()
                    .get(header::CONTENT_TYPE)
                    .and_then(|value| value.to_str().ok())
                    .is_some_and(|value| value.to_ascii_lowercase().starts_with("text/html")) =>
        {
            response
        }
        Ok(_) => {
            return xenia_visible_recovery(
                &tab.id,
                "fragment-nonrenderable",
                "The fragment route did not return renderable HTML.",
            );
        }
        Err(signal) => {
            return xenia_visible_recovery(
                &tab.id,
                signal,
                "The fragment route did not answer within its boundary.",
            );
        }
    };

    let Some(style) = tab
        .xenia_entry
        .as_ref()
        .and_then(|entry| entry.get("style"))
        .filter(|style| !style.is_null())
    else {
        return fragment_response;
    };
    let Some(mode_value) = style.get("mode").filter(|mode| !mode.is_null()) else {
        return fragment_response;
    };
    let Some(mode) = mode_value.as_str() else {
        xenia_unknown_style_mode(&tab.id, "non-string");
        return fragment_response;
    };
    match mode {
        "crown" | "replace" => return fragment_response,
        "extend" => {}
        _ => {
            xenia_unknown_style_mode(&tab.id, mode);
            return fragment_response;
        }
    }

    let Some(sheet) = style
        .get("sheet")
        .and_then(serde_json::Value::as_str)
        .filter(|sheet| !sheet.is_empty())
    else {
        return xenia_style_sheet_recovery(
            &tab.id,
            "missing",
            "The declared guest style sheet is missing.",
        );
    };
    let sheet_path = format!("/{sheet}");
    if let Err(signal) = xenia_discovery::validate_proxy_path(&sheet_path) {
        return xenia_style_sheet_recovery(
            &tab.id,
            signal,
            "The declared guest style-sheet path is invalid.",
        );
    }
    if sheet_path == path {
        return xenia_style_sheet_recovery(
            &tab.id,
            "fragment-path-reused-as-style-sheet",
            "The guest fragment route cannot also serve as its style sheet.",
        );
    }
    let sheet_response = match xenia_discovery::proxy(
        &tab.id,
        endpoint,
        Method::GET,
        &sheet_path,
        &axum::http::HeaderMap::new(),
        Body::empty(),
    )
    .await
    {
        Ok(response) => response,
        Err(signal) => {
            return xenia_style_sheet_recovery(
                &tab.id,
                signal,
                "The guest style sheet did not answer within its boundary.",
            );
        }
    };
    let sheet_status = sheet_response.status();
    let legacy_pack_css_refused = sheet_path == "/static/pack.css"
        && sheet_status == StatusCode::UNPROCESSABLE_ENTITY
        && sheet_response
            .headers()
            .get("x-coronatio-fault")
            .and_then(|value| value.to_str().ok())
            == Some("pack-css-refused")
        && xenia_response_has_mime(&sheet_response, "text/plain");
    if legacy_pack_css_refused {
        let body = match xenia_read_proxy_body_bounded(sheet_response.into_body()).await {
            Ok(body) => body,
            Err(signal) => {
                return xenia_style_sheet_recovery(
                    &tab.id,
                    signal,
                    "The guest style-sheet refusal could not be read within its boundary.",
                );
            }
        };
        let Some(payload) = std::str::from_utf8(&body).ok() else {
            return xenia_style_sheet_recovery(
                &tab.id,
                "refusal-body-invalid",
                "The guest style-sheet refusal could not be read.",
            );
        };
        let Some(offender) = payload
            .strip_prefix("PackCssRefused: ")
            .map(|value| value.trim_end_matches(&['\r', '\n'][..]))
            .filter(|offender| !offender.is_empty())
        else {
            return xenia_style_sheet_recovery(
                &tab.id,
                "refusal-body-invalid",
                "The guest style-sheet refusal could not be read.",
            );
        };
        return xenia_pack_css_refused(&tab.id, offender, true);
    }
    if !sheet_status.is_success() {
        return xenia_style_sheet_recovery(
            &tab.id,
            "status",
            &format!("The guest style sheet returned HTTP {sheet_status}."),
        );
    }
    if !xenia_response_has_mime(&sheet_response, "text/css") {
        return xenia_style_sheet_recovery(
            &tab.id,
            "content-type",
            "The guest style sheet did not return text/css.",
        );
    }
    let css_bytes = match xenia_read_proxy_body_bounded(sheet_response.into_body()).await {
        Ok(bytes) => bytes,
        Err(signal) => {
            return xenia_style_sheet_recovery(
                &tab.id,
                signal,
                "The guest style sheet could not be read within its boundary.",
            );
        }
    };
    let lint_offender = xenia_discovery::pack_css_offender(&css_bytes);
    let markup_offender = css_bytes
        .iter()
        .position(|byte| *byte == b'<')
        .map(|_| "html-markup-byte".to_string());
    if let Some(offender) = lint_offender.or(markup_offender) {
        return xenia_pack_css_refused(&tab.id, &offender, false);
    }

    let (mut parts, fragment_body) = fragment_response.into_parts();
    let fragment_bytes = match xenia_read_proxy_body_bounded(fragment_body).await {
        Ok(bytes) => bytes,
        Err(signal) => {
            return xenia_visible_recovery(
                &tab.id,
                &format!("fragment-{signal}"),
                "The fragment body could not be read within its boundary.",
            );
        }
    };
    let opening = format!(
        "<style data-xenia-style=\"{}\">",
        html_escape(&tab.id)
    );
    let closing = b"</style>";
    let Some(total_len) = opening
        .len()
        .checked_add(css_bytes.len())
        .and_then(|length| length.checked_add(closing.len()))
        .and_then(|length| length.checked_add(fragment_bytes.len()))
    else {
        return xenia_style_sheet_recovery(
            &tab.id,
            "combined-body-too-large",
            "The guest style sheet and fragment exceed the crown body bound.",
        );
    };
    if total_len > xenia_discovery::MAX_BODY {
        return xenia_style_sheet_recovery(
            &tab.id,
            "combined-body-too-large",
            "The guest style sheet and fragment exceed the crown body bound.",
        );
    }
    let mut styled_fragment = Vec::with_capacity(total_len);
    styled_fragment.extend_from_slice(opening.as_bytes());
    styled_fragment.extend_from_slice(&css_bytes);
    styled_fragment.extend_from_slice(closing);
    styled_fragment.extend_from_slice(&fragment_bytes);
    if parts.headers.contains_key(header::CONTENT_LENGTH) {
        let content_length = total_len.to_string();
        parts.headers.insert(
            header::CONTENT_LENGTH,
            HeaderValue::from_bytes(content_length.as_bytes())
                .expect("decimal content length is a valid header value"),
        );
    }
    Response::from_parts(parts, Body::from(Bytes::from(styled_fragment)))
}

fn fragment_probe_fault(status: StatusCode, tab_id: &str, fault_kind: CartridgeFaultKind, rung: &str, probe_signal: &str, probe_endpoint: &str, message: &str) -> Response {
    let receipt = record_cartridge_probe_fault(tab_id, fault_kind, rung, probe_signal, probe_endpoint);
    render_fragment_fault(status, tab_id, &receipt, rung, message)
}

fn xenia_static_admission(tab: &CoronatioTabContract, static_dir: &str, client_class: &str) -> Response {
    match client_class {
        "fragment" => Html(format!(
            r#"<div class="cartridge-viewport" data-cartridge-id="{}" hx-get="{}" hx-trigger="load" hx-swap="innerHTML"></div>"#,
            html_escape(&tab.id), html_escape(&xenia_static_url(&tab.id, static_dir, "fragment")),
        )).into_response(),
        "iframe" => Html(format!(
            r#"<div class="cartridge-viewport" data-cartridge-id="{}"><iframe src="{}" title="{}" sandbox="allow-scripts allow-same-origin allow-forms" referrerpolicy="same-origin"></iframe></div>"#,
            html_escape(&tab.id), html_escape(&xenia_static_url(&tab.id, static_dir, "")), html_escape(&tab.display_name),
        )).into_response(),
        _ => xenia_visible_recovery(&tab.id, "client-class", "The guest presentation class is not renderable."),
    }
}

async fn paired_xenos(tab_id: &str) -> Option<CoronatioTabContract> {
    let value = registry_config_value().await;
    let status = xenia_status(true).await;
    build_tab_contracts(&value, &status).await.into_iter()
        .find(|tab| tab.id == tab_id && tab.xenia_entry.is_some())
}

async fn admit_xenos(tab: CoronatioTabContract) -> Response {
    let kind = xenia_kind(&tab).unwrap_or_default();
    let client_class = xenia_client_class(&tab).unwrap_or_else(|| "fragment".to_string());
    match kind.as_str() {
        "iframe" => match (client_class.as_str(), xenia_row_url(&tab.id).await) {
            ("iframe", Some(url)) => Html(format!(
                r#"<div class="cartridge-viewport" data-cartridge-id="{}"><iframe src="{}" title="{}" sandbox="allow-scripts allow-same-origin allow-forms" referrerpolicy="same-origin"></iframe></div>"#,
                html_escape(&tab.id), html_escape(&url), html_escape(&tab.display_name),
            )).into_response(),
            ("iframe", None) => xenia_visible_recovery(&tab.id, "iframe-row-url", "The guest row has no usable URL."),
            _ => xenia_visible_recovery(&tab.id, "iframe-client-class", "An iframe guest must use the iframe presentation class."),
        },
        "cartridge-static" => match xenia_static_dir(&tab) {
            Some(static_dir) => xenia_static_admission(&tab, &static_dir, &client_class),
            None => xenia_visible_recovery(&tab.id, "static-dir", "The static guest has no safe static directory."),
        },
        "cartridge-process" => {
            let handoff_fragment = client_class == "fragment";
            let outcome = xenia_discovery::discover(&tab, handoff_fragment).await;
            let discovery = outcome.discovery;
            let fragment_handoff = outcome.fragment_response;
            if discovery.content_kind.as_deref() == Some("static") {
                return discovery.static_dir.as_deref()
                    .map(|static_dir| xenia_static_admission(&tab, static_dir, &client_class))
                    .unwrap_or_else(|| xenia_visible_recovery(&tab.id, "static-dir", "Static fallback has no safe directory."));
            }
            let Some(endpoint) = discovery.endpoint.as_deref() else {
                let fault = discovery.fault_signal.as_deref().unwrap_or("none:no-process-transport");
                let mut parts = fault.splitn(2, ':');
                let rung = parts.next().unwrap_or("none");
                let message = parts.next().unwrap_or("No process transport answered.");
                return xenia_visible_recovery(&tab.id, rung, message);
            };
            if discovery.content_kind.as_deref() != Some("html") {
                return xenia_visible_recovery(&tab.id, "content-kind", "The discovered response is not renderable HTML.");
            }
            match client_class.as_str() {
                "iframe" => Html(format!(
                    r#"<div class="cartridge-viewport" data-cartridge-id="{}"><iframe src="/api/tabs/{}/" title="{}" sandbox="allow-scripts allow-same-origin allow-forms" referrerpolicy="same-origin"></iframe></div>"#,
                    html_escape(&tab.id), html_escape(&tab.id), html_escape(&tab.display_name),
                )).into_response(),
                "fragment" => {
                    let path = xenia_text(&tab, "fragment_path").or_else(|| xenia_text(&tab, "fragmentPath")).unwrap_or_else(|| "/fragment".to_string());
                    admit_process_fragment(&tab, endpoint, &path, fragment_handoff).await
                }
                _ => xenia_visible_recovery(&tab.id, "client-class", "The guest presentation class is not renderable."),
            }
        }
        _ => xenia_visible_recovery(&tab.id, "kind", "The guest installation kind is not supported."),
    }
}

pub(crate) fn expired_attendance_fragment_response() -> Response {
    (StatusCode::UNAUTHORIZED, [("hx-trigger", "coronatio:attendance-expired"), ("cache-control", "no-store")]).into_response()
}

fn hidden_admission_response(headers: &axum::http::HeaderMap, session: Session, tab_id: &str) -> Response {
    if session == Session::Guest && crate::bands::caduceus_access::attendance_from_headers(headers).is_some() {
        expired_attendance_fragment_response()
    } else {
        fragment_fault(StatusCode::NOT_FOUND, tab_id, CartridgeFaultKind::TabNotFound)
    }
}

pub(crate) async fn admin_admission_refusal(headers: &axum::http::HeaderMap) -> Option<Response> {
    if session_projection_from_headers(headers).await != Session::Guest { return None; }
    Some(if crate::bands::caduceus_access::attendance_from_headers(headers).is_some() {
        expired_attendance_fragment_response()
    } else {
        StatusCode::NOT_FOUND.into_response()
    })
}

pub(crate) async fn admit_tab_route(headers: axum::http::HeaderMap, Path(tab_id): Path<String>) -> impl IntoResponse {
    let session = session_projection_from_headers(&headers).await;
    let mut response = if !is_safe_tab_id(&tab_id) {
        fragment_fault(StatusCode::BAD_REQUEST, &tab_id, CartridgeFaultKind::UpstreamError)
    } else if tab_id == "linker" {
        let facts = load_iris_facts_sync().await;
        let visible = iris::plan(&facts, session).tabs.into_iter().any(|grant| grant.tab_id == tab_id && grant.state != RenderState::Absent);
        if visible { linker_fragment_route(headers.clone(), Query(LinkerQuery::default())).await }
        else { hidden_admission_response(&headers, session, &tab_id) }
    } else if let Some(cartridge) = appliance_cartridge(&tab_id).await {
        let facts = load_iris_facts_sync().await;
        let visible = iris::plan(&facts, session).tabs.into_iter().any(|grant| grant.tab_id == tab_id && grant.state != RenderState::Absent);
        if !visible { hidden_admission_response(&headers, session, &tab_id) }
        else { Html(render_cartridge_iframe_fragment(&cartridge)).into_response() }
    } else if let Some(pane) = native_crown_panes().into_iter().find(|pane| pane.id == tab_id) {
        let facts = load_iris_facts_sync().await;
        let visible = iris::plan(&facts, session).tabs.into_iter().any(|grant| grant.tab_id == pane.id && grant.state != RenderState::Absent);
        if visible { Html(render_og_pane_fragment(&tab_id, session).await).into_response() }
        else { hidden_admission_response(&headers, session, &tab_id) }
    } else if let Some(xenos) = paired_xenos(&tab_id).await {
        let facts = load_iris_facts_sync().await;
        let visible = iris::plan(&facts, session).tabs.into_iter().any(|grant| grant.tab_id == tab_id && grant.state != RenderState::Absent);
        if visible { admit_xenos(xenos).await } else { hidden_admission_response(&headers, session, &tab_id) }
    } else {
        fragment_fault(StatusCode::NOT_FOUND, &tab_id, CartridgeFaultKind::TabNotFound)
    };
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response.headers_mut().insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    response.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(CROWN_CONTENT_SECURITY_POLICY));
    response
}

async fn xenia_proxy_response(tab_id: String, path: String, method: Method, uri: Uri, headers: axum::http::HeaderMap, body: Body) -> Response {
    if !is_safe_tab_id(&tab_id) {
        return fragment_fault(StatusCode::BAD_REQUEST, &tab_id, CartridgeFaultKind::UpstreamError);
    }
    if let Err(signal) = xenia_discovery::validate_proxy_path(&path) {
        return xenia_visible_recovery(&tab_id, signal, "The guest path is not valid for the crown proxy.");
    }
    let Some(tab) = paired_xenos(&tab_id).await else {
        return fragment_fault(StatusCode::NOT_FOUND, &tab_id, CartridgeFaultKind::TabNotFound);
    };
    let session = session_projection_from_headers(&headers).await;
    let facts = load_iris_facts_sync().await;
    if !iris::plan(&facts, session).tabs.into_iter().any(|grant| grant.tab_id == tab_id && grant.state != RenderState::Absent) {
        return hidden_admission_response(&headers, session, &tab_id);
    }
    if xenia_kind(&tab).as_deref() != Some("cartridge-process") {
        return fragment_fault(StatusCode::NOT_FOUND, &tab_id, CartridgeFaultKind::TabNotFound);
    }
    let discovery = xenia_discovery::discover(&tab, false).await.discovery;
    let Some(endpoint) = discovery.endpoint.as_deref() else {
        let fault = discovery.fault_signal.as_deref().unwrap_or("none:no-process-transport");
        let mut parts = fault.splitn(2, ':');
        return xenia_visible_recovery(
            &tab_id,
            parts.next().unwrap_or("none"),
            parts.next().unwrap_or("No process transport answered."),
        );
    };
    let mut path_and_query = path;
    if let Some(query) = uri.query() { path_and_query.push('?'); path_and_query.push_str(query); }
    let fragment_path = xenia_text(&tab, "fragment_path")
        .or_else(|| xenia_text(&tab, "fragmentPath"))
        .unwrap_or_else(|| "/fragment".to_string());
    let fragment_response = path_and_query.split('?').next() == Some(fragment_path.as_str());
    match xenia_discovery::proxy(&tab_id, endpoint, method, &path_and_query, &headers, body).await {
        Ok(mut response) => {
            if fragment_response && response.headers().get(header::CONTENT_TYPE).and_then(|value| value.to_str().ok()).is_some_and(|value| value.to_ascii_lowercase().starts_with("text/html")) {
                response.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(CROWN_CONTENT_SECURITY_POLICY));
            }
            no_store(response)
        }
        Err(signal) => xenia_visible_recovery(&tab_id, signal, "The guest route did not answer within its boundary."),
    }
}

pub(crate) async fn xenia_proxy_default_route(Path(tab_id): Path<String>, method: Method, uri: Uri, headers: axum::http::HeaderMap, body: Body) -> Response {
    let path = paired_xenos(&tab_id).await
        .and_then(|tab| xenia_text(&tab, "fragment_path").or_else(|| xenia_text(&tab, "fragmentPath")))
        .unwrap_or_else(|| "/fragment".to_string());
    xenia_proxy_response(tab_id, path, method, uri, headers, body).await
}

pub(crate) async fn xenia_proxy_root_route(Path(tab_id): Path<String>, method: Method, uri: Uri, headers: axum::http::HeaderMap, body: Body) -> Response {
    xenia_proxy_response(tab_id, "/".to_string(), method, uri, headers, body).await
}

pub(crate) async fn xenia_proxy_path_route(Path((tab_id, _path)): Path<(String, String)>, method: Method, uri: Uri, headers: axum::http::HeaderMap, body: Body) -> Response {
    let prefix = format!("/api/tabs/{tab_id}");
    let path = uri
        .path()
        .strip_prefix(&prefix)
        .filter(|suffix| suffix.starts_with('/'))
        .unwrap_or("")
        .to_string();
    xenia_proxy_response(tab_id, path, method, uri, headers, body).await
}

pub(crate) async fn render_cartridge_pane_hosts() -> String {
    load_appliance_cartridges().await.into_iter().map(|cartridge| format!(
        r#"<section class="pane" id="pane-{}" data-pane-panel="{}" data-view-panel="{}" role="tabpanel" aria-label="{}"></section>"#,
        html_escape(&cartridge.id), html_escape(&cartridge.id), html_escape(&cartridge.id), html_escape(&cartridge.title)
    )).collect::<Vec<_>>().join("")
}

fn render_cartridge_iframe_fragment(cartridge: &ApplianceCartridge) -> String {
    format!(r#"<div class="cartridge-viewport" data-cartridge-id="{}"><iframe src="{}" title="{}" sandbox="allow-scripts allow-same-origin allow-forms" referrerpolicy="same-origin"></iframe></div>"#,
        html_escape(&cartridge.id), html_escape(&cartridge.url), html_escape(&cartridge.title))
}

fn fragment_fault(status: StatusCode, tab_id: &str, fault_kind: CartridgeFaultKind) -> Response {
    let signal = fault_kind.as_str().to_string();
    fragment_fault_with_signal(status, tab_id, fault_kind, &signal, "This pane is unavailable.")
}

fn fragment_fault_with_signal(status: StatusCode, tab_id: &str, fault_kind: CartridgeFaultKind, signal: &str, message: &str) -> Response {
    let receipt = record_cartridge_fault_signal(tab_id, fault_kind, signal);
    render_fragment_fault(status, tab_id, &receipt, signal, message)
}

fn render_fragment_fault(status: StatusCode, tab_id: &str, receipt: &CartridgeFaultReceipt, signal: &str, message: &str) -> Response {
    use maud::html;
    use xenia_kit::ux::{Button, ButtonTone, Hx, Swap};

    let body = html! {
        div hidden data-cartridge-fault="true"
            data-cartridge-fault-kind=(receipt.fault_kind.as_str())
            data-first-missing-signal=(signal)
            data-probe-signal=(receipt.probe_signal.as_deref().unwrap_or_default())
            data-probe-endpoint=(receipt.probe_endpoint.as_deref().unwrap_or_default())
            data-tab-id=(tab_id)
            data-cartridge-fault-occurred-at=(receipt.occurred_at) {}
        section class="pane-content" {
            h1 { (tab_id) " is unavailable" }
            p { (message) }
            (Button {
                tone: Some(ButtonTone::Secondary),
                button_type: true,
                hx: Hx {
                    get: Some(format!("/admit/{tab_id}")),
                    target: Some("closest [data-view-panel]".into()),
                    swap: Some(Swap::InnerHtml),
                    ..Hx::default()
                },
                ..Button::new("Try again")
            })
        }
    }
    .into_string();
    let mut response = (status, [("x-coronatio-fault", "cartridge-fragment")], Html(body)).into_response();
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response.headers_mut().insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    response.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(CROWN_CONTENT_SECURITY_POLICY));
    response
}

pub(crate) fn no_store(mut response: Response) -> Response {
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response.headers_mut().insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    response
}

async fn render_og_pane_fragment(tab_id: &str, session: Session) -> String {
    let Some(pane) = native_crown_panes().into_iter().find(|pane| pane.id == tab_id) else {
        record_cartridge_fault(tab_id, CartridgeFaultKind::TabNotFound);
        return format!(r#"<div hidden data-cartridge-fault="true" data-cartridge-fault-kind="tab-not-found" data-tab-id="{}"></div>"#, tab_id);
    };
    if pane.admin_only && session != Session::Admin {
        record_cartridge_fault(tab_id, CartridgeFaultKind::TabNotFound);
        return format!(r#"<div hidden data-cartridge-fault="true" data-cartridge-fault-kind="tab-not-found" data-tab-id="{}"></div>"#, tab_id);
    }
    // Keep the legacy admission fragment payloads while sharing the owning pane bodies.
    match tab_id {
        "admin" => admin_pane_body().to_owned(),
        "portals" => format!("\n{}      ", portals_pane_body()).replace(
            r#"data-portals-fragment="/api/portals/elements""#,
            r#"data-portals-fragment="/api/portals/elements" hx-get="/api/portals/elements" hx-trigger="portals-admitted" hx-target="this" hx-swap="innerHTML" hx-request='{"timeout":8000}'"#,
        ),
        "upload" => format!("\n{}      ", upload_pane_body(Session::Admin)),
        "stats" => format!("\n{}      ", stats_pane_body(&render_stats_elements_fragment(session).await)),
        "backblaze" => backblaze_pane_body().to_owned(),
        "linker" => linker_pane_body().to_owned(),
        "devices" => devices_pane_body(),
        _ => {
            record_cartridge_fault(tab_id, CartridgeFaultKind::TabNotFound);
            format!(r#"<div hidden data-cartridge-fault="true" data-cartridge-fault-kind="tab-not-found" data-tab-id="{}"></div>"#, tab_id)
        }
    }
}

pub(crate) async fn session_from_headers(headers: &axum::http::HeaderMap) -> Session {
    let (Some(document), Some(attendance)) = (crate::bands::caduceus_access::document_incarnation_from_headers(headers), crate::bands::caduceus_access::attendance_from_headers(headers)) else { return Session::Guest; };
    let call = crate::bands::caduceus_access::CaduceusAccessClient::default().attendance_validate(&attendance, &document).await;
    if !call.receipt.ok { crate::bands::caduceus_access::bust_attendance_projection(&attendance, &document, "validation-refused"); }
    call.receipt.ok.then_some(Session::Admin).unwrap_or(Session::Guest)
}

pub(crate) async fn session_projection_from_headers(headers: &axum::http::HeaderMap) -> Session {
    let (Some(document), Some(attendance)) = (crate::bands::caduceus_access::document_incarnation_from_headers(headers), crate::bands::caduceus_access::attendance_from_headers(headers)) else { return Session::Guest; };
    crate::bands::caduceus_access::attendance_projection_call(attendance, document).await.receipt.ok.then_some(Session::Admin).unwrap_or(Session::Guest)
}

const CADUCEUS_SESSION_BODY_MAX: usize = 4 * 1024;

fn session_projection(call: crate::bands::caduceus_access::AttendanceCall) -> serde_json::Value {
    serde_json::json!({"schema":"coronatio.caduceus.attendance.projection.v1","ok":call.receipt.ok,"admin":call.receipt.ok,"attendance":call.proof.map(|proof| proof.0),"firstMissingSignal":call.receipt.code})
}

fn guest_session_projection(signal: &str) -> serde_json::Value {
    serde_json::json!({"schema":"coronatio.caduceus.attendance.projection.v1","ok":false,"admin":false,"firstMissingSignal":crate::bands::caduceus_access::safe_access_code(signal)})
}

async fn document_admission_projection(call: crate::bands::caduceus_access::AttendanceCall) -> serde_json::Value {
    let mut projection = session_projection(call);
    if projection.get("ok").and_then(serde_json::Value::as_bool) == Some(true) {
        let object = projection.as_object_mut().expect("attendance projection object");
        object.insert("adminPatch".to_string(), serde_json::Value::String(render_admin_document_patch().await));
        object.insert("adminTabs".to_string(), serde_json::Value::String(render_plan_tabbar(Session::Admin).await));
    }
    projection
}

fn session_response(status: StatusCode, projection: serde_json::Value, clear_cookie: bool) -> Response {
    let mut response = (status, Json(projection)).into_response();
    let _ = clear_cookie;
    response
}

fn json_content_type(headers: &axum::http::HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .map(str::trim)
        .is_some_and(|value| value.eq_ignore_ascii_case("application/json") || value.to_ascii_lowercase().ends_with("+json"))
}

fn attendance_failure_status(call: &crate::bands::caduceus_access::AttendanceCall) -> StatusCode {
    if call.receipt.ok {
        return StatusCode::OK;
    }
    match call.receipt.code.as_str() {
        "caduceus-attendance-wrong-document"
        | "caduceus-attendance-document-wrong"
        | "caduceus-attendance-document-mismatch"
        | "caduceus-attendance-document-incarnation-mismatch" => StatusCode::BAD_REQUEST,
        "caduceus-access-refused"
        | "caduceus-attendance-refused"
        | "caduceus-attendance-pin-refused"
        | "caduceus-attendance-not-current"
        | "caduceus-attendance-invalid"
        | "caduceus-attendance-required"
        | "caduceus-stale-incarnation"
        | "caduceus-attendance-stale-incarnation"
        | "caduceus-attendance-pin-wrong"
        | "exousia-pin-required"
        | "exousia-pin-wrong"
        | "caduceus-attendance-stale-document"
        | "caduceus-attendance-incarnation-stale" => StatusCode::UNAUTHORIZED,
        "caduceus-attendance-unbound"
        | "caduceus-attendance-verifier-unbound"
        | "caduceus-signer-stale-derived"
        | "caduceus-signer-current-bind-unavailable"
        | "caduceus-signer-verification-unavailable" => StatusCode::SERVICE_UNAVAILABLE,
        _ => StatusCode::SERVICE_UNAVAILABLE,
    }
}

fn attendance_projection_response(
    headers: &axum::http::HeaderMap,
    route: &str,
    status: StatusCode,
    projection: serde_json::Value,
    document: Option<&str>,
) -> Response {
    let code = projection.get("firstMissingSignal").and_then(serde_json::Value::as_str).unwrap_or("none");
    let origin = headers.get(header::ORIGIN).and_then(|value| value.to_str().ok());
    eprintln!("{}", serde_json::json!({
        "event": "coronatio.attendance.projection",
        "route": route,
        "upstreamOutcomeCode": code,
        "mappedHttpStatus": status.as_u16(),
        "origin": origin,
        "documentId": document,
    }));
    session_response(status, projection, false)
}

pub(crate) async fn caduceus_attendance_open_route(headers: axum::http::HeaderMap, body: axum::body::Bytes) -> Response {
    const ROUTE: &str = "/api/v1/attendance/open";
    if !json_content_type(&headers) || body.len() > CADUCEUS_SESSION_BODY_MAX {
        return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-access-request-invalid"), None);
    }
    let Ok(body) = serde_json::from_slice::<serde_json::Value>(&body) else {
        return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-access-request-invalid"), None);
    };
    let Some(pin) = body.get("pin").and_then(serde_json::Value::as_str).filter(|pin| !pin.is_empty() && pin.len() <= 256) else {
        return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("exousia-pin-required"), None);
    };
    let Some(document) = crate::bands::caduceus_access::document_incarnation_from_headers(&headers) else { return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-attendance-document-required"), None); };
    let call = crate::bands::caduceus_access::CaduceusAccessClient::default().attendance_open_async(pin.to_string(), document.clone()).await;
    let status = attendance_failure_status(&call);
    attendance_projection_response(&headers, ROUTE, status, document_admission_projection(call).await, Some(&document))
}

pub(crate) async fn caduceus_attendance_validate_route(headers: axum::http::HeaderMap) -> Response {
    const ROUTE: &str = "/api/v1/attendance/validate";
    let Some(document) = crate::bands::caduceus_access::document_incarnation_from_headers(&headers) else { return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-attendance-document-required"), None); };
    let Some(attendance) = crate::bands::caduceus_access::attendance_from_headers(&headers) else { return attendance_projection_response(&headers, ROUTE, StatusCode::UNAUTHORIZED, guest_session_projection("caduceus-attendance-required"), Some(&document)); };
    let call = crate::bands::caduceus_access::attendance_projection_call(attendance, document.clone()).await;
    let status = attendance_failure_status(&call);
    attendance_projection_response(&headers, ROUTE, status, session_projection(call), Some(&document))
}

pub(crate) async fn caduceus_attendance_touch_route(headers: axum::http::HeaderMap) -> Response {
    const ROUTE: &str = "/api/v1/attendance/touch";
    let Some(document) = crate::bands::caduceus_access::document_incarnation_from_headers(&headers) else { return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-attendance-document-required"), None); };
    let Some(attendance) = crate::bands::caduceus_access::attendance_from_headers(&headers) else { return attendance_projection_response(&headers, ROUTE, StatusCode::UNAUTHORIZED, guest_session_projection("caduceus-attendance-required"), Some(&document)); };
    let call = crate::bands::caduceus_access::CaduceusAccessClient::default().attendance_touch_and_bust_async(attendance, document.clone()).await;
    let status = attendance_failure_status(&call);
    attendance_projection_response(&headers, ROUTE, status, session_projection(call), Some(&document))
}

pub(crate) async fn caduceus_attendance_change_pin_route(headers: axum::http::HeaderMap, body: axum::body::Bytes) -> Response {
    const ROUTE: &str = "/api/v1/attendance/change-pin";
    let Some(document) = crate::bands::caduceus_access::document_incarnation_from_headers(&headers) else { return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-attendance-document-required"), None); };
    let Some(attendance) = crate::bands::caduceus_access::attendance_from_headers(&headers) else { return attendance_projection_response(&headers, ROUTE, StatusCode::UNAUTHORIZED, guest_session_projection("caduceus-attendance-required"), Some(&document)); };
    if !json_content_type(&headers) || body.len() > CADUCEUS_SESSION_BODY_MAX {
        return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-attendance-request-invalid"), Some(&document));
    }
    let Ok(body) = serde_json::from_slice::<serde_json::Value>(&body) else {
        return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-attendance-request-invalid"), Some(&document));
    };
    let Some(current_pin) = body.get("currentPin").and_then(serde_json::Value::as_str).filter(|pin| !pin.is_empty() && pin.len() <= 512) else {
        return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-attendance-currentPin-missing"), Some(&document));
    };
    let Some(new_pin) = body.get("newPin").and_then(serde_json::Value::as_str).filter(|pin| !pin.is_empty() && pin.len() <= 512) else {
        return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-attendance-newPin-missing"), Some(&document));
    };
    let call = crate::bands::caduceus_access::CaduceusAccessClient::default().attendance_change_pin_and_bust_async(attendance, document.clone(), current_pin.to_string(), new_pin.to_string()).await;
    let status = attendance_failure_status(&call);
    attendance_projection_response(&headers, ROUTE, status, session_projection(call), Some(&document))
}

pub(crate) async fn caduceus_attendance_invalidate_route(headers: axum::http::HeaderMap) -> Response {
    const ROUTE: &str = "/api/v1/attendance/invalidate";
    let Some(document) = crate::bands::caduceus_access::document_incarnation_from_headers(&headers) else { return attendance_projection_response(&headers, ROUTE, StatusCode::BAD_REQUEST, guest_session_projection("caduceus-attendance-document-required"), None); };
    let Some(attendance) = crate::bands::caduceus_access::attendance_from_headers(&headers) else { return attendance_projection_response(&headers, ROUTE, StatusCode::UNAUTHORIZED, guest_session_projection("caduceus-attendance-required"), Some(&document)); };
    crate::bands::caduceus_access::fence_attendance_projection(&attendance, &document);
    let call = crate::bands::caduceus_access::CaduceusAccessClient::default().attendance_invalidate_and_bust_async(attendance, document.clone()).await;
    let invalidated = call.receipt.ok;
    pulse::downgrade_document(&document);
    indicators::downgrade_core_document(&document);
    let status = attendance_failure_status(&call);
    let projection = if invalidated { guest_session_projection("none") } else { session_projection(call) };
    attendance_projection_response(&headers, ROUTE, status, projection, Some(&document))
}

const AGENT_SERVICE_RATE_LIMIT_MAX: u8 = 5;
const AGENT_SERVICE_RATE_LIMIT_WINDOW: std::time::Duration = std::time::Duration::from_secs(60);
const AGENT_SERVICE_RATE_LIMIT_PEER_CAP: usize = 1024;

#[derive(Default)]
struct AgentServicePeerLimiter {
    peers: std::collections::HashMap<std::net::IpAddr, AgentServicePeerWindow>,
}

struct AgentServicePeerWindow {
    started: std::time::Instant,
    attempts: u8,
}

impl AgentServicePeerLimiter {
    fn allow(&mut self, peer: std::net::IpAddr) -> bool {
        self.allow_at(peer, std::time::Instant::now())
    }

    fn allow_at(&mut self, peer: std::net::IpAddr, now: std::time::Instant) -> bool {
        self.peers.retain(|_, window| {
            now.checked_duration_since(window.started)
                .is_some_and(|elapsed| elapsed < AGENT_SERVICE_RATE_LIMIT_WINDOW)
        });
        let expired = self
            .peers
            .get(&peer)
            .is_some_and(|window| now.checked_duration_since(window.started).is_none());
        if expired {
            self.peers.remove(&peer);
        }
        if let Some(window) = self.peers.get_mut(&peer) {
            if window.attempts >= AGENT_SERVICE_RATE_LIMIT_MAX {
                return false;
            }
            window.attempts += 1;
            return true;
        }
        if self.peers.len() >= AGENT_SERVICE_RATE_LIMIT_PEER_CAP {
            if let Some(oldest) = self
                .peers
                .iter()
                .min_by_key(|(_, window)| window.started)
                .map(|(peer, _)| *peer)
            {
                self.peers.remove(&oldest);
            }
        }
        self.peers.insert(peer, AgentServicePeerWindow { started: now, attempts: 1 });
        true
    }
}

static AGENT_SERVICE_PEER_LIMITER: OnceLock<Mutex<AgentServicePeerLimiter>> = OnceLock::new();

fn agent_service_peer_allowed(connect_info: axum::extract::ConnectInfo<SocketAddr>) -> bool {
    let peer = connect_info.0.ip();
    AGENT_SERVICE_PEER_LIMITER
        .get_or_init(|| Mutex::new(AgentServicePeerLimiter::default()))
        .lock()
        .expect("agent service peer limiter lock")
        .allow(peer)
}

pub(crate) async fn caduceus_agent_service_route(
    connect_info: axum::extract::ConnectInfo<SocketAddr>,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    if !json_content_type(&headers) || body.len() > CADUCEUS_SESSION_BODY_MAX || body.is_empty() {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-agent-request-invalid", None, None, None);
    }
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&body) else {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-agent-request-invalid", None, None, None);
    };
    let Some(object) = value.as_object() else {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-agent-request-invalid", None, None, None);
    };
    for field in ["schema", "intent_id", "transition", "version", "timestamp"] {
        if !object.contains_key(field) {
            return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-staff-kernel-missing", None, None, None);
        }
    }
    if object.get("schema").and_then(serde_json::Value::as_str) != Some("caduceus.staff.v1") {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-staff-schema-foreign", None, None, None);
    }
    if object.get("transition").and_then(serde_json::Value::as_str) != Some("exousia.open") {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-agent-transition-invalid", None, None, None);
    }
    let Some(pin) = object
        .get("flags")
        .and_then(serde_json::Value::as_object)
        .and_then(|flags| flags.get("exousia"))
        .and_then(serde_json::Value::as_object)
        .and_then(|exousia| exousia.get("pin"))
        .and_then(serde_json::Value::as_str)
        .filter(|pin| !pin.is_empty() && pin.len() <= 256)
    else {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "exousia-pin-required", None, None, None);
    };
    let _pin_is_process_memory_only = pin;
    let Some(target) = object.get("target").and_then(serde_json::Value::as_object) else {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-agent-target-invalid", None, None, None);
    };
    let Some(service) = target.get("service").and_then(serde_json::Value::as_str).map(str::trim).filter(|service| is_safe_service_name(service) && service.len() <= 128) else {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-agent-service-invalid", None, None, None);
    };
    let Some(action) = target.get("action").and_then(serde_json::Value::as_str).map(str::trim).filter(|action| portal_service_action_allowed(action)) else {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-agent-action-invalid", Some(service), None, None);
    };
    let expected_document = agent_service_document(action);
    let Some(document) = target.get("document").and_then(serde_json::Value::as_str) else {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-agent-document-invalid", Some(service), Some(action), None);
    };
    if document != expected_document {
        return agent_service_refusal(StatusCode::BAD_REQUEST, "caduceus-agent-target-mismatch", Some(service), Some(action), None);
    }
    let portals = match read_portals_config().await {
        Ok(config) => config.portals,
        Err(signal) => return agent_service_refusal(StatusCode::FORBIDDEN, &signal, Some(service), Some(action), None),
    };
    if !portal_service_is_allowlisted(service, &portals) {
        return agent_service_refusal(
            StatusCode::FORBIDDEN,
            "portal-service-not-allowlisted",
            Some(service),
            Some(action),
            None,
        );
    }
    if !agent_service_peer_allowed(connect_info) {
        return agent_service_refusal(
            StatusCode::TOO_MANY_REQUESTS,
            "coronatio-exousia-agent-rate-limited",
            Some(service),
            Some(action),
            None,
        );
    }

    // Own the scoped attendance until invalidation even if the HTTP caller leaves.
    let (service, action, document) = (service.to_owned(), action.to_owned(), document.to_owned());
    let scope = load_trace::current();
    let work = async move {
        let access = crate::bands::caduceus_access::CaduceusAccessClient::default();
        let opened = access.attendance_open_raw_envelope(&body).await;
        let Some(attendance) = opened.proof else {
            return agent_service_refusal(
                attendance_failure_status(&opened),
                &opened.receipt.code,
                Some(&service),
                Some(&action),
                Some(agent_receipt_from_attendance(&opened)),
            );
        };
        let action_path = format!("/api/v1/appliance/service/{service}/{action}");
        let action_readback = caduceus_http_json_with_attendance_and_document(
            "POST",
            &action_path,
            serde_json::json!({}),
            Some(&attendance),
            Some(&document),
        ).await;
        // This is deliberately unconditional: action refusal is not permission to
        // retain the scoped attendance opened for the sibling agent lane.
        let invalidation = access.attendance_invalidate(&attendance, &document).await;
        crate::bands::caduceus_access::bust_attendance_projection(&attendance, &document, "attendance-invalidated");
        agent_service_response(&service, &action, action_readback, invalidation)
    };
    tokio::spawn(async move {
        match scope {
            Some(scope) => load_trace::in_scope(scope, work).await,
            None => work.await,
        }
    }).await.unwrap_or_else(|_| agent_service_refusal(
        StatusCode::SERVICE_UNAVAILABLE, "caduceus-agent-task-failed", None, None, None,
    ))
}

const AGENT_SERVICE_DOCUMENT_PREFIX: &str = "/api/v1/appliance/service/{service}/";

fn agent_service_document(action: &str) -> String {
    format!("{AGENT_SERVICE_DOCUMENT_PREFIX}{action}")
}

fn agent_receipt_from_attendance(call: &crate::bands::caduceus_access::AttendanceCall) -> serde_json::Value {
    serde_json::json!({
        "redacted": true,
        "ok": call.receipt.ok,
        "status": call.receipt.status,
        "firstMissingSignal": safe_access_code(&call.receipt.code),
    })
}

fn agent_service_refusal(
    status: StatusCode,
    signal: &str,
    service: Option<&str>,
    action: Option<&str>,
    receipt: Option<serde_json::Value>,
) -> Response {
    let mut body = serde_json::json!({
        "schema": "coronatio.exousia.agent.service.v1",
        "ok": false,
        "success": false,
        "active": false,
        "firstMissingSignal": safe_access_code(signal),
    });
    if let Some(service) = service { body["service"] = serde_json::Value::String(service.to_string()); }
    if let Some(action) = action { body["action"] = serde_json::Value::String(action.to_string()); }
    if let Some(receipt) = receipt { body["receipt"] = receipt; }
    (status, Json(body)).into_response()
}

fn redacted_agent_service_receipt(readback: &CaduceusHttpReadback) -> serde_json::Value {
    let body = &readback.body;
    serde_json::json!({
        "redacted": true,
        "ok": readback.ok,
        "status": readback.status,
        "active": body.get("active").and_then(serde_json::Value::as_bool).unwrap_or(false),
        "firstMissingSignal": safe_access_code(&readback.first_missing_signal),
    })
}

fn agent_service_response(
    service: &str,
    action: &str,
    action_readback: CaduceusHttpReadback,
    invalidation: crate::bands::caduceus_access::AttendanceCall,
) -> Response {
    let mut success = action_readback.ok;
    let mut signal = if action_readback.ok { "none".to_string() } else { safe_access_code(&action_readback.first_missing_signal) };
    if success && !invalidation.receipt.ok {
        success = false;
        signal = "caduceus-attendance-invalidate-failed".to_string();
    }
    let status = if success {
        StatusCode::OK
    } else if !invalidation.receipt.ok && signal == "caduceus-attendance-invalidate-failed" {
        attendance_failure_status(&invalidation)
    } else if action_readback.status >= 400 && action_readback.status <= 599 {
        StatusCode::from_u16(action_readback.status).unwrap_or(StatusCode::SERVICE_UNAVAILABLE)
    } else {
        mutation_response_status(&action_readback)
    };
    let body = serde_json::json!({
        "schema": "coronatio.exousia.agent.service.v1",
        "ok": success,
        "success": success,
        "service": service,
        "action": action,
        "active": action_readback.body.get("active").and_then(serde_json::Value::as_bool).unwrap_or(false),
        "firstMissingSignal": signal,
        "receipt": redacted_agent_service_receipt(&action_readback),
    });
    (status, Json(body)).into_response()
}

pub(crate) async fn caduceus_agent_posture_route() -> Response {
    let readback = caduceus_http("POST", "/api/v1/appliance/exousia-attendance/read-exousia-posture-bound-or-unbound").await;
    let source = &readback.body;
    let mut body = serde_json::json!({
        "schema": "coronatio.exousia.agent.posture.v1",
        "ok": readback.ok,
        "firstMissingSignal": safe_access_code(&readback.first_missing_signal),
    });
    for field in ["bound", "storedVerifierPresent", "currentPresent", "epochMatches"] {
        if let Some(value) = source.get(field).and_then(serde_json::Value::as_bool) {
            body[field] = serde_json::Value::Bool(value);
        }
    }
    for field in ["posture"] {
        if let Some(value) = source.get(field).and_then(serde_json::Value::as_str) {
            body[field] = serde_json::Value::String(value.to_string());
        }
    }
    let status = if readback.status == 0 {
        StatusCode::SERVICE_UNAVAILABLE
    } else {
        StatusCode::from_u16(readback.status).unwrap_or(StatusCode::BAD_GATEWAY)
    };
    (status, Json(body)).into_response()
}
