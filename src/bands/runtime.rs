use axum::{Json, Router};
use axum::routing::{any, get, post, MethodRouter};
use crate::bands::{indicators, load_trace, pulse};
use crate::bands::caduceus::{
    admin_action_fragment_gate, admin_action_fragment_route, admin_logs_clear_fragment_route,
    admin_logs_fragment_route, admin_logs_level_fragment_route, admin_restart_list_fragment_route,
    admin_restart_service_fragment_route, admin_service_card_fragment_route,
    admin_toggle_fragment_route, caduceus_hyalos_reflect_best_effort,
    caduceus_keyman_admin_password_route, caduceus_keyman_create_key_route, caduceus_keyman_flip_breaker_route,
    caduceus_keyman_key_status_route, caduceus_keyman_update_key_route, caduceus_status_route,
    caduceus_update_check_route, caduceus_update_now_route,
    caduceus_update_service_status_route, caduceus_update_service_toggle_route,
    update_manager_history, update_manager_interactable, update_manager_interactables,
    update_manager_module, update_manager_module_mode, update_manager_modules,
    update_manager_schedule, update_manager_status, KeymanDoorRequest,
};
use crate::bands::contracts::{
    AppState, DEFAULT_STATIC_ROOT, DEFAULT_TAB_ROOT, INSTALLED_STATIC_ROOT,
};
use crate::bands::surfaces::{
    DEVICES_NUMBERS, DEVICES_NUMBERS_SAVE, devices_dns_gate, devices_dns_get, devices_dns_post,
    devices_numbers_get, devices_numbers_save, surface_route_table,
    linker_fragment_route, linker_transition_route, upload_tree_fragment_route,
};
use crate::bands::router_readback::{
    admit_tab_route, boundary_route, caduceus_agent_posture_route,
    caduceus_agent_service_route, caduceus_attendance_change_pin_route,
    caduceus_attendance_invalidate_route, caduceus_attendance_open_route,
    caduceus_attendance_touch_route, caduceus_attendance_validate_route, faults_route,
    frontend_storage_route, monitor_pulse_route, pane_route, tab_manifest_route, tabs_route,
    topics_route, xenia_proxy_default_route, xenia_proxy_path_route, xenia_proxy_root_route,
};
use crate::bands::routes::{
    admin_user_keys_routes, api_root_route, cartridges_admit_proxy_route,
    cartridges_read_proxy_route, cartridges_remove_proxy_route, CROWN_APPLE_TOUCH_ICON_PATH,
    crown_apple_touch_icon_route, crown_asset_routes, CROWN_FAVICON_ICO_PATH,
    crown_favicon_ico_route, CROWN_FAVICON_SVG_PATH, crown_favicon_svg_route,
    crown_shell_route, fallback_route, favorites_route,
    get_starred_tab_route, health_route, indicator_admin_route, lane_policy_route,
    load_homeserver_json_sync, panes_route, registry_route, startup_route,
    stats_current_route, stats_history_route, stats_roster_route, stats_route, tab_bar_fragment_route,
    themes_route,
    update_manager_appliance_stats, xenia_tabs_admit_route, xenia_tabs_list_route,
    xenia_tabs_remove_route, xenia_tabs_validate_route,
};
use crate::bands::shell::{
    crown_stage_route, CROWN_STAGE_SCRIPT_PATH, crown_stage_script_route,
    face_stage_fallback, face_stage_route_gate, shutdown_signal,
};
use std::env;
use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use tower_http::services::ServeDir;

use tracing::{Event, Level, Subscriber};
use tracing_subscriber::{
    layer::{Context, SubscriberExt},
    registry::LookupSpan,
    util::SubscriberInitExt,
    Layer,
};

struct HyalosTracingLayer;

impl<S> Layer<S> for HyalosTracingLayer
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
        let metadata = event.metadata();
        let outcome = match *metadata.level() {
            Level::WARN => "warning",
            Level::ERROR => "error",
            _ => return,
        };
        // Mirror only callsite labels; runtime fields remain with the tracing formatter.
        let target: String = metadata.target().chars().take(48)
            .map(|ch| {
                if ch.is_ascii_alphanumeric() || matches!(ch, '_' | ':' | '-') {
                    ch
                } else {
                    '_'
                }
            })
            .collect();
        // A u32 line number with this prefix is at most 15 ASCII characters.
        let signal = metadata.line()
            .map_or_else(|| "line-unknown".to_owned(), |line| format!("line-{line}"));
        let attributes_redacted = serde_json::json!({
            "verb": "tracing-event",
            "target": if target.is_empty() { "tracing" } else { target.as_str() },
            "outcome": outcome,
            "signal": signal,
        });
        caduceus_hyalos_reflect_best_effort(
            "tracing-event",
            metadata.level().as_str().to_ascii_lowercase(),
            "tracing event".to_owned(),
            None,
            Some(attributes_redacted),
        );
    }
}

fn explain_violation_sink(violation: &xenia_kit::explain::Violation) {
    static WRITTEN: OnceLock<Mutex<BTreeSet<(String, String, String)>>> = OnceLock::new();
    let kind = format!("{:?}", violation.kind).to_lowercase();
    let key = (kind.clone(), violation.rule.clone(), violation.entry.clone());
    let Ok(mut written) = WRITTEN.get_or_init(|| Mutex::new(BTreeSet::new())).lock() else { return; };
    if !written.insert(key) { return; }
    let mut event = serde_json::json!({"event": "coronatio.explain.withheld", "kind": kind, "rule": violation.rule});
    if violation.rule == "pointer-unplaced" { event["page"] = serde_json::Value::String(violation.entry.clone()); }
    drop(written);
    tracing::warn!("{event}");
}

fn bind_override(name: &str) -> Option<String> {
    match env::var(name) {
        Ok(value) if !value.is_empty() => Some(value),
        Ok(_) | Err(env::VarError::NotPresent) => None,
        Err(error) => panic!("read {name}: {error}"),
    }
}

fn config_bind(document: &serde_json::Value) -> Option<SocketAddr> {
    document.pointer("/coronatio/bind")?.as_str()?.parse().ok()
}

async fn appliance_bind() -> Option<SocketAddr> {
    const STARTUP_BUDGET: Duration = Duration::from_secs(4);
    const ATTEMPT_BUDGET: Duration = Duration::from_secs(1);
    const RETRY_DELAY: Duration = Duration::from_millis(200);

    // Leave room for retries even when a cold staff socket accepts but does not reply.
    tokio::time::timeout(STARTUP_BUDGET, async {
        loop {
            if let Ok(Ok((_, document))) =
                tokio::time::timeout(ATTEMPT_BUDGET, load_homeserver_json_sync()).await
            {
                // A readable document with no valid bind needs fallback, not a retry.
                return config_bind(&document);
            }
            tokio::time::sleep(RETRY_DELAY).await;
        }
    })
    .await
    .ok()
    .flatten()
}

async fn resolve_bind() -> (SocketAddr, &'static str) {
    if let Some(raw) = bind_override("CORONATIO_BIND") {
        let addr = raw.parse().expect("invalid CORONATIO_BIND: expected a socket address");
        return (addr, "env:CORONATIO_BIND");
    }

    let port = env::var("CORONATIO_PORT")
        .ok()
        .and_then(|raw| raw.parse().ok())
        .unwrap_or(8090);
    if let Some(raw) = bind_override("CORONATIO_HOST") {
        let host = raw.parse().expect("invalid CORONATIO_HOST: expected an IP address");
        return (SocketAddr::new(host, port), "env:CORONATIO_HOST");
    }
    if let Some(addr) = appliance_bind().await {
        return (addr, "config.json");
    }
    if let Ok(bytes) = tokio::fs::read("/etc/appliance/config.factory").await {
        if let Some(addr) = serde_json::from_slice(&bytes).ok().as_ref().and_then(config_bind) {
            return (addr, "config.factory");
        }
    }
    (SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port), "default-loopback")
}

#[tokio::main]
pub(crate) async fn run() {
    std::hint::black_box(env!("CORONATIO_LIVENESS_MARKER"));
    let filter = tracing_subscriber::EnvFilter::builder()
        .with_default_directive(tracing_subscriber::filter::LevelFilter::INFO.into())
        .from_env_lossy();
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer().with_filter(filter))
        .with(HyalosTracingLayer.with_filter(tracing_subscriber::filter::LevelFilter::WARN))
        .init();
    let _ = xenia_kit::explain::set_sink(explain_violation_sink);

    let (addr, source) = resolve_bind().await;
    let tab_root = env::var("CORONATIO_TAB_ROOT").unwrap_or_else(|_| DEFAULT_TAB_ROOT.to_string());
    let state = AppState {
        tab_root: Arc::new(PathBuf::from(tab_root)),
        stats_pulse: Arc::new(pulse::StatsPulseService::new()),
        xenia_status: Arc::new(crate::bands::xenia_discovery::XeniaStatusService::default()),
        attendance_cache: Arc::new(crate::bands::caduceus_access::AttendanceCacheService::default()),
        core_stream: Arc::new(indicators::CoreStreamService::default()),
    };

    pulse::start_stats_ticker(Arc::clone(&state.stats_pulse), Arc::clone(&state.xenia_status));
    let app = app(state);
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind coronatio listener");
    tracing::info!(bind = %addr, source, "coronatio listener bound");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .expect("serve coronatio");
}

fn app(state: AppState) -> Router {
    load_trace::start_schema_initialization();
    Router::new()
        .merge(face_stage_gated_routes(&state))
        .merge(stage_bypass_update_routes())
        .merge(attended_admin_action_routes(&state))
        .merge(attended_devices_routes(&state))
        .merge(admin_user_keys_routes(&state))
        .fallback(face_stage_fallback)
        .with_state(state)
        .layer(axum::middleware::from_fn(load_trace::load_trace_middleware_fn))
}

fn stage_bypass_update_routes() -> Router<AppState> {
    // Gate only Axum's method fallback. The POST handlers validate before checking the vault.
    let gated_method_fallback = MethodRouter::new()
        .layer(axum::middleware::from_fn(face_stage_route_gate));
    Router::new()
        .route(
            "/api/caduceus/update/module-mode",
            gated_method_fallback.clone().post(update_manager_module_mode),
        )
        .route(
            "/api/caduceus/update/schedule",
            gated_method_fallback.post(update_manager_schedule),
        )
}

fn face_stage_gated_routes(state: &AppState) -> Router<AppState> {
    Router::new()
        .route("/", get(crown_shell_route))
        .route("/stage", get(crown_stage_route))
        .route(CROWN_STAGE_SCRIPT_PATH, get(crown_stage_script_route))
        .route("/health", get(health_route))
        .route("/api", get(api_root_route))
        .route("/api/panes", get(panes_route))
        .route("/api/panes/{pane_id}", get(pane_route))
        .route("/api/registry", get(registry_route))
        .route("/api/startup", get(startup_route))
        .route("/api/lanes", get(lane_policy_route))
        .route("/api/fallback", get(fallback_route))
        .route("/api/v1/attendance/open", post(caduceus_attendance_open_route))
        .route("/api/v1/attendance/validate", post(caduceus_attendance_validate_route))
        .route("/api/v1/attendance/touch", post(caduceus_attendance_touch_route))
        .route("/api/v1/attendance/change-pin", post(caduceus_attendance_change_pin_route))
        .route("/api/v1/attendance/invalidate", post(caduceus_attendance_invalidate_route))
        .route("/api/v1/exousia/agent/service", post(caduceus_agent_service_route))
        .route("/api/v1/exousia/agent/posture", get(caduceus_agent_posture_route))
        .route("/api/caduceus/status", get(caduceus_status_route))
        .route("/api/caduceus/appliance/stats", get(update_manager_appliance_stats))
        .route(
            "/api/caduceus/update/check",
            post(caduceus_update_check_route),
        )
        .route("/api/caduceus/update/now", post(caduceus_update_now_route))
        .route("/api/caduceus/update/service/status", get(caduceus_update_service_status_route))
        .route("/api/caduceus/update/service/toggle", post(caduceus_update_service_toggle_route))
        .route("/api/caduceus/update/status", get(update_manager_status))
        .route("/api/caduceus/update/modules", get(update_manager_modules))
        .route("/api/caduceus/update/modules/{id}", post(update_manager_module))
        .route("/api/caduceus/update/history", get(update_manager_history))
        .route("/api/caduceus/interactables", get(update_manager_interactables))
        .route("/api/caduceus/interactables/{id}/{action}", post(update_manager_interactable))
        .route(
            "/api/caduceus/keyman/create-key",
            post::<_, (_, _, _, Json<KeymanDoorRequest>), _>(caduceus_keyman_create_key_route),
        )
        .route("/api/caduceus/keyman/update-key", post(caduceus_keyman_update_key_route))
        .route("/api/caduceus/keyman/admin-password", post(caduceus_keyman_admin_password_route))
        .route("/api/caduceus/keyman/flip-breaker", post(caduceus_keyman_flip_breaker_route))
        .route("/api/caduceus/keyman/key-status", post(caduceus_keyman_key_status_route))
        .route("/api/topics", get(topics_route))
        .route("/api/monitor/pulse", get(monitor_pulse_route))
        .route("/api/frontend/storage", get(frontend_storage_route))
        .route("/api/themes", get(themes_route))
        .route("/api/favorites", get(favorites_route))
        .route("/api/get_starred_tab", get(get_starred_tab_route))
        .route("/api/tab-bar", get(tab_bar_fragment_route))
        .route("/api/boundary", get(boundary_route))
        .merge(indicators::notifications_routes())
        .route("/api/core/pulse", get(indicators::core_pulse_route))
        .route("/api/core/pulse/renew", post(indicators::core_pulse_renew_route))
        .route("/api/core/pulse/upgrade", post(indicators::core_pulse_upgrade_route))
        .route("/api/core/pulse/downgrade", post(indicators::core_pulse_downgrade_route))
        .route("/api/stats/pulse", get(pulse::stats_pulse_route))
        .route("/api/stats/pulse/renew", post(pulse::stats_pulse_renew_route))
        .route("/api/stats/pulse/upgrade", post(pulse::stats_pulse_upgrade_route))
        .route("/api/stats/pulse/downgrade", post(pulse::stats_pulse_downgrade_route))
        .route("/api/stats", get(stats_route))
        .route("/api/stats/current", get(stats_current_route))
        .route("/api/stats/roster", get(stats_roster_route))
        .route("/api/stats/history", get(stats_history_route))

        .route("/api/indicators/admin", get(indicator_admin_route))
        .route("/api/faults", get(faults_route))
        .route("/api/v1/cartridges", get(cartridges_read_proxy_route))
        .route("/api/v1/cartridges/admit", post(cartridges_admit_proxy_route))
        .route("/api/v1/cartridges/remove", post(cartridges_remove_proxy_route))
        .route("/api/v1/xenia-tabs", get(xenia_tabs_list_route))
        .route("/api/v1/xenia-tabs/validate", post(xenia_tabs_validate_route))
        .route("/api/v1/xenia-tabs/admit", post(xenia_tabs_admit_route))
        .route("/api/v1/xenia-tabs/remove", post(xenia_tabs_remove_route))
        .route("/admit/{tab_id}", get(admit_tab_route))
        .route("/admit/linker", get(linker_fragment_route))
        .route("/admit/linker/{action}", post(linker_transition_route))
        .route("/admit/admin/service/{toggle_id}", get(admin_service_card_fragment_route))
        .route("/admit/admin/toggle/{toggle_id}", post(admin_toggle_fragment_route))
        .route("/admit/admin/restart", get(admin_restart_list_fragment_route))
        .route("/admit/admin/restart/{name}", post(admin_restart_service_fragment_route))
        .route("/admit/admin/action/view-logs", get(admin_logs_fragment_route))
        .route("/admit/admin/action/view-logs-clear", post(admin_logs_clear_fragment_route))
        .route("/admit/admin/action/view-logs-level", post(admin_logs_level_fragment_route))
        .route("/admit/upload/tree", get(upload_tree_fragment_route))
        .merge(crown_asset_routes())
        .route(CROWN_FAVICON_ICO_PATH, get(crown_favicon_ico_route))
        .route(CROWN_FAVICON_SVG_PATH, get(crown_favicon_svg_route))
        .route(CROWN_APPLE_TOUCH_ICON_PATH, get(crown_apple_touch_icon_route))
        .route("/api/tabs", get(tabs_route))
        .route("/api/tabs/{tab_id}/manifest", get(tab_manifest_route))
        .route("/api/tabs/{tab_id}", any(xenia_proxy_default_route))
        .route("/api/tabs/{tab_id}/", any(xenia_proxy_root_route))
        .route("/api/tabs/{tab_id}/{*path}", any(xenia_proxy_path_route))
        .merge(surface_route_table())
        .nest_service("/static", ServeDir::new(static_root()))
        .nest_service("/tabs", ServeDir::new((*state.tab_root).clone()))
        .route_layer(axum::middleware::from_fn(face_stage_route_gate))
}

fn attended_admin_action_routes(state: &AppState) -> Router<AppState> {
    Router::new()
        .route("/admit/admin/action/{action_id}", post(admin_action_fragment_route).get(admin_action_fragment_route)
            .layer(axum::middleware::from_fn_with_state(state.clone(), admin_action_fragment_gate)))
}

fn attended_devices_routes(state: &AppState) -> Router<AppState> {
    Router::new()
        .route(DEVICES_NUMBERS, get(devices_numbers_get))
        .route(DEVICES_NUMBERS_SAVE, post(devices_numbers_save))
        .route("/admit/devices/ad-blocking", get(devices_dns_get))
        .route("/admit/devices/ad-blocking/toggle", post(devices_dns_post))
        .route("/admit/devices/ad-blocking/update", post(devices_dns_post))
        .route("/admit/devices/ad-blocking/source-add", post(devices_dns_post))
        .route("/admit/devices/ad-blocking/source-remove", post(devices_dns_post))
        .route("/admit/devices/resolver", get(devices_dns_get))
        .route("/admit/devices/resolver/save", post(devices_dns_post))
        .route_layer(axum::middleware::from_fn(face_stage_route_gate))
        .route_layer(axum::middleware::from_fn_with_state(state.clone(), devices_dns_gate))
}

fn static_root() -> PathBuf {
    env::var("CORONATIO_STATIC_ROOT")
        .ok()
        .map(PathBuf::from)
        .or_else(|| {
            let installed = PathBuf::from(INSTALLED_STATIC_ROOT);
            installed.exists().then_some(installed)
        })
        .unwrap_or_else(|| PathBuf::from(DEFAULT_STATIC_ROOT))
}
