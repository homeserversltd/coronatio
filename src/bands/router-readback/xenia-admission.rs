use std::sync::Arc;
use crate::bands::xenia_discovery::XeniaStatusService;
use crate::bands::caduceus_access::AttendanceCacheService;
use axum::extract::State;
use crate::bands::contracts::AppState;
use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::{Path, Query};
use axum::http::{header, HeaderValue, Method, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use maud::{html, PreEscaped};

use crate::bands::{iris, xenia_discovery};
use crate::bands::caduceus::caduceus_hyalos_reflect_best_effort;
use crate::bands::contracts::CoronatioTabContract;
use crate::bands::crown_law::{
    load_iris_facts_sync,
    native_crown_panes,
    render_stats_elements_fragment,
};
use crate::bands::surfaces::{linker_fragment_route, LinkerQuery};
use crate::bands::iris::{RenderState, Session};
use crate::bands::routes::{
    appliance_cartridge,
    ApplianceCartridge,
    build_tab_contracts,
    registry_config_value,
    safe_cartridge_url,
};
use crate::bands::shell::{
    admin_pane_body,
    backblaze_pane_body,
    CROWN_CONTENT_SECURITY_POLICY,
    devices_pane_body,
    is_safe_tab_id,
    linker_pane_body,
    portals_pane_body,
    stats_pane_body,
    upload_pane_body,
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};
use super::session_projection_from_headers;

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
    // The lint above requires UTF-8, and the markup-byte check prevents
    // closing the raw-text style element from within the sheet.
    let css = std::str::from_utf8(&css_bytes).expect("linted guest CSS is UTF-8");
    let style = html! { style data-xenia-style=(&tab.id) { (PreEscaped(css)) } }.into_string();
    let Some(total_len) = style.len().checked_add(fragment_bytes.len()) else {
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
    styled_fragment.extend_from_slice(style.as_bytes());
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

fn cartridge_iframe_viewport(id: &str, src: &str, title: &str) -> String {
    html! {
        div class="cartridge-viewport" data-cartridge-id=(id) {
            iframe src=(src) title=(title) sandbox="allow-scripts allow-same-origin allow-forms"
                referrerpolicy="same-origin" {}
        }
    }
    .into_string()
}

fn xenia_static_admission(tab: &CoronatioTabContract, static_dir: &str, client_class: &str) -> Response {
    match client_class {
        "fragment" => Html(html! {
            div class="cartridge-viewport" data-cartridge-id=(&tab.id)
                hx-get=(xenia_static_url(&tab.id, static_dir, "fragment"))
                hx-trigger="load" hx-swap="innerHTML" {}
        }.into_string()).into_response(),
        "iframe" => Html(cartridge_iframe_viewport(
            &tab.id, &xenia_static_url(&tab.id, static_dir, ""), &tab.display_name,
        )).into_response(),
        _ => xenia_visible_recovery(&tab.id, "client-class", "The guest presentation class is not renderable."),
    }
}

async fn paired_xenos(xenia_status: &XeniaStatusService, tab_id: &str) -> Option<CoronatioTabContract> {
    let value = registry_config_value().await;
    let status = xenia_status.status(true).await;
    build_tab_contracts(&value, &status).await.into_iter()
        .find(|tab| tab.id == tab_id && tab.xenia_entry.is_some())
}

async fn admit_xenos(tab: CoronatioTabContract) -> Response {
    let kind = xenia_kind(&tab).unwrap_or_default();
    let client_class = xenia_client_class(&tab).unwrap_or_else(|| "fragment".to_string());
    match kind.as_str() {
        "iframe" => match (client_class.as_str(), xenia_row_url(&tab.id).await) {
            ("iframe", Some(url)) => Html(cartridge_iframe_viewport(
                &tab.id, &url, &tab.display_name,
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
                "iframe" => Html(cartridge_iframe_viewport(
                    &tab.id, &format!("/api/tabs/{}/", tab.id), &tab.display_name,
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

pub(crate) async fn admin_admission_refusal(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap) -> Option<Response> {
    if session_projection_from_headers(attendance_cache, headers).await != Session::Guest { return None; }
    Some(if crate::bands::caduceus_access::attendance_from_headers(headers).is_some() {
        expired_attendance_fragment_response()
    } else {
        StatusCode::NOT_FOUND.into_response()
    })
}

pub(crate) async fn admit_tab_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Path(tab_id): Path<String>) -> impl IntoResponse {
    let session = session_projection_from_headers(&state.attendance_cache, &headers).await;
    let mut response = if !is_safe_tab_id(&tab_id) {
        fragment_fault(StatusCode::BAD_REQUEST, &tab_id, CartridgeFaultKind::UpstreamError)
    } else if tab_id == "linker" {
        let facts = load_iris_facts_sync(&state.xenia_status).await;
        let visible = iris::plan(&facts, session).tabs.into_iter().any(|grant| grant.tab_id == tab_id && grant.state != RenderState::Absent);
        if visible { linker_fragment_route(State(state.clone()), headers.clone(), Query(LinkerQuery::default())).await }
        else { hidden_admission_response(&headers, session, &tab_id) }
    } else if let Some(cartridge) = appliance_cartridge(&tab_id).await {
        let facts = load_iris_facts_sync(&state.xenia_status).await;
        let visible = iris::plan(&facts, session).tabs.into_iter().any(|grant| grant.tab_id == tab_id && grant.state != RenderState::Absent);
        if !visible { hidden_admission_response(&headers, session, &tab_id) }
        else { Html(render_cartridge_iframe_fragment(&cartridge)).into_response() }
    } else if let Some(pane) = native_crown_panes().into_iter().find(|pane| pane.id == tab_id) {
        let facts = load_iris_facts_sync(&state.xenia_status).await;
        let visible = iris::plan(&facts, session).tabs.into_iter().any(|grant| grant.tab_id == pane.id && grant.state != RenderState::Absent);
        if visible { Html(render_og_pane_fragment(&state.xenia_status, &tab_id, session).await).into_response() }
        else { hidden_admission_response(&headers, session, &tab_id) }
    } else if let Some(xenos) = paired_xenos(&state.xenia_status, &tab_id).await {
        let facts = load_iris_facts_sync(&state.xenia_status).await;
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

async fn xenia_proxy_response(state: &AppState, tab_id: String, path: String, method: Method, uri: Uri, headers: axum::http::HeaderMap, body: Body) -> Response {
    if !is_safe_tab_id(&tab_id) {
        return fragment_fault(StatusCode::BAD_REQUEST, &tab_id, CartridgeFaultKind::UpstreamError);
    }
    if let Err(signal) = xenia_discovery::validate_proxy_path(&path) {
        return xenia_visible_recovery(&tab_id, signal, "The guest path is not valid for the crown proxy.");
    }
    let Some(tab) = paired_xenos(&state.xenia_status, &tab_id).await else {
        return fragment_fault(StatusCode::NOT_FOUND, &tab_id, CartridgeFaultKind::TabNotFound);
    };
    let session = session_projection_from_headers(&state.attendance_cache, &headers).await;
    let facts = load_iris_facts_sync(&state.xenia_status).await;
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

pub(crate) async fn xenia_proxy_default_route(State(state): State<AppState>, Path(tab_id): Path<String>, method: Method, uri: Uri, headers: axum::http::HeaderMap, body: Body) -> Response {
    let path = paired_xenos(&state.xenia_status, &tab_id).await
        .and_then(|tab| xenia_text(&tab, "fragment_path").or_else(|| xenia_text(&tab, "fragmentPath")))
        .unwrap_or_else(|| "/fragment".to_string());
    xenia_proxy_response(&state, tab_id, path, method, uri, headers, body).await
}

pub(crate) async fn xenia_proxy_root_route(State(state): State<AppState>, Path(tab_id): Path<String>, method: Method, uri: Uri, headers: axum::http::HeaderMap, body: Body) -> Response {
    xenia_proxy_response(&state, tab_id, "/".to_string(), method, uri, headers, body).await
}

pub(crate) async fn xenia_proxy_path_route(State(state): State<AppState>, Path((tab_id, _path)): Path<(String, String)>, method: Method, uri: Uri, headers: axum::http::HeaderMap, body: Body) -> Response {
    let prefix = format!("/api/tabs/{tab_id}");
    let path = uri
        .path()
        .strip_prefix(&prefix)
        .filter(|suffix| suffix.starts_with('/'))
        .unwrap_or("")
        .to_string();
    xenia_proxy_response(&state, tab_id, path, method, uri, headers, body).await
}

pub(crate) fn render_cartridge_pane_hosts(cartridges: &[ApplianceCartridge]) -> String {
    html! {
        @for cartridge in cartridges {
            section class="pane" id=(format!("pane-{}", cartridge.id))
                data-pane-panel=(&cartridge.id) data-view-panel=(&cartridge.id)
                role="tabpanel" aria-label=(&cartridge.title) {}
        }
    }
    .into_string()
}

fn render_cartridge_iframe_fragment(cartridge: &ApplianceCartridge) -> String {
    cartridge_iframe_viewport(&cartridge.id, &cartridge.url, &cartridge.title)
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
    if xenia_discovery::content_kind(response.headers()) != Some("stream") {
        response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    response.headers_mut().insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    response
}

fn tab_not_found_fault(tab_id: &str) -> String {
    html! {
        div hidden data-cartridge-fault="true" data-cartridge-fault-kind="tab-not-found"
            data-tab-id=(tab_id) {}
    }
    .into_string()
}

async fn render_og_pane_fragment(xenia_status: &XeniaStatusService, tab_id: &str, session: Session) -> String {
    let Some(pane) = native_crown_panes().into_iter().find(|pane| pane.id == tab_id) else {
        record_cartridge_fault(tab_id, CartridgeFaultKind::TabNotFound);
        return tab_not_found_fault(tab_id);
    };
    if pane.admin_only && session != Session::Admin {
        record_cartridge_fault(tab_id, CartridgeFaultKind::TabNotFound);
        return tab_not_found_fault(tab_id);
    }
    // Keep the legacy admission fragment payloads while sharing the owning pane bodies.
    match tab_id {
        "admin" => admin_pane_body().to_owned(),
        "portals" => format!("\n{}      ", portals_pane_body()).replace(
            r#"data-portals-fragment="/api/portals/elements""#,
            r#"data-portals-fragment="/api/portals/elements" hx-get="/api/portals/elements" hx-trigger="portals-admitted" hx-target="this" hx-swap="innerHTML" hx-request='{"timeout":8000}'"#,
        ),
        "upload" => format!("\n{}      ", upload_pane_body(Session::Admin)),
        "stats" => format!("\n{}      ", stats_pane_body(&render_stats_elements_fragment(xenia_status, session).await)),
        "backblaze" => backblaze_pane_body().to_owned(),
        "linker" => linker_pane_body().to_owned(),
        "devices" => devices_pane_body(),
        _ => {
            record_cartridge_fault(tab_id, CartridgeFaultKind::TabNotFound);
            tab_not_found_fault(tab_id)
        }
    }
}
