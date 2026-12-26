use crate::bands::xenia_discovery::XeniaStatusService;
use axum::extract::State;
use crate::bands::contracts::AppState;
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
use crate::bands::surfaces::read_portals_config;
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

fn element_visibility_refusal(
    status: StatusCode,
    reason: &str,
    first_missing_signal: Option<&str>,
    message: &str,
) -> Response {
    let body = maud::html! {
        div data-element-visibility-refusal=(reason) data-first-missing-signal=[first_missing_signal] {
            (message)
        }
    };
    (status, Html(body.into_string())).into_response()
}

pub(crate) async fn element_visibility_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(request): Json<ElementVisibilityRequest>) -> impl IntoResponse {
    if let Some(refusal) = mutation_context_refusal(&headers) {
        let readback = mutation_refusal_readback("/api/v1/appliance/household-config/set-one-household-config-value-by-its-path", refusal);
        return element_visibility_refusal(
            mutation_response_status(&readback),
            "persist-failed",
            Some(&readback.first_missing_signal),
            &readback.first_missing_signal,
        );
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
        return element_visibility_refusal(StatusCode::BAD_REQUEST, "invalid-element-request", None, "invalid-element-request");
    }
    let visible = request.visible.or(request.visibility).unwrap_or(true);
    let (_source, facts) = match load_iris_facts(&state.xenia_status).await {
        Ok(value) => value,
        Err(error) => return element_visibility_refusal(StatusCode::INTERNAL_SERVER_ERROR, "load-failed", None, &error),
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
        return element_visibility_refusal(StatusCode::BAD_REQUEST, "invalid-element-request", None, "invalid-element-request");
    }
    if !visible && element_bearing && target.map(iris::effective_tab_visible).unwrap_or(false) {
        let after = iris::apply_element_visibility(&facts, &tab, &element, false);
        if after.tabs.iter().find(|candidate| candidate.id == tab).map(iris::all_elements_hidden).unwrap_or(false) {
            caduceus_tab_visibility_lkg_set(&state.attendance_cache, &headers, &tab, &[element.clone()]).await;
        }
    }
    let mut next = facts.clone();
    for other in &hide_others {
        let path = format!("tabs.{tab}.visibility.elements.{other}");
        let persisted = caduceus_config_set(&state.attendance_cache, &headers, &path, serde_json::Value::Bool(false)).await;
        if !persisted.ok {
            return element_visibility_refusal(
                mutation_response_status(&persisted), "persist-failed",
                Some(&persisted.first_missing_signal), &persisted.first_missing_signal,
            );
        }
        next = iris::apply_element_visibility(&next, &tab, other, false);
    }
    let path = format!("tabs.{tab}.visibility.elements.{element}");
    let persisted = caduceus_config_set(&state.attendance_cache, &headers, &path, serde_json::Value::Bool(visible)).await;
    if !persisted.ok {
        return element_visibility_refusal(
            mutation_response_status(&persisted), "persist-failed",
            Some(&persisted.first_missing_signal), &persisted.first_missing_signal,
        );
    }
    next = iris::apply_element_visibility(&next, &tab, &element, visible);
    if wake_target.is_some() {
        let tab_path = format!("tabs.{tab}.visibility.tab");
        let persisted = caduceus_config_set(&state.attendance_cache, &headers, &tab_path, serde_json::Value::Bool(true)).await;
        if !persisted.ok {
            return element_visibility_refusal(
                mutation_response_status(&persisted), "persist-failed",
                Some(&persisted.first_missing_signal), &persisted.first_missing_signal,
            );
        }
        next = iris::apply_tab_visibility(&next, &tab, true);
    }
    if visible && element_bearing && (wake_target.is_some() || was_all_elements_hidden) {
        caduceus_tab_visibility_lkg_clear(&state.attendance_cache, &headers, &tab).await;
    }
    if next.starred != facts.starred {
        let starred = caduceus_config_set(&state.attendance_cache, &headers, "tabs.starred", serde_json::Value::String(next.starred.clone())).await;
        if !starred.ok {
            return caduceus_config_failure_response(starred);
        }
    }
    pulse::poke(&state.stats_pulse, &state.xenia_status, pulse::PokeTopic::TabsChanged);
    pulse::poke(&state.stats_pulse, &state.xenia_status, pulse::PokeTopic::ElementsChanged);
    element_fragment_response_from_facts(Session::Admin, &tab, &next).await
}

pub(crate) async fn element_fragment_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Path(tab_id): Path<String>) -> impl IntoResponse {
    element_fragment_response(&state.xenia_status, session_projection_from_headers(&state.attendance_cache, &headers).await, &normalize_tab_id(&tab_id)).await
}

pub(crate) async fn stats_elements_fragment_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> impl IntoResponse {
    element_fragment_response(&state.xenia_status, session_projection_from_headers(&state.attendance_cache, &headers).await, "stats").await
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

pub(crate) async fn portals_elements_fragment_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> impl IntoResponse {
    let host = request_access_host(&headers);
    element_fragment_response_with_host(&state.xenia_status, session_projection_from_headers(&state.attendance_cache, &headers).await, "portals", &host).await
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

async fn element_fragment_response(xenia_status: &XeniaStatusService, session: Session, tab: &str) -> Response {
    element_fragment_response_with_host(xenia_status, session, tab, "").await
}

async fn element_fragment_response_from_facts(session: Session, tab: &str, facts: &IrisFacts) -> Response {
    let body = match tab {
        "stats" => render_stats_elements_fragment_from_facts(session, facts),
        "portals" => render_portals_elements_fragment_from_facts(session, "", facts).await,
        _ => String::new(),
    };
    (StatusCode::OK, Html(body)).into_response()
}

async fn element_fragment_response_with_host(xenia_status: &XeniaStatusService, session: Session, tab: &str, host: &str) -> Response {
    let body = match tab {
        "stats" => render_stats_elements_fragment(xenia_status, session).await,
        "portals" => render_portals_elements_fragment(xenia_status, session, host).await,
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

pub(crate) async fn render_stats_elements_fragment(xenia_status: &XeniaStatusService, session: Session) -> String {
    let facts = load_iris_facts_cached_status_sync(xenia_status).await;
    render_stats_elements_fragment_from_facts(session, &facts)
}

pub(crate) async fn render_guest_shell_stats_elements(xenia_status: &XeniaStatusService) -> String {
    let facts = load_iris_facts_cached_status_sync(xenia_status).await;
    render_stats_elements(Session::Guest, &facts, false)
}

fn render_stats_elements_fragment_from_facts(session: Session, facts: &IrisFacts) -> String {
    render_stats_elements(session, facts, true)
}

fn render_stats_elements(session: Session, facts: &IrisFacts, include_visibility_controls: bool) -> String {
    let rendered = STATS_ELEMENT_IDS
        .into_iter()
        .filter_map(|id| render_stat_element_from_grant(session, facts, id, include_visibility_controls))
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

fn render_stat_element_from_grant(
    session: Session,
    facts: &IrisFacts,
    element_id: &str,
    include_visibility_controls: bool,
) -> Option<String> {
    use maud::html;
    use xenia_kit::{fragment::DataSeat, ux::{Hx, LoadingSpinner, Size, VisibilityToggle}};

    let grant = default_element_grant_from_facts(facts, session, "stats", element_id);
    if grant.state == RenderState::Absent { return None; }
    let visible = grant.state == RenderState::Visible;
    let (slot, title, content) = match element_id {
        "cpu-chart" => ("stats.cpu", "CPU Usage & Load", html! {
            div class="cpu-stats-container" {
                div class="cpu-chart" data-chartjs-chart="cpu" data-chart-authority="serverbox-original-homeserver-stats" {
                    div class="chart-container" id="cpu-chart-container" {
                        canvas id="cpuChart" class="coronatio-chart-canvas" data-full-width-canvas="true" data-chart-left-axis="percent-suffix" data-chart-right-axis="celsius-suffix" {}
                    }
                }
                div class="load-averages" {
                    div class="load-average-values" {
                        div class="load-average-item" {
                            span class="load-label" {
                                "1 min:"
                            }
                            span class="load-value" id="load-1min" {
                                "—"
                            }
                        }
                        div class="load-average-item" {
                            span class="load-label" {
                                "5 min:"
                            }
                            span class="load-value" id="load-5min" {
                                "—"
                            }
                        }
                        div class="load-average-item" {
                            span class="load-label" {
                                "15 min:"
                            }
                            span class="load-value" id="load-15min" {
                                "—"
                            }
                        }
                    }
                }
            }
        }),
        "network-chart" => ("stats.network", "Network Traffic (WAN)", html! {
            div class="network-stats-container" {
                div class="network-speed-chart" data-chartjs-chart="network" data-chart-authority="serverbox-original-homeserver-stats" {
                    div class="chart-container" id="network-chart-container" {
                        canvas id="networkChart" class="coronatio-chart-canvas" data-full-width-canvas="true" data-chart-left-axis="byte-rate-suffix" data-chart-right-axis="byte-rate-suffix" data-synchronized-axes="true" {}
                    }
                }
                div class="network-interfaces ui-table" {
                    table class="network-interfaces-table" {
                        thead {
                            tr {
                                th {
                                    "Interface"
                                }
                                th {
                                    "Total Received"
                                }
                                th {
                                    "Total Sent"
                                }
                            }
                        }
                        tbody data-network-interfaces {}
                    }
                }
                div data-stats-history-status hidden aria-live="polite" {}
            }
        }),
        "io-section" => ("stats.io", "Disk I/O", html! {
            div class="disk-io-chart" {
                div class="device-controls" id="io-drive-selector" data-device-controls data-original-control="drive-checkbox" {}
                div class="chart-container" id="disk-io-chart-container" {
                    canvas id="io-chart" class="coronatio-chart-canvas" data-full-width-canvas="true" {}
                }
                div class="io-chart-legend" id="io-chart-legend" {}
            }
        }),
        "memory-usage" => ("stats.memory", "Memory Usage", html! {
            div class="memory-stats" {
                div class="memory-current" {
                    div class="memory-label" {
                        "RAM"
                    }
                    div class="memory-bar ui-progress-bar__container" {
                        div class="memory-bar-fill ui-progress-bar__fill ui-progress-bar__fill--memory" id="memory-bar-fill" {
                            span class="memory-text ui-progress-bar__text" id="memory-percent" {
                                "—"
                            }
                        }
                    }
                    div class="memory-details" {
                        div id="memory-used" {
                            "Used: —"
                        }
                        div id="memory-available" {
                            "Available: —"
                        }
                        div id="memory-total" {
                            "Total: —"
                        }
                    }
                }
                div class="memory-current" {
                    div class="memory-label" {
                        "Swap"
                    }
                    div class="memory-bar ui-progress-bar__container" {
                        div class="memory-bar-fill memory-bar-fill-swap ui-progress-bar__fill ui-progress-bar__fill--swap" id="swap-bar-fill" {
                            span class="memory-text ui-progress-bar__text" id="swap-percent" {
                                "—"
                            }
                        }
                    }
                    div class="memory-details" {
                        div id="swap-used" {
                            "Used: —"
                        }
                        div id="swap-free" {
                            "Free: —"
                        }
                        div id="swap-total" {
                            "Total: —"
                        }
                    }
                }
            }
        }),
        "disk-usage" => ("stats.storage", "Disk Usage", html! {
            div class="disk-usage-stats" data-disk-usage-stats {}
        }),
        "kea-leases" => ("stats.kea-leases", "Network activity", html! {
            section class="identity-roster-host kea-leases-table ui-table ui-table--responsive" data-identity-roster-host="stats" data-identity-perspective="liveness" {
                div data-identity-roster {
                    (LoadingSpinner {
                        size: Size::Medium,
                        label: Some("Loading network activity".into()),
                        inline: true,
                        hidden: false,
                        hx: Hx::default(),
                        seats: vec![],
                    })
                    "Loading network activity..."
                }
            }
        }),
        "process-usage" => ("stats.processes", "CPU Usage by Process", html! {
            div class="process-usage-list" data-process-usage-list {
                p {
                    "Loading process usage..."
                }
            }
        }),
        _ => return None,
    };
    let verb = if visible { "Hide" } else { "Show" };
    Some(html! {
        div class="stat-element" data-stat-element-id=(element_id)
            data-visible=(if visible { "true" } else { "false" }) data-scaffold-slot=(slot)
            data-scaffold-key=(slot) data-scaffold-fill=(slot) data-scaffold-state="pending" aria-busy="true" {
            div class="stat-header" {
                @if include_visibility_controls {
                    (VisibilityToggle {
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
                    })
                }
                h3 class="stat-title" { (title) }
            }
            div class="stat-content" {
                div class="ui-skeleton" data-native-slot-skeleton aria-hidden="true" {
                    span class="ui-skeleton__line ui-skeleton__line--medium" {}
                    span class="ui-skeleton__line" {}
                    span class="ui-skeleton__block" {}
                }
                (content)
            }
        }
    }.into_string())
}

async fn render_portals_elements_fragment(xenia_status: &XeniaStatusService, session: Session, host: &str) -> String {
    let facts = load_iris_facts_cached_status_sync(xenia_status).await;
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
