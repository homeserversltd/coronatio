use std::sync::Arc;
use crate::bands::caduceus_access::AttendanceCacheService;
use axum::extract::State;
use crate::bands::contracts::AppState;
use axum::{Form as UrlForm, Json};
use axum::extract::{Path, Request, rejection::FormRejection};
use axum::http::{HeaderMap, StatusCode, Uri, header};
use axum::middleware::Next;
use axum::response::{Html, IntoResponse, Response};
use maud::{Markup, Render, html};
use serde_json::{Value, json};
use xenia_kit::composite::{Choice, ChoiceOption, PaneFrame, PaneTone, StatTile, StatTileToggle, UtilityRow, UtilityRows};
use xenia_kit::fragment::DataSeat;
use xenia_kit::ux::{Button, ButtonTone, Form, Hx, Input, Size, Swap, Toast, ToastKind, Toggle};
use crate::bands::caduceus::{caduceus_http_json, CaduceusHttpReadback};
use crate::bands::mutation_authority::{
    caduceus_actuate_json, caduceus_actuate_json_with_timeout, caduceus_actuate_with_timeout,
    mutation_authority, mutation_context_refusal, mutation_refusal_readback,
    mutation_response_status, MutationRefusal, translation_debt_readback,
};
use super::OptionalJson;

const RESOLVER_STATUS: &str = "/api/v1/network/unbound-resolver/status-the-unbound-resolver-upstreams-dot-adblock-and-unit-state";

#[derive(serde::Deserialize)]
pub(super) struct DnsRecordInput {
    name: String,
    address: String,
}

fn dns_refusal(path: &str, readback: CaduceusHttpReadback) -> Response {
    let status = if readback.status > 0 {
        StatusCode::from_u16(readback.status).ok()
    } else {
        None
    }
    .unwrap_or_else(|| mutation_response_status(&readback));
    (
        status,
        Json(serde_json::json!({
            "schema": "coronatio.unbound.refusal.v1",
            "ok": false,
            "success": false,
            "accepted": false,
            "path": path,
            "error": readback.first_missing_signal,
            "firstMissingSignal": readback.first_missing_signal,
        })),
    )
        .into_response()
}

fn dns_is_local_mutation_refusal(readback: &CaduceusHttpReadback) -> bool {
    !readback.ok && readback.body == serde_json::json!({"error": "caduceus-mutation-refused"})
}

fn dns_response(path: &str, readback: CaduceusHttpReadback) -> Response {
    if dns_is_local_mutation_refusal(&readback) {
        return dns_refusal(path, readback);
    }
    if readback.status > 0 {
        if let Ok(status) = StatusCode::from_u16(readback.status) {
            return (status, Json(readback.body)).into_response();
        }
    }
    dns_refusal(path, readback)
}

async fn dns_intent(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap, path: &str, intent: serde_json::Value) -> Response {
    if let Some(refusal) = mutation_context_refusal(headers) {
        return dns_refusal(path, mutation_refusal_readback("/api/v1/network/unbound-dns-drop-in/set-the-unbound-drop-in-file-by-its-target-and-its-drop-in-text", refusal));
    }
    let readback = caduceus_actuate_json(
        &mutation_authority(attendance_cache),
        headers,
        "/api/v1/network/unbound-dns-drop-in/set-the-unbound-drop-in-file-by-its-target-and-its-drop-in-text",
        intent,
    ).await;
    dns_response(path, readback)
}

pub(super) async fn dns_caduceus_read_route(uri: axum::http::Uri) -> Response {
    let path = uri.path();
    let readback = match path {
        "/api/v1/network/dns/read" => caduceus_http_json(
            "POST",
            "/api/v1/network/unbound-dns-records/list-every-local-dns-record-with-where-it-is-declared",
            json!({}),
            None,
        ).await,
        "/api/v1/network/dns/resolver/status" => read_resolver().await,
        _ => translation_debt_readback("GET", path, Some(path), None),
    };
    dns_response(path, readback)
}

async fn read_resolver() -> CaduceusHttpReadback {
    caduceus_http_json("POST", RESOLVER_STATUS, json!({}), None).await
}

const DNS_BLOCKLIST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(300);

pub(super) async fn dns_caduceus_mutation_route(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    uri: axum::http::Uri,
    OptionalJson(payload): OptionalJson<serde_json::Value>,
) -> Response {
    let path = uri.path();
    if let Some(refusal) = mutation_context_refusal(&headers) {
        return dns_refusal(path, mutation_refusal_readback("/api/v1/network/unbound-dns-drop-in/set-the-unbound-drop-in-file-by-its-target-and-its-drop-in-text", refusal));
    }
    let body = payload.map(|Json(value)| value).unwrap_or_else(|| json!({}));
    dns_response(path, dns_mutation(&state.attendance_cache, &headers, path, body).await)
}

async fn dns_mutation(attendance_cache: &Arc<AttendanceCacheService>, headers: &HeaderMap, path: &str, mut body: Value) -> CaduceusHttpReadback {
    let timeout = match path {
        "/api/v1/network/identity/device/add" => Some(std::time::Duration::from_secs(95)),
        "/api/v1/network/dns/device-name/create" | "/api/v1/network/dns/device-name/remove" | "/api/v1/network/identity/device/plan" => Some(std::time::Duration::from_secs(30)),
        "/api/v1/network/dns/blocklist/update" | "/api/v1/network/dns/blocklist/source/add" | "/api/v1/network/dns/blocklist/source/remove" => Some(DNS_BLOCKLIST_TIMEOUT),
        _ => None,
    };
    let target = match path {
        "/api/v1/network/dns/device-name/create" => "/api/v1/network/unbound-dns-device-name/add-one-device-name-by-its-hostname-and-ip",
        "/api/v1/network/dns/device-name/remove" => "/api/v1/network/unbound-dns-device-name/remove-one-device-name-by-its-hostname-and-ip",
        "/api/v1/network/identity/device/plan" => "/api/v1/network/lan-device-identity/verify-whether-a-device-identity-would-take-by-its-mac-hostname-and-ip-without-writing",
        "/api/v1/network/identity/device/add" => "/api/v1/network/lan-device-identity/add-one-device-identity-with-its-reservation-and-dns-name-by-its-mac-hostname-and-ip-or-auto-ip",
        "/api/v1/network/dns/blocklist/update" => "/api/v1/network/unbound-dns-blocklist/converge-the-unbound-blocklist-from-its-declared-sources-now",
        "/api/v1/network/dns/blocklist/source/add" => "/api/v1/network/unbound-dns-blocklist/add-one-blocklist-source-by-its-url",
        "/api/v1/network/dns/blocklist/source/remove" => "/api/v1/network/unbound-dns-blocklist/remove-one-blocklist-source-by-its-url",
        "/api/v1/network/dns/upstream" => "/api/v1/network/unbound-resolver/set-the-unbound-upstream-resolvers-by-preset-or-custom-list-and-dns-over-tls",
        "/api/v1/network/dns/adblock" => {
            let target = match body.get("enabled").and_then(serde_json::Value::as_bool) {
                Some(true) => "/api/v1/network/unbound-resolver/set-the-unbound-adblock-blocklist-include-on",
                Some(false) => "/api/v1/network/unbound-resolver/set-the-unbound-adblock-blocklist-include-off",
                None => return mutation_refusal_readback(path, MutationRefusal {
                    code: "resolver-adblock-enabled-invalid".to_string(),
                    status: 400,
                }),
            };
            body = serde_json::json!({});
            target
        }
        _ => path,
    };
    if let Some(timeout) = timeout {
        if target == "/api/v1/network/unbound-dns-blocklist/converge-the-unbound-blocklist-from-its-declared-sources-now" {
            caduceus_actuate_with_timeout(&mutation_authority(attendance_cache), headers, target, timeout).await
        } else {
            caduceus_actuate_json_with_timeout(&mutation_authority(attendance_cache), headers, target, body, timeout).await
        }
    } else {
        caduceus_actuate_json(&mutation_authority(attendance_cache), headers, target, body).await
    }
}

pub(super) async fn dns_records_get_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    dns_intent(&state.attendance_cache, &headers, "/api/dns/records", serde_json::json!({"action": "status"})).await
}

pub(super) async fn dns_records_status_post_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    dns_intent(
        &state.attendance_cache,
        &headers,
        "/api/dns/records/status",
        serde_json::json!({"action": "status"}),
    ).await
}

pub(super) async fn dns_records_post_route(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    OptionalJson(payload): OptionalJson<DnsRecordInput>,
) -> Response {
    let Some(Json(record)) = payload else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"ok": false, "error": "dns-record-required", "firstMissingSignal": "dns-record-required"})),
        ).into_response();
    };
    dns_intent(&state.attendance_cache, &headers, "/api/dns/records", serde_json::json!({
        "action": "ensure-local-data", "name": record.name, "address": record.address
    })).await
}

pub(super) async fn dns_records_delete_route(State(state): State<AppState>, Path(name): Path<String>, headers: axum::http::HeaderMap) -> Response {
    dns_intent(&state.attendance_cache, &headers, &format!("/api/dns/records/{name}"), serde_json::json!({"action": "remove", "name": name})).await
}

pub(crate) async fn devices_dns_gate(State(state): State<AppState>, request: Request, next: Next) -> Response {
    use crate::bands::iris::Session;
    use crate::bands::router_readback::{expired_attendance_fragment_response, session_from_headers};

    if session_from_headers(&state.attendance_cache, request.headers()).await != Session::Admin {
        return expired_attendance_fragment_response();
    }
    next.run(request).await
}

const AD_BLOCKING: &str = "/admit/devices/ad-blocking";
const RESOLVER: &str = "/admit/devices/resolver";
const DNS_BUSY_CONTROLS: &str = "[data-tab-scope=devices-views] [data-dns-control]:enabled";

#[derive(Clone, Copy)]
enum DnsView {
    AdBlocking,
    Resolver,
}

impl DnsView {
    fn slot(self) -> &'static str {
        match self {
            Self::AdBlocking => "#devices-ad-blocking",
            Self::Resolver => "#devices-resolver",
        }
    }
}

pub(crate) async fn devices_dns_get(uri: Uri) -> Response {
    let view = match uri.path() {
        AD_BLOCKING => DnsView::AdBlocking,
        RESOLVER => DnsView::Resolver,
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    devices_dns_fragment(view, "", None).await
}

#[derive(serde::Deserialize)]
pub(crate) struct DnsSettingsForm {
    enabled: Option<bool>,
    url: Option<String>,
    provider: Option<String>,
    first: Option<String>,
    second: Option<String>,
    dot: Option<String>,
}

#[derive(Clone, Copy)]
enum DnsAction { Toggle, Update, Add, Remove, Save }

impl DnsAction {
    fn view(self) -> DnsView {
        if matches!(self, Self::Save) { DnsView::Resolver } else { DnsView::AdBlocking }
    }

    fn path(self) -> &'static str {
        match self {
            Self::Toggle => "/admit/devices/ad-blocking/toggle",
            Self::Update => "/admit/devices/ad-blocking/update",
            Self::Add => "/admit/devices/ad-blocking/source-add",
            Self::Remove => "/admit/devices/ad-blocking/source-remove",
            Self::Save => "/admit/devices/resolver/save",
        }
    }

    fn intent(self, form: DnsSettingsForm) -> Result<(&'static str, Value), &'static str> {
        Ok(match self {
            Self::Toggle => ("/api/v1/network/dns/adblock", json!({"enabled": form.enabled.ok_or("Choose whether ad blocking is on or off.")?})),
            Self::Update => ("/api/v1/network/dns/blocklist/update", json!({})),
            Self::Add | Self::Remove => {
                let address = form.url.as_deref().unwrap_or_default().trim();
                if address.is_empty() { return Err("Enter a blocklist URL."); }
                if matches!(self, Self::Add) {
                    let url = url::Url::parse(address).map_err(|_| "Enter a valid HTTPS URL.")?;
                    if url.scheme() != "https" || url.host().is_none() || !address.get(..8).is_some_and(|prefix| prefix.eq_ignore_ascii_case("https://")) {
                        return Err("Enter a valid HTTPS URL.");
                    }
                    if !url.username().is_empty() || url.password().is_some() {
                        return Err("Use a URL without a username or password.");
                    }
                }
                let path = if matches!(self, Self::Add) { "/api/v1/network/dns/blocklist/source/add" } else { "/api/v1/network/dns/blocklist/source/remove" };
                (path, json!({"url": address}))
            }
            Self::Save => {
                let dot = match form.dot.as_deref() {
                    None => false,
                    Some("on") => true,
                    Some(_) => return Err("Choose whether encrypted DNS is on or off."),
                };
                let body = match form.provider.as_deref() {
                    Some("custom") => {
                        let addresses = normalize_upstreams([form.first.as_deref().unwrap_or_default(), form.second.as_deref().unwrap_or_default()].into_iter().flat_map(|field| field.split(',')));
                        if addresses.is_empty() { return Err("Enter at least one upstream address."); }
                        if addresses.len() > 8 { return Err("Enter at most eight resolver addresses."); }
                        json!({"preset": null, "custom": addresses, "dot": dot})
                    }
                    Some(preset) if DNS_PROVIDERS.iter().any(|(id, ..)| *id == preset) => json!({"preset": preset, "custom": null, "dot": dot}),
                    _ => return Err("Choose an upstream resolver."),
                };
                ("/api/v1/network/dns/upstream", body)
            }
        })
    }

    fn feedback(self, body: &Value, readback: &CaduceusHttpReadback) -> (ToastKind, &'static str) {
        let receipt = receipt_nodes(&readback.body, 0);
        let outcome = receipt.iter().find_map(|node| node.get("outcome").and_then(Value::as_str));
        if readback.ok && matches!(self, Self::Add | Self::Remove | Self::Update) && outcome == Some("held") {
            return (ToastKind::Info, "Kept the last working blocklist because a source could not be reached.");
        }
        if !readback.ok || matches!(outcome, Some("failed" | "refused")) || receipt.iter().any(|node| {
            ["ok", "success", "accepted", "converged"].iter().any(|key| node.get(key).and_then(Value::as_bool) == Some(false))
        }) || !receipt.iter().any(|node| {
            ["ok", "success", "accepted"].iter().any(|key| node.get(key).and_then(Value::as_bool) == Some(true))
        }) {
            return (ToastKind::Error, "Could not confirm the DNS change. Check the current settings below before trying again.");
        }
        match self {
            Self::Toggle if body["enabled"] == true => (ToastKind::Success, "Ad blocking enabled."),
            Self::Toggle => (ToastKind::Success, "Ad blocking disabled."),
            Self::Update if outcome == Some("unchanged") => (ToastKind::Info, "The blocklist is already current."),
            Self::Update if outcome == Some("applied") => (ToastKind::Success, "Blocklist updated."),
            Self::Update => (ToastKind::Info, "Blocklist update accepted."),
            Self::Add | Self::Remove => (ToastKind::Success, "Blocklist source change accepted."),
            Self::Save => (ToastKind::Success, "Resolver settings saved."),
        }
    }
}

pub(crate) async fn devices_dns_post(State(state): State<AppState>, headers: HeaderMap, uri: Uri, form: Result<UrlForm<DnsSettingsForm>, FormRejection>) -> Response {
    let Some(action) = [DnsAction::Toggle, DnsAction::Update, DnsAction::Add, DnsAction::Remove, DnsAction::Save]
        .into_iter().find(|action| action.path() == uri.path()) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let intent = form.map_err(|_| "The DNS form could not be read. Try again.").and_then(|UrlForm(form)| action.intent(form));
    let (kind, feedback) = match intent {
        Err(message) => (ToastKind::Error, message),
        Ok((path, body)) => {
            let readback = dns_mutation(&state.attendance_cache, &headers, path, body.clone()).await;
            if readback.status == 401 {
                return crate::bands::router_readback::expired_attendance_fragment_response();
            }
            if readback.status == 403 {
                return (StatusCode::FORBIDDEN, [(header::CACHE_CONTROL, "no-store")]).into_response();
            }
            action.feedback(&body, &readback)
        }
    };
    devices_dns_fragment(action.view(), feedback, Some((kind, feedback))).await
}

fn receipt_nodes(value: &Value, depth: u8) -> Vec<&Value> {
    if depth > 6 { return vec![]; }
    match value {
        Value::Object(map) => std::iter::once(value).chain(
            ["payload", "result", "data", "receipt", "readback", "caduceus"].into_iter()
                .filter_map(|key| map.get(key)).flat_map(|node| receipt_nodes(node, depth + 1))
        ).collect(),
        Value::Array(items) => items.iter().flat_map(|node| receipt_nodes(node, depth + 1)).collect(),
        _ => vec![],
    }
}

async fn devices_dns_fragment(view: DnsView, feedback: &str, toast: Option<(ToastKind, &str)>) -> Response {
    let readback = read_resolver().await;
    let nodes = receipt_nodes(&readback.body, 0);
    let status = (readback.ok && readback.body["ok"] == true).then(|| {
        nodes.into_iter().find(|node| ["adblockEnabled", "blocklistSources", "upstreams", "dnsOverTls", "unboundActive", "blocklistDomainCount", "blocklistLastUpdate"]
            .iter().any(|key| node.get(key).is_some()))
    }).flatten();
    let (tone, body) = match view {
        DnsView::AdBlocking => (PaneTone::Success, ad_blocking_fragment(status, feedback)),
        DnsView::Resolver => (PaneTone::Accent, resolver_fragment(status, feedback)),
    };
    let body = PaneFrame { tone, body, ..Default::default() }.render().0;
    let body = match toast {
        Some((kind, message)) => maud::html! { (maud::PreEscaped(body)) (Toast::new(kind, message)) }.into_string(),
        None => body,
    };
    ([(header::CACHE_CONTROL, "no-store")], Html(body)).into_response()
}

fn seat(name: &str) -> DataSeat {
    DataSeat::new(name, None).expect("valid DNS seat")
}

fn explain_part(name: &str) -> DataSeat {
    DataSeat::new("data-explain-part", Some(name.into())).expect("valid DNS explanation seat")
}

fn dns_write_sync() -> DataSeat {
    // All writes share the Devices turn; a queued tab read can never overtake one.
    DataSeat::new("data-hx-sync", Some("closest [data-tab-scope=devices-views]:drop".into())).expect("valid HTMX seat")
}

fn dns_post(action: DnsAction) -> Hx {
    Hx {
        post: Some(action.path().into()), target: Some(action.view().slot().into()), swap: Some(Swap::InnerHtml),
        disabled_elt: Some(DNS_BUSY_CONTROLS.into()), ..Hx::default()
    }
}

fn dns_button(label: &str, tone: ButtonTone, button_type: bool) -> Button {
    Button { tone: Some(tone), size: Some(Size::Small), button_type, seats: vec![seat("data-dns-control")], ..Button::new(label) }
}

const BLOCKLIST_PRESETS: [(&str, &str, &str); 3] = [
    ("StevenBlack unified", "https://raw.githubusercontent.com/StevenBlack/hosts/master/hosts", "A long-running list of ad, tracking and malware sites. Safe default; rarely breaks anything."),
    ("HaGeZi Multi normal", "https://raw.githubusercontent.com/hagezi/dns-blocklists/main/wildcard/multi-onlydomains.txt", "Blocks ads, trackers, telemetry and scam sites without breaking common sites."),
    ("OISD big", "https://big.oisd.nl/domainswild2", "A large combined list. Blocks the most; may occasionally block a site you want."),
];

fn ad_blocking_fragment(status: Option<&Value>, feedback: &str) -> Markup {
    let enabled = status.and_then(|node| node["adblockEnabled"].as_bool());
    let sources = status.and_then(|node| node["blocklistSources"].as_array()).map(|rows| {
        rows.iter().filter_map(|row| row["url"].as_str()).collect::<Vec<_>>()
    });
    let count = status.and_then(|node| node["blocklistDomainCount"].as_u64());
    let updated = match status.and_then(|node| node.get("blocklistLastUpdate")) {
        Some(Value::Null) => "never updated".into(),
        Some(value) if value.as_u64().is_some() => {
            let elapsed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs()
                .saturating_sub(value.as_u64().unwrap_or_default());
            match elapsed / 86400 {
                0 => "updated within the last day".into(),
                1 => "updated 1 day ago".into(),
                days => format!("updated {days} days ago"),
            }
        }
        _ => "last update unavailable".into(),
    };
    let summary = format!("{} · {updated}", count.map_or_else(|| "Blocked domain count unavailable".into(), |n| format!("{n} domains blocked")));
    let toggle = Form {
        method_post: true,
        seats: vec![dns_write_sync()],
        hx: Hx { trigger: Some("change queue:none".into()), vals: enabled.map(|on| json!({"enabled": !on}).to_string()), ..dns_post(DnsAction::Toggle) },
        body: StatTile {
            seats: xenia_kit::composite::StatTileSeats { tile: vec![explain_part("adblock-switch")], ..Default::default() },
            toggle: enabled.map(|checked| StatTileToggle { aria_label: "Ad blocking".into(), checked, seats: vec![seat("data-dns-control"), seat("data-dns-adblock")], ..Default::default() }),
            ..StatTile::new("Ad blocking", match enabled { Some(true) => "On", Some(false) => "Off", None => "Unavailable" })
        }.render(), ..Form::default()
    };
    html! {
        section class="dns-group dns-adblock-section" {
            (toggle)
            div class="dns-help-text" {
                (xenia_kit::explain_line!("Ad blocking lists", "Each list below is a catalog of sites to refuse, refreshed with each update.", Put, "Add more for stronger blocking, or remove one if a site you need stops working."))
            }
            div class="dns-detail-line" {
                span data-dns-blocklist-status { (summary) }
                (Button { hx: dns_post(DnsAction::Update), disabled: sources.is_none(), seats: vec![seat("data-dns-control"), dns_write_sync(), explain_part("update-lists")], ..dns_button("Update now", ButtonTone::Secondary, true) })
            }
            @if let Some(sources) = sources {
                div class="dns-blocklist-sources" data-explain-part="blocklists" {
                    @if sources.is_empty() { p { "No blocklist sources are configured." } }
                    (UtilityRows { label: "Blocklist sources".into(), rows: sources.iter().map(|&address| {
                        let preset = BLOCKLIST_PRESETS.iter().find(|(_, url, _)| *url == address);
                        let host = url::Url::parse(address).ok().and_then(|url| url.host_str().map(str::to_owned));
                        UtilityRow {
                            label: preset.map_or_else(|| format!("Custom list ({})", host.as_deref().unwrap_or(address)), |(name, ..)| (*name).into()),
                            state: address.into(), sub: preset.map(|(_, _, detail)| (*detail).into()),
                            actions: Some(Button { hx: Hx { vals: Some(json!({"url": address}).to_string()), ..dns_post(DnsAction::Remove) }, seats: vec![seat("data-dns-control"), dns_write_sync()], ..dns_button("Remove", ButtonTone::Danger, true) }.render()),
                            ..UtilityRow::default()
                        }
                    }).collect() }.render())
                }
                div class="dns-blocklist-presets" {
                    @for (name, address, detail) in BLOCKLIST_PRESETS {
                        @if !sources.contains(&address) {
                            (Button { title: Some(detail.into()), hx: Hx { vals: Some(json!({"url": address}).to_string()), ..dns_post(DnsAction::Add) }, seats: vec![seat("data-dns-control"), dns_write_sync()], ..dns_button(&format!("+ {name}"), ButtonTone::Secondary, true) })
                        }
                    }
                }
                (Form { method_post: true, class: Some("dns-blocklist-add".into()), hx: dns_post(DnsAction::Add), body: html! {
                    label for="dns-blocklist-url" { "Blocklist URL" }
                    (Input { id: Some("dns-blocklist-url".into()), name: Some("url".into()), kind: Some("url".into()), required: true,
                        placeholder: Some("https://example.com/blocklist.txt".into()), seats: vec![seat("data-dns-control")], ..Input::default() })
                    (dns_button("Add", ButtonTone::Secondary, false))
                }, seats: vec![dns_write_sync()], ..Form::default() })
            } @else { p { "Blocklist sources are unavailable. Reopen this view to check again." } }
            p data-dns-adblock-state data-devices-dns-status role="status" aria-live="polite" { (feedback) }
        }
    }
}

const DNS_PROVIDERS: [(&str, &str, [&str; 2]); 4] = [
    ("quad9", "Quad9", ["9.9.9.9", "149.112.112.112"]),
    ("cloudflare-family", "Family safe", ["1.1.1.3", "1.0.0.3"]),
    ("cloudflare", "Cloudflare", ["1.1.1.1", "1.0.0.1"]),
    ("google", "Google", ["8.8.8.8", "8.8.4.4"]),
];

fn provider_explanation(id: &str) -> Markup {
    match id {
        "quad9" => xenia_kit::explain_dot!("Quad9", "A nonprofit resolver that never records your home's address and checks that each answer is genuine.", Does, "It refuses known malware and phishing sites before they load, and it is the one we chose for you.").align_end().render(),
        "cloudflare-family" => xenia_kit::explain_dot!("Family safe", "Blocks adult sites as well as malware for every device in your home, with nothing to install on the kids' tablets.", Does, "It is run by Cloudflare.", Limit, "A device using its own secure DNS or a VPN can get around it.").align_end().render(),
        "cloudflare" => xenia_kit::explain_dot!("Cloudflare", "A very fast, privacy-minded resolver run by Cloudflare.", Limit, "It adds no protection: harmful sites answer like any other.").align_end().render(),
        "google" => xenia_kit::explain_dot!("Google", "A fast, reliable resolver run by Google.", Limit, "Google keeps short-term logs of lookups, and it adds no protection.").align_end().render(),
        _ => xenia_kit::explain_dot!("Custom", "Use any resolver you trust by typing its addresses.", Put, "Type the addresses, then press Save resolver.").align_end().render(),
    }
}

fn normalize_upstreams<'a>(items: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    let mut normalized = vec![];
    for item in items {
        let address = item.split(['@', '#']).next().unwrap_or_default().trim();
        if !address.is_empty() && !normalized.contains(&address) { normalized.push(address); }
    }
    normalized
}

fn resolver_fragment(status: Option<&Value>, feedback: &str) -> Markup {
    let dot = status.and_then(|node| node["dnsOverTls"].as_bool());
    let upstreams = status.and_then(|node| node["upstreams"].as_array())
        .map(|rows| normalize_upstreams(rows.iter().filter_map(Value::as_str)));
    let addresses = upstreams.as_deref().unwrap_or_default();
    let preset = DNS_PROVIDERS.iter().find(|(_, _, pair)| addresses.len() == pair.len() && pair.iter().all(|ip| addresses.contains(ip)));
    let disabled = dot.is_none() || upstreams.is_none();
    let mut choices = DNS_PROVIDERS.into_iter().map(|(id, title, pair)| ChoiceOption {
        value: id.into(), title: title.into(), line: pair.join(" · "), disabled,
        checked: preset.is_some_and(|(current, ..)| *current == id), input_seats: vec![seat("data-dns-control")], trailing: Some(provider_explanation(id)),
        ..ChoiceOption::default()
    }).collect::<Vec<_>>();
    choices.push(ChoiceOption { value: "custom".into(), title: "Custom…".into(), checked: upstreams.is_some() && preset.is_none(), disabled,
        input_seats: vec![seat("data-dns-control")], trailing: Some(provider_explanation("custom")), ..ChoiceOption::default() });
    let active = match status.and_then(|node| node["unboundActive"].as_bool()) { Some(true) => "running", Some(false) => "stopped", None => "unavailable" };
    let provider = preset.map_or(if upstreams.is_some() { "Custom" } else { "unavailable" }, |(_, title, _)| *title);
    let encryption = match dot { Some(true) => "on", Some(false) => "off", None => "unavailable" };
    let custom = if preset.is_none() { addresses } else { &[] };
    let address_input = |name: &str, label: &str, value: String| Input {
        name: Some(name.into()), label: Some(label.into()), value: Some(value), disabled,
        seats: vec![seat("data-dns-control")], ..Input::default()
    };
    let body = html! {
        div class="dns-label" data-explain-part="resolver-group" {
            h3 { "Resolver" }
            (xenia_kit::explain_dot!("Resolver", "When a device in your home asks for a website, your HomeServer looks up where it lives by asking a resolver on the internet.", Does, "We chose Quad9 for you; you can pick another here."))
        }
        div data-explain-part="resolver-choices" {
            (Choice { name: "provider".into(), label: "Resolver".into(), inline: true, options: choices, ..Default::default() })
        }
        div class="dns-custom-addresses" {
            (address_input("first", "First custom address", custom.first().copied().unwrap_or_default().into()))
            (address_input("second", "Additional custom addresses", custom.get(1..).unwrap_or_default().join(", ")))
        }
        div class="dns-encryption" {
            (xenia_kit::explain_dot!("Encrypted DNS", "Seals every lookup that leaves your home, so your internet company can't read what your home looks up.", Limit, "It does not hide which servers your devices connect to afterward."))
            (Toggle { label: Some("Encrypted DNS".into()), label_before: true, name: Some("dot".into()), value: Some("on".into()),
                size: Some(Size::Medium), checked: dot == Some(true), disabled, seats: vec![explain_part("encrypted-dns")], input_seats: vec![seat("data-dns-control"), seat("data-dns-dot")], ..Toggle::default() })
        }
        (xenia_kit::explain_line!("Secure DNS and blocking", "A browser or device that uses its own secure DNS goes around this blocking.", Put, "To keep blocking on that device, turn its secure DNS off."))
        div class="dns-actions" {
            (Button { hx: Hx { get: Some(RESOLVER.into()), target: Some(DnsView::Resolver.slot().into()), swap: Some(Swap::InnerHtml), disabled_elt: Some(DNS_BUSY_CONTROLS.into()), ..Hx::default() }, ..dns_button("Cancel", ButtonTone::Secondary, true) })
            (Button { disabled, ..dns_button("Save resolver", ButtonTone::Primary, false) })
        }
        div class="dns-status-line" role="status" {
            span data-dns-service-status { (format!("Unbound {active} · {provider} · encryption {encryption}")) }
            span data-devices-dns-status aria-live="polite" { (feedback) }
            @if disabled { span { "Resolver settings are unavailable. Reopen this view to check again." } }
        }
    };
    Form { method_post: true, class: Some("dns-group dns-resolver-section".into()), hx: dns_post(DnsAction::Save), body, seats: vec![dns_write_sync()], ..Form::default() }.render()
}
