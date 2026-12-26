use axum::Json;
use axum::extract::Path;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use crate::bands::{iris, pulse};
use crate::bands::caduceus::{
    caduceus_config_set, caduceus_http_json, caduceus_tab_visibility_lkg_clear,
    caduceus_tab_visibility_lkg_set,
};
use crate::bands::contracts::PortalEntry;
use crate::bands::full_rust_routes::read_portals_config;
use crate::bands::iris::{
    ElementGrant, IrisFacts, RenderPlan, RenderState, Session, STATS_ELEMENT_IDS,
};
use crate::bands::mutation_authority::{
    mutation_context_refusal, mutation_refusal_readback, mutation_response_status,
};
use crate::bands::router_readback::{no_store, session_projection_from_headers};
use crate::bands::routes::{
    caduceus_config_failure_response, canonical_stats_element_id, load_iris_facts,
};
use crate::bands::shell::{CROWN_CONTENT_SECURITY_POLICY, portal_kind_dot};
use serde::Deserialize;
use super::registry_startup::normalize_tab_id;
use super::stats_tabbar::{html_escape, load_iris_facts_cached_status_sync};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ElementVisibilityRequest {
    tab_id: Option<String>,
    tab: Option<String>,
    element_id: Option<String>,
    element: Option<String>,
    id: Option<String>,
    visible: Option<bool>,
    visibility: Option<bool>,
}

pub(crate) async fn element_visibility_route(headers: axum::http::HeaderMap, Json(request): Json<ElementVisibilityRequest>) -> impl IntoResponse {
    if let Some(refusal) = mutation_context_refusal(&headers) {
        let readback = mutation_refusal_readback("/api/v1/appliance/household-config/set-one-household-config-value-by-its-path", refusal);
        return (
            mutation_response_status(&readback),
            Html(format!(
                r#"<div data-element-visibility-refusal="persist-failed" data-first-missing-signal="{}">{}</div>"#,
                html_escape(&readback.first_missing_signal),
                html_escape(&readback.first_missing_signal)
            )),
        )
            .into_response();
    }
    let tab = normalize_tab_id(&request.tab_id.or(request.tab).unwrap_or_default());
    let raw_element = request.element_id.or(request.element).or(request.id).unwrap_or_default();
    let element = if tab == "portals" {
        let name = raw_element.trim();
        if name.is_empty() || name.contains(['.', '/', '\\']) || !read_portals_config().await
            .map(|config| config.portals.iter().any(|portal| portal.name == name))
            .unwrap_or(false)
        {
            String::new()
        } else {
            name.to_string()
        }
    } else {
        normalize_element_id_for_tab(&tab, &raw_element)
    };
    if tab.is_empty() || element.is_empty() || element != element.trim() || element.contains(['.', '/', '\\']) {
        return (StatusCode::BAD_REQUEST, Html(r#"<div data-element-visibility-refusal="invalid-element-request">invalid-element-request</div>"#.to_string())).into_response();
    }
    let visible = request.visible.or(request.visibility).unwrap_or(true);
    let (_source, facts) = match load_iris_facts().await {
        Ok(value) => value,
        Err(error) => return (StatusCode::INTERNAL_SERVER_ERROR, Html(format!(r#"<div data-element-visibility-refusal="load-failed">{}</div>"#, html_escape(&error)))).into_response(),
    };
    let element_bearing = matches!(tab.as_str(), "stats" | "portals");
    let target = facts.tabs.iter().find(|target| target.id == tab);
    let was_all_elements_hidden = element_bearing && target.map(iris::all_elements_hidden).unwrap_or(false);
    let wake_target = if visible && element_bearing {
        facts.tabs.iter().find(|target| target.id == tab && target.visibility_tab == Some(false))
    } else {
        None
    };
    let hide_others: Vec<String> = wake_target.map(|target| {
        target.element_roster.iter().filter(|id| {
            *id != &element && target.elements.iter().find(|candidate| &candidate.id == *id)
                .and_then(|candidate| candidate.visibility) != Some(false)
        }).cloned().collect()
    }).unwrap_or_default();
    if hide_others.iter().any(|id| id.is_empty() || id != id.trim() || id.contains(['.', '/', '\\'])) {
        return (StatusCode::BAD_REQUEST, Html(r#"<div data-element-visibility-refusal="invalid-element-request">invalid-element-request</div>"#.to_string())).into_response();
    }
    if !visible && element_bearing && target.map(iris::effective_tab_visible).unwrap_or(false) {
        let after = iris::apply_element_visibility(&facts, &tab, &element, false);
        if after.tabs.iter().find(|candidate| candidate.id == tab).map(iris::all_elements_hidden).unwrap_or(false) {
            caduceus_tab_visibility_lkg_set(&headers, &tab, &[element.clone()]).await;
        }
    }
    let mut next = facts.clone();
    for other in &hide_others {
        let path = format!("tabs.{tab}.visibility.elements.{other}");
        let persisted = caduceus_config_set(&headers, &path, serde_json::Value::Bool(false)).await;
        if !persisted.ok {
            let status = mutation_response_status(&persisted);
            return (status, Html(format!(r#"<div data-element-visibility-refusal="persist-failed" data-first-missing-signal="{}">{}</div>"#, html_escape(&persisted.first_missing_signal), html_escape(&persisted.first_missing_signal)))).into_response();
        }
        next = iris::apply_element_visibility(&next, &tab, other, false);
    }
    let path = format!("tabs.{tab}.visibility.elements.{element}");
    let persisted = caduceus_config_set(&headers, &path, serde_json::Value::Bool(visible)).await;
    if !persisted.ok {
        let status = mutation_response_status(&persisted);
        return (status, Html(format!(r#"<div data-element-visibility-refusal="persist-failed" data-first-missing-signal="{}">{}</div>"#, html_escape(&persisted.first_missing_signal), html_escape(&persisted.first_missing_signal)))).into_response();
    }
    next = iris::apply_element_visibility(&next, &tab, &element, visible);
    if wake_target.is_some() {
        let tab_path = format!("tabs.{tab}.visibility.tab");
        let persisted = caduceus_config_set(&headers, &tab_path, serde_json::Value::Bool(true)).await;
        if !persisted.ok {
            let status = mutation_response_status(&persisted);
            return (status, Html(format!(r#"<div data-element-visibility-refusal="persist-failed" data-first-missing-signal="{}">{}</div>"#, html_escape(&persisted.first_missing_signal), html_escape(&persisted.first_missing_signal)))).into_response();
        }
        next = iris::apply_tab_visibility(&next, &tab, true);
    }
    if visible && element_bearing && (wake_target.is_some() || was_all_elements_hidden) {
        caduceus_tab_visibility_lkg_clear(&headers, &tab).await;
    }
    if next.starred != facts.starred {
        let starred = caduceus_config_set(&headers, "tabs.starred", serde_json::Value::String(next.starred.clone())).await;
        if !starred.ok {
            return caduceus_config_failure_response(starred);
        }
    }
    pulse::poke(pulse::PokeTopic::TabsChanged);
    pulse::poke(pulse::PokeTopic::ElementsChanged);
    element_fragment_response_from_facts(Session::Admin, &tab, &next).await
}

pub(crate) async fn element_fragment_route(headers: axum::http::HeaderMap, Path(tab_id): Path<String>) -> impl IntoResponse {
    element_fragment_response(session_projection_from_headers(&headers).await, &normalize_tab_id(&tab_id)).await
}

pub(crate) async fn stats_elements_fragment_route(headers: axum::http::HeaderMap) -> impl IntoResponse {
    element_fragment_response(session_projection_from_headers(&headers).await, "stats").await
}

async fn manual_page_url(page: &str) -> Option<String> {
    let answer = caduceus_http_json("POST", "/api/v1/appliance/appliance-docs/list-every-manual-page-with-its-reading-address", serde_json::json!({}), None).await;
    if !answer.ok || answer.body.get("ok").and_then(serde_json::Value::as_bool) != Some(true) { return None; }
    answer.body.get("pages")?.as_array()?.iter()
        .filter(|row| row.get("page").and_then(serde_json::Value::as_str) == Some(page))
        .filter_map(|row| row.get("url").and_then(serde_json::Value::as_str))
        .find(|url| !url.is_empty()).map(str::to_owned)
}

pub(crate) async fn portal_kind_explain_route() -> Response {
    let body = async {
        let url = manual_page_url("admin/portals.md").await;
        portal_kind_dot(url.as_deref(), true)
    }.await;
    no_store(Html(body).into_response())
}

pub(crate) async fn your_own_tab_link_route() -> Response {
    let body = async {
        manual_page_url("services/your-own-tab.md").await
            .map(|url| format!(r#"<a href="{}" target="_blank" rel="noopener noreferrer">Read the guide</a>"#, html_escape(&url)))
            .unwrap_or_default()
    }.await;
    no_store(Html(body).into_response())
}

pub(crate) async fn update_mode_guide_route() -> Response {
    let url = manual_page_url("how/update-modes.md").await;
    no_store(Json(serde_json::json!({ "url": url })).into_response())
}

pub(crate) async fn portals_elements_fragment_route(headers: axum::http::HeaderMap) -> impl IntoResponse {
    let host = request_access_host(&headers);
    element_fragment_response_with_host(session_projection_from_headers(&headers).await, "portals", &host).await
}

fn element_refusal_fragment(reason: &str) -> Response {
    (StatusCode::UNAUTHORIZED, Html(format!(r#"<div data-element-visibility-refusal="{}">{}</div>"#, html_escape(reason), html_escape(reason)))).into_response()
}

fn request_access_host(headers: &axum::http::HeaderMap) -> String {
    // Quarry PortalCard used window.location.hostname. Crown fragment uses request Host
    // (or X-Forwarded-Host) as the same access-context signal when reverse-proxied.
    headers
        .get("x-forwarded-host")
        .or_else(|| headers.get(axum::http::header::HOST))
        .and_then(|value| value.to_str().ok())
        .map(|value| value.split(',').next().unwrap_or(value).trim().to_string())
        .unwrap_or_default()
}

async fn element_fragment_response(session: Session, tab: &str) -> Response {
    element_fragment_response_with_host(session, tab, "").await
}

async fn element_fragment_response_from_facts(session: Session, tab: &str, facts: &IrisFacts) -> Response {
    let body = match tab {
        "stats" => render_stats_elements_fragment_from_facts(session, facts),
        "portals" => render_portals_elements_fragment_from_facts(session, "", facts).await,
        _ => String::new(),
    };
    (StatusCode::OK, Html(body)).into_response()
}

async fn element_fragment_response_with_host(session: Session, tab: &str, host: &str) -> Response {
    let body = match tab {
        "stats" => render_stats_elements_fragment(session).await,
        "portals" => render_portals_elements_fragment(session, host).await,
        _ => String::new(),
    };
    let mut response = (StatusCode::OK, Html(body)).into_response();
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(CROWN_CONTENT_SECURITY_POLICY));
    response
}

fn normalize_element_id(raw: &str) -> String {
    raw.trim().chars().filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.')).collect()
}

fn normalize_element_id_for_tab(tab: &str, raw: &str) -> String {
    let id = normalize_element_id(raw);
    if tab == "stats" {
        canonical_stats_element_id(&id).to_string()
    } else {
        id
    }
}

pub(crate) async fn render_stats_elements_fragment(session: Session) -> String {
    let facts = load_iris_facts_cached_status_sync().await;
    render_stats_elements_fragment_from_facts(session, &facts)
}

pub(crate) async fn render_guest_shell_stats_elements() -> String {
    let facts = load_iris_facts_cached_status_sync().await;
    render_stats_elements(Session::Guest, &facts, false)
}

fn render_stats_elements_fragment_from_facts(session: Session, facts: &IrisFacts) -> String {
    render_stats_elements(session, facts, true)
}

fn render_stats_elements(session: Session, facts: &IrisFacts, include_visibility_controls: bool) -> String {
    let rendered = stat_element_templates()
        .into_iter()
        .filter_map(|(id, html)| render_stat_element_from_grant(session, facts, id, html, include_visibility_controls))
        .collect::<Vec<_>>()
        .join("\n");
    if session == Session::Guest && rendered.is_empty() {
        use xenia_kit::{fragment::DataSeat, ux::{Card, CardBody}, Render};
        return Card {
            header: Some("All stats are hidden".into()),
            body: CardBody::Text("Enter Admin Mode to view or restore them.".into()),
            seats: vec![DataSeat::new("data-stats-empty", None).expect("valid stats empty seat")],
            ..Card::default()
        }.render().into_string();
    }
    rendered
}

fn stat_element_templates() -> Vec<(&'static str, &'static str)> {
    const RAW: &str = r####"          <div class="stat-element" data-stat-element-id="cpu-chart" data-visible="true" data-scaffold-slot="stats.cpu" data-scaffold-key="stats.cpu" data-scaffold-fill="stats.cpu" data-scaffold-state="pending" aria-busy="true">
            <div class="stat-header">__STAT_VISIBILITY_TOGGLE__<h3 class="stat-title">CPU Usage &amp; Load</h3></div>
            <div class="stat-content"><div class="cpu-stats-container"><div class="cpu-chart" data-chartjs-chart="cpu" data-chart-authority="serverbox-original-homeserver-stats"><div class="chart-container" id="cpu-chart-container"><canvas id="cpuChart" class="coronatio-chart-canvas" data-full-width-canvas="true" data-chart-left-axis="percent-suffix" data-chart-right-axis="celsius-suffix"></canvas></div></div><div class="load-averages"><div class="load-average-values"><div class="load-average-item"><span class="load-label">1 min:</span><span class="load-value" id="load-1min">—</span></div><div class="load-average-item"><span class="load-label">5 min:</span><span class="load-value" id="load-5min">—</span></div><div class="load-average-item"><span class="load-label">15 min:</span><span class="load-value" id="load-15min">—</span></div></div></div></div></div>
          </div>
          <div class="stat-element" data-stat-element-id="network-chart" data-visible="true" data-scaffold-slot="stats.network" data-scaffold-key="stats.network" data-scaffold-fill="stats.network" data-scaffold-state="pending" aria-busy="true">
            <div class="stat-header">__STAT_VISIBILITY_TOGGLE__<h3 class="stat-title">Network Traffic (WAN)</h3></div>
            <div class="stat-content"><div class="network-stats-container"><div class="network-speed-chart" data-chartjs-chart="network" data-chart-authority="serverbox-original-homeserver-stats"><div class="chart-container" id="network-chart-container"><canvas id="networkChart" class="coronatio-chart-canvas" data-full-width-canvas="true" data-chart-left-axis="byte-rate-suffix" data-chart-right-axis="byte-rate-suffix" data-synchronized-axes="true"></canvas></div></div><div class="network-interfaces ui-table"><table class="network-interfaces-table"><thead><tr><th>Interface</th><th>Total Received</th><th>Total Sent</th></tr></thead><tbody data-network-interfaces></tbody></table></div><div data-stats-history-status hidden aria-live="polite"></div></div></div>
          </div>
          <div class="stat-element" data-stat-element-id="io-section" data-visible="true" data-scaffold-slot="stats.io" data-scaffold-key="stats.io" data-scaffold-fill="stats.io" data-scaffold-state="pending" aria-busy="true">
            <div class="stat-header">__STAT_VISIBILITY_TOGGLE__<h3 class="stat-title">Disk I/O</h3></div>
            <div class="stat-content"><div class="disk-io-chart"><div class="device-controls" id="io-drive-selector" data-device-controls data-original-control="drive-checkbox"></div><div class="chart-container" id="disk-io-chart-container"><canvas id="io-chart" class="coronatio-chart-canvas" data-full-width-canvas="true"></canvas></div><div class="io-chart-legend" id="io-chart-legend"></div></div></div>
          </div>
          <div class="stat-element" data-stat-element-id="memory-usage" data-visible="true" data-scaffold-slot="stats.memory" data-scaffold-key="stats.memory" data-scaffold-fill="stats.memory" data-scaffold-state="pending" aria-busy="true">
            <div class="stat-header">__STAT_VISIBILITY_TOGGLE__<h3 class="stat-title">Memory Usage</h3></div>
            <div class="stat-content"><div class="memory-stats"><div class="memory-current"><div class="memory-label">RAM</div><div class="memory-bar ui-progress-bar__container"><div class="memory-bar-fill ui-progress-bar__fill ui-progress-bar__fill--memory" id="memory-bar-fill"><span class="memory-text ui-progress-bar__text" id="memory-percent">—</span></div></div><div class="memory-details"><div id="memory-used">Used: —</div><div id="memory-available">Available: —</div><div id="memory-total">Total: —</div></div></div><div class="memory-current"><div class="memory-label">Swap</div><div class="memory-bar ui-progress-bar__container"><div class="memory-bar-fill memory-bar-fill-swap ui-progress-bar__fill ui-progress-bar__fill--swap" id="swap-bar-fill"><span class="memory-text ui-progress-bar__text" id="swap-percent">—</span></div></div><div class="memory-details"><div id="swap-used">Used: —</div><div id="swap-free">Free: —</div><div id="swap-total">Total: —</div></div></div></div></div>
          </div>
          <div class="stat-element" data-stat-element-id="disk-usage" data-visible="true" data-scaffold-slot="stats.storage" data-scaffold-key="stats.storage" data-scaffold-fill="stats.storage" data-scaffold-state="pending" aria-busy="true">
            <div class="stat-header">__STAT_VISIBILITY_TOGGLE__<h3 class="stat-title">Disk Usage</h3></div>
            <div class="stat-content"><div class="disk-usage-stats" data-disk-usage-stats></div></div>
          </div>
          <div class="stat-element" data-stat-element-id="kea-leases" data-visible="true" data-scaffold-slot="stats.kea-leases" data-scaffold-key="stats.kea-leases" data-scaffold-fill="stats.kea-leases" data-scaffold-state="pending" aria-busy="true">
            <div class="stat-header">__STAT_VISIBILITY_TOGGLE__<h3 class="stat-title">Network activity</h3></div>
            <div class="stat-content"><section class="identity-roster-host kea-leases-table ui-table ui-table--responsive" data-identity-roster-host="stats" data-identity-perspective="liveness"><div data-identity-roster>__STATS_NETWORK_LOADING_SPINNER__Loading network activity...</div></section></div>
          </div>
          <div class="stat-element" data-stat-element-id="process-usage" data-visible="true" data-scaffold-slot="stats.processes" data-scaffold-key="stats.processes" data-scaffold-fill="stats.processes" data-scaffold-state="pending" aria-busy="true">
            <div class="stat-header">__STAT_VISIBILITY_TOGGLE__<h3 class="stat-title">CPU Usage by Process</h3></div>
            <div class="stat-content"><div class="process-usage-list" data-process-usage-list><p>Loading process usage...</p></div></div>
          </div>
"####;
    STATS_ELEMENT_IDS.iter()
        .filter_map(|id| extract_stat_element_template(RAW, id).map(|html| (*id, html)))
        .collect()
}

fn extract_stat_element_template(raw: &'static str, id: &str) -> Option<&'static str> {
    let needle = format!(r#"<div class="stat-element" data-stat-element-id="{}""#, id);
    let start = raw.find(&needle)?;
    let rest = &raw[start + needle.len()..];
    let next_rel = rest.find(r#"<div class="stat-element" data-stat-element-id=""#);
    Some(match next_rel {
        Some(offset) => &raw[start..start + needle.len() + offset],
        None => &raw[start..],
    })
}

fn render_stat_element_from_grant(session: Session, facts: &IrisFacts, element_id: &str, template: &str, include_visibility_controls: bool) -> Option<String> {
    let grant = default_element_grant_from_facts(facts, session, "stats", element_id);
    if grant.state == RenderState::Absent { return None; }
    let visible = grant.state == RenderState::Visible;
    use xenia_kit::{fragment::DataSeat, ux::{Hx, LoadingSpinner, Size, VisibilityToggle}, Render};
    let title = match element_id {
        "cpu-chart" => "CPU Usage & Load",
        "network-chart" => "Network Traffic (WAN)",
        "io-section" => "Disk I/O",
        "memory-usage" => "Memory Usage",
        "disk-usage" => "Disk Usage",
        "kea-leases" => "Network activity",
        "process-usage" => "CPU Usage by Process",
        _ => return None,
    };
    let verb = if visible { "Hide" } else { "Show" };
    let mut html = template.to_string();
    html = html.replacen(
        "<div class=\"stat-content\">",
        "<div class=\"stat-content\"><div class=\"ui-skeleton\" data-native-slot-skeleton aria-hidden=\"true\"><span class=\"ui-skeleton__line ui-skeleton__line--medium\"></span><span class=\"ui-skeleton__line\"></span><span class=\"ui-skeleton__block\"></span></div>",
        1,
    );
    html = replace_data_visible(&html, visible);
    let spinner = LoadingSpinner {
        size: Size::Medium,
        label: Some("Loading network activity".into()),
        inline: true,
        hidden: false,
        hx: Hx::default(),
        seats: vec![],
    }.render().into_string();
    html = html.replace("__STATS_NETWORK_LOADING_SPINNER__", &spinner);
    if !include_visibility_controls {
        return Some(html.replace("__STAT_VISIBILITY_TOGGLE__", ""));
    }
    let toggle = VisibilityToggle {
        visible,
        size: None,
        label: format!("{verb} {title}"),
        title: None,
        tab_column: false,
        hx: Hx::default(),
        seats: vec![
            DataSeat::new("data-admin-only", Some("true".into())).expect("valid admin seat"),
            DataSeat::new("data-admin-viewport", Some("stats".into())).expect("valid stats viewport seat"),
            DataSeat::new("data-stat-visibility-toggle", Some(element_id.into())).expect("valid stat visibility seat"),
        ],
    }.render().into_string();
    Some(html.replace("__STAT_VISIBILITY_TOGGLE__", &toggle))
}

async fn render_portals_elements_fragment(session: Session, host: &str) -> String {
    let facts = load_iris_facts_cached_status_sync().await;
    render_portals_elements_fragment_from_facts(session, host, &facts).await
}

async fn render_portals_elements_fragment_from_facts(session: Session, host: &str, facts: &IrisFacts) -> String {
    use xenia_kit::{composite::EmptyState, Render};
    let plan = iris::plan(facts, session);
    match read_portals_config().await {
        Ok(response) => {
            let factory_portals = response.factory_portals;
            let mut html = response.portals.into_iter()
                .filter_map(|portal| render_portal_element_from_grant(session, facts, &plan, &portal, host, &factory_portals))
                .collect::<Vec<_>>()
                .join("\n");
            if html.is_empty() {
                html.push_str(&EmptyState { title: "No portals configured".into(), why: Some("No visible portals are configured yet.".into()), ..EmptyState::default() }.render().into_string());
            }
            if session == Session::Admin { html.push_str(&render_add_portal_card_fragment()); }
            html
        }
        Err(_) => {
            let mut html = EmptyState { title: "Portals unavailable".into(), why: Some("The appliance configuration could not be read.".into()), next: Some("Check that the system service is running and refresh the page.".into()), ..EmptyState::default() }.render().into_string();
            if session == Session::Admin { html.push_str(&render_add_portal_card_fragment()); }
            html
        }
    }
}

fn portal_access_is_remote(host: &str) -> bool {
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

    let host = host.trim();
    let hostname = if let Some(bracketed) = host.strip_prefix('[') {
        match bracketed.split_once(']') {
            Some((hostname, suffix)) if suffix.is_empty() || suffix.starts_with(':') => hostname,
            _ => return true,
        }
    } else if host.matches(':').count() > 1 {
        host
    } else {
        host.split(':').next().unwrap_or(host)
    }.trim().to_ascii_lowercase();

    if hostname.is_empty() || hostname == "home.arpa" || hostname.ends_with(".home.arpa") || hostname == "localhost" {
        return false;
    }
    match hostname.parse::<IpAddr>() {
        Ok(IpAddr::V4(v4)) => !(v4.is_private() || v4 == Ipv4Addr::LOCALHOST),
        Ok(IpAddr::V6(v6)) => v6 != Ipv6Addr::LOCALHOST,
        Err(_) => true,
    }
}

fn construct_portal_destination(portal: &PortalEntry, host: &str) -> String {
    // Quarry: remoteURL is phased out; dynamic calculation from localURL/port + access host.
    // Stored slash-path remoteURL (e.g. https://home.tail…/jellyfin/) is NOT the product link.
    if !portal_access_is_remote(host) { return portal.local_url.clone(); }
    let hostname = host.split(':').next().unwrap_or(host).trim();
    if portal.r#type == "link" {
        let local = portal.local_url.trim();
        if local.starts_with("http://") || local.starts_with("https://") {
            if !local.contains(".home.arpa") && !local.contains(".ts.net") { return local.to_string(); }
            if hostname.contains(".ts.net") {
                if let Some(caps) = regex_tailnet(hostname) {
                    let after = local.split("://").nth(1).unwrap_or(local);
                    let path = after.find('/').map(|i| &after[i..]).unwrap_or("/");
                    return format!("https://home.{caps}.ts.net{path}");
                }
            }
        }
        if hostname.contains(".ts.net") {
            if let Some(caps) = regex_tailnet(hostname) {
                let path = local.replacen("https://", "", 1);
                let path = if let Some(idx) = path.find('/') { &path[idx..] } else { "" };
                let path = if path.is_empty() { "/" } else { path };
                return format!("https://home.{caps}.ts.net{path}");
            }
        }
        return portal.local_url.clone();
    }
    if hostname.contains(".ts.net") {
        if let Some(caps) = regex_tailnet(hostname) {
            if let Some(port) = portal.port { return format!("https://home.{caps}.ts.net:1{port}/"); }
        }
    }
    String::new()
}

fn regex_tailnet(hostname: &str) -> Option<String> {
    let parts: Vec<&str> = hostname.split('.').collect();
    if parts.len() >= 4 && parts[0] == "home" && parts[parts.len()-2] == "ts" && parts[parts.len()-1] == "net" { return Some(parts[1].to_string()); }
    None
}

fn render_portal_element_from_grant(session: Session, facts: &IrisFacts, plan: &RenderPlan, portal: &PortalEntry, host: &str, factory_portals: &[String]) -> Option<String> {
    let element_id = portal.name.trim();
    if element_id.is_empty() || portal.local_url.trim().is_empty() { return None; }
    let grant = plan.elements.iter().find(|grant| grant.tab_id == "portals" && grant.element_id == element_id)
        .cloned()
        .unwrap_or_else(|| default_element_grant_from_facts(facts, session, "portals", element_id));
    if grant.state == RenderState::Absent { return None; }
    let destination_raw = construct_portal_destination(portal, host);
    if destination_raw.trim().is_empty() && portal_access_is_remote(host) { return None; }
    let visible = grant.state == RenderState::Visible;
    use xenia_kit::{html, Render, fragment::DataSeat, layout::{AdminGate, PortalCard, PortalDelete, PortalEye, PortalLink, PortalSeats, PortalState, ServiceAction, ServiceActions, ServiceNotice}};
    let gate = || Some(AdminGate { viewport: "portals".into() });
    let services = serde_json::to_string(&portal.services).unwrap_or_else(|_| "[]".to_string());
    let admin = session == Session::Admin;
    let controls = if admin && portal.r#type == "systemd" {
        let action = |label: &str, title: &str, name: &str| ServiceAction {
            label: label.into(), title: title.into(), action: Some(name.into()),
        };
        ServiceActions {
            rows: vec![
                vec![action("Start", "Start service", "start"), action("Stop", "Stop service", "stop"), action("Restart", "Restart service", "restart")],
                vec![action("Enable", "Enable service at boot", "enable"), action("Disable", "Disable service at boot", "disable"), action("Status", "Check service status", "status")],
            ], gate: gate(), services_json: Some(services.clone()),
        }.render()
    } else if admin && portal.r#type == "script" {
        ServiceNotice {
            title: "System restart required for changes to take effect. Script-managed services are controlled through system scripts rather than direct service commands.".into(),
            text: "Script-managed Service — system restart required".into(), gate: gate(),
        }.render()
    } else { html! {} };
    let toggle = if admin {
        PortalEye {
            visible, label: format!("{} {}", if visible { "Hide" } else { "Show" }, element_id), gate: gate(),
            seats: vec![DataSeat::new("data-portal-visibility-toggle", Some(element_id.into())).expect("valid visibility seat")],
        }.render()
    } else { html! {} };
    let delete = if admin && !factory_portals.iter().any(|factory| factory == element_id) {
        PortalDelete {
            gate: gate(), hidden: false, name: Some(element_id.into()), title: "Delete portal".into(),
            label: format!("Delete {}", element_id), seats: vec![DataSeat::new("data-portal-delete", None).expect("valid delete seat")],
        }.render()
    } else { html! {} };
    let state = PortalState::Unknown;
    let destination = if destination_raw.trim().is_empty() { &portal.local_url } else { &destination_raw };
    Some(PortalCard {
        name: element_id.into(), description: portal.description.clone(),
        image: format!("/api/portals/images/{}.png", element_id), state, visible, show_name: !admin,
        link: Some(PortalLink { url: destination.clone(), services_json: Some(services) }),
        chrome: html! { (toggle) (delete) }, controls, seats: PortalSeats::default(),
    }.render().into_string())
}

fn render_add_portal_card_fragment() -> String {
    use xenia_kit::{Render, layout::{AddPortalCard, AddPortalOpener, AdminGate}};
    AddPortalCard {
        accessible_label: "Add new portal".into(), title: "Add Portal".into(),
        description: "Create a new portal for your services".into(),
        gate: Some(AdminGate { viewport: "portals".into() }), opener: Some(AddPortalOpener::Page), seats: vec![],
    }.render().into_string()
}

pub(crate) fn default_element_grant_from_facts(facts: &IrisFacts, session: Session, tab_id: &str, element_id: &str) -> ElementGrant {
    let tab = facts.tabs.iter().find(|tab| tab.id == tab_id);
    let tab_visible = tab.and_then(|tab| tab.visibility_tab).unwrap_or(false);
    let element_visible = tab
        .and_then(|tab| tab.elements.iter().find(|element| element.id == element_id))
        .and_then(|element| element.visibility)
        .unwrap_or(true);
    default_element_grant(tab_visible, element_visible, session, tab_id, element_id)
}

fn default_element_grant(tab_visible: bool, element_visible: bool, session: Session, tab_id: &str, element_id: &str) -> ElementGrant {
    let state = match session {
        Session::Guest if tab_visible && element_visible => RenderState::Visible,
        Session::Guest => RenderState::Absent,
        Session::Admin if tab_visible && element_visible => RenderState::Visible,
        Session::Admin => RenderState::DimmedHidden,
    };
    ElementGrant {
        key: format!("{}/element:{}", tab_id, element_id),
        tab_id: tab_id.to_string(),
        element_id: element_id.to_string(),
        state,
        eye: session == Session::Admin,
    }
}

fn replace_data_visible(html: &str, visible: bool) -> String {
    let replacement = format!(r#"data-visible="{}""#, visible);
    html.replacen(r#"data-visible="true""#, &replacement, 1).replacen(r#"data-visible="false""#, &replacement, 1)
}
