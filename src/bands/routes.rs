use std::sync::Arc;
use crate::bands::xenia_discovery::XeniaStatusService;
use crate::bands::caduceus_access::AttendanceCacheService;
use axum::{Json, Router};
use axum::body::Bytes;
use axum::extract::rejection::{FormRejection, JsonRejection};
use axum::extract::{Form, Query, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use crate::bands::{indicators, iris, pulse, xenia_discovery};
use crate::bands::caduceus::{
    admin_user_keys_attendance_gate, admin_user_keys_auto_unlock_route,
    admin_user_keys_delete_route, admin_user_keys_fragment_route, admin_user_keys_put_route,
    admin_user_keys_service_route, caduceus_config_set, caduceus_guest_star_set, caduceus_http,
    caduceus_http_json, caduceus_http_json_with_attendance_and_document,
    caduceus_http_json_with_attendance_and_document_timeout, caduceus_receipt_matches_path,
    caduceus_tab_visibility_lkg_clear, caduceus_tab_visibility_lkg_read,
    caduceus_tab_visibility_lkg_set, CaduceusHttpReadback, update_manager_named_read,
    AdminServiceCredentials, AdminUserKeyDelete, AdminUserKeyPut, AdminVaultAutoUnlock,
};
use crate::bands::contracts::{
    APPLIANCE_CONFIG_JSON, AppState, CoronatioRoot, CoronatioTabContract, FavoriteManifest,
    FavoriteManifestResponse, FavoriteTabManifest, InstallMode, PRIMARY_TABS,
    project_system_stats_admin, project_system_stats_guest, REQUIRED_THEME_KEYS,
    SetStarredTabRequest, StarredTabResponse, TabVisibility, ThemeCatalog,
    ThemeCatalogResponse,
};
use crate::bands::crown_law::{
    fallback_readback, lane_policy_readback, load_iris_facts_cached_status_sync,
    native_crown_panes, native_tab_contracts, normalize_tab_id, registry_readback,
    render_plan_tabbar_fragment_with_active, render_plan_tabbar_projection_from_facts,
    startup_readback, stats_history, stats_identity_roster_cached, stats_kea_leases_cached,
    stats_snapshot,
};
use crate::bands::iris::{IrisFacts, Session, StarTarget};
use crate::bands::mutation_authority::{
    mutation_authority, mutation_context_refusal, mutation_refusal_readback,
    mutation_response_status, MutationAttendance, MutationRefusal, MutationRequestContext,
};
use crate::bands::router_readback::{session_from_headers, session_projection_from_headers};
use crate::bands::shell::{
    crown_admin_js, crown_chrome_js, crown_theme_js, CROWN_CHROME_SCRIPT_PATH, CROWN_CONTENT_SECURITY_POLICY, CROWN_CSS_PATH,
    CROWN_HTMX_SCRIPT_PATH, CROWN_THEME_SCRIPT_PATH, face_stage, face_stage_html_response, face_stage_route_gate,
    FaceStage, is_safe_tab_id, render_crown_shell, render_stage_document, shell_ux_css,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

pub(crate) async fn crown_shell_route(State(state): State<AppState>) -> Response {
    let markup = match face_stage().await {
        FaceStage::Vault => render_stage_document(),
        FaceStage::Face => render_crown_shell(&state.xenia_status).await,
    };
    face_stage_html_response(markup)
}

const CROWN_IMMUTABLE_CACHE: &str = "public, max-age=31536000, immutable";
const CROWN_ALIAS_CACHE: &str = "public, max-age=300";
const CROWN_SCRIPT_TYPE: &str = "application/javascript; charset=utf-8";
const CROWN_STYLE_TYPE: &str = "text/css; charset=utf-8";

fn crown_asset_response(body: Bytes, content_type: &'static str, cache: &'static str) -> Response {
    ([(header::CONTENT_TYPE, content_type), (header::CACHE_CONTROL, cache)], body).into_response()
}

pub(crate) fn crown_asset_routes() -> Router<AppState> {
    let admin = crown_admin_js();
    let mut router = Router::new().route(&admin.path, get(move || async move {
        crown_asset_response(admin.body.clone(), CROWN_SCRIPT_TYPE, CROWN_IMMUTABLE_CACHE)
    }));
    for (asset, alias, content_type) in [
        (shell_ux_css(), CROWN_CSS_PATH, CROWN_STYLE_TYPE),
        (crown_chrome_js(), CROWN_CHROME_SCRIPT_PATH, CROWN_SCRIPT_TYPE),
        (crown_theme_js(), CROWN_THEME_SCRIPT_PATH, CROWN_SCRIPT_TYPE),
    ] {
        router = router
            .route(&asset.path, get(move || async move {
                crown_asset_response(asset.body.clone(), content_type, CROWN_IMMUTABLE_CACHE)
            }))
            .route(alias, get(move || async move {
                crown_asset_response(asset.body.clone(), content_type, CROWN_ALIAS_CACHE)
            }));
    }

    // These URLs name pinned vendor bytes; use a new URL when upgrading one.
    const VENDOR: &[(&str, &str, &[u8])] = &[
        (CROWN_HTMX_SCRIPT_PATH, CROWN_SCRIPT_TYPE, include_bytes!("../../static/vendor/htmx.min.js")),
        ("/static/vendor/chart.umd.min.js", CROWN_SCRIPT_TYPE, include_bytes!("../../static/vendor/chart.umd.min.js")),
        ("/static/vendor/chartjs-plugin-datalabels.min.js", CROWN_SCRIPT_TYPE, include_bytes!("../../static/vendor/chartjs-plugin-datalabels.min.js")),
        ("/static/vendor/fontawesome/css/all.min.css", CROWN_STYLE_TYPE, include_bytes!("../../static/vendor/fontawesome/css/all.min.css")),
        ("/static/vendor/fontawesome/webfonts/fa-regular-400.woff2", "font/woff2", include_bytes!("../../static/vendor/fontawesome/webfonts/fa-regular-400.woff2")),
        ("/static/vendor/fontawesome/webfonts/fa-solid-900.woff2", "font/woff2", include_bytes!("../../static/vendor/fontawesome/webfonts/fa-solid-900.woff2")),
        ("/static/vendor/fontawesome/LICENSE.txt", "text/plain; charset=utf-8", include_bytes!("../../static/vendor/fontawesome/LICENSE.txt")),
    ];
    for &(path, content_type, body) in VENDOR {
        router = router.route(path, get(move || async move {
            crown_asset_response(Bytes::from_static(body), content_type, CROWN_IMMUTABLE_CACHE)
        }));
    }
    router
}

pub(crate) const CROWN_FAVICON_ICO_PATH: &str = "/favicon.ico";
pub(crate) const CROWN_FAVICON_SVG_PATH: &str = "/static/crown/favicon.svg";
pub(crate) const CROWN_APPLE_TOUCH_ICON_PATH: &str = "/static/crown/apple-touch-icon.png";

pub(crate) async fn crown_favicon_ico_route() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "image/x-icon"),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        xenia_kit::style::CORONATIO_FAVICON_ICO,
    )
}

pub(crate) async fn crown_favicon_svg_route() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "image/svg+xml; charset=utf-8"),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        xenia_kit::style::CORONATIO_FAVICON_SVG,
    )
}

pub(crate) async fn crown_apple_touch_icon_route() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        xenia_kit::style::CORONATIO_APPLE_TOUCH_ICON_PNG,
    )
}

pub(crate) const ADMIN_USER_KEYS_PUT: &str = "/admit/admin/user-keys/put";
pub(crate) const ADMIN_USER_KEYS_DELETE: &str = "/admit/admin/user-keys/delete";
pub(crate) const ADMIN_USER_KEYS_SERVICE: &str = "/admit/admin/user-keys/service";
pub(crate) const ADMIN_USER_KEYS_AUTO_UNLOCK: &str = "/admit/admin/user-keys/vault-auto-unlock";

pub(crate) fn admin_user_keys_routes(state: &AppState) -> Router<AppState> {
    Router::new()
        .route("/admit/admin/user-keys", get(admin_user_keys_fragment_route))
        .route(
            ADMIN_USER_KEYS_PUT,
            post::<_, (_, _, Result<Form<AdminUserKeyPut>, FormRejection>), _>(admin_user_keys_put_route),
        )
        .route(
            ADMIN_USER_KEYS_DELETE,
            post::<_, (_, _, Result<Form<AdminUserKeyDelete>, FormRejection>), _>(admin_user_keys_delete_route),
        )
        .route(
            ADMIN_USER_KEYS_SERVICE,
            post::<_, (_, _, Result<Form<AdminServiceCredentials>, FormRejection>), _>(admin_user_keys_service_route),
        )
        .route(
            ADMIN_USER_KEYS_AUTO_UNLOCK,
            post::<_, (_, _, Result<Json<AdminVaultAutoUnlock>, JsonRejection>), _>(admin_user_keys_auto_unlock_route),
        )
        .route_layer(axum::extract::DefaultBodyLimit::max(8 * 1024))
        .route_layer(axum::middleware::from_fn(face_stage_route_gate))
        .route_layer(axum::middleware::from_fn_with_state(state.clone(), admin_user_keys_attendance_gate))
}

const CORONATIO_SOURCE_SHA: &str = match option_env!("CORONATIO_SOURCE_SHA") {
    Some(value) => value,
    None => "",
};
const CORONATIO_BUILD_SHA: &str = match option_env!("CORONATIO_BUILD_SHA") {
    Some(value) => value,
    None => "",
};

fn valid_coronatio_sha(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn health_response_for(source_sha: &str, build_sha: &str) -> (StatusCode, serde_json::Value) {
    let identity_ok = valid_coronatio_sha(source_sha) && source_sha == build_sha;
    let status = if identity_ok { StatusCode::OK } else { StatusCode::SERVICE_UNAVAILABLE };
    (status, serde_json::json!({
        "ok": identity_ok,
        "service": "coronatio",
        "schema": "coronatio.health.v1",
        "source_sha": source_sha,
        "build_sha": build_sha,
    }))
}

pub(crate) async fn health_route() -> impl IntoResponse {
    let (status, payload) = health_response_for(CORONATIO_SOURCE_SHA, CORONATIO_BUILD_SHA);
    (status, Json(payload))
}

pub(crate) async fn update_manager_appliance_stats(State(state): State<AppState>, headers: axum::http::HeaderMap) -> impl IntoResponse {
    update_manager_named_read(&state.attendance_cache, &headers, "/api/v1/appliance/appliance-stats-sampler/read-the-latest-appliance-stats-sample-with-model-lanes-and-last-update-check").await
}

pub(crate) async fn api_root_route(State(state): State<AppState>) -> impl IntoResponse {
    Json(CoronatioRoot {
        schema: "coronatio.api.root.v1".to_string(),
        kind: "coronatio-root".to_string(),
        product: "Coronatio".to_string(),
        routes: vec![
            "/".to_string(),
            "/health".to_string(),
            "/api".to_string(),
            "/api/panes".to_string(),
            "/api/panes/:pane_id".to_string(),
            "/api/registry".to_string(),
            "/api/startup".to_string(),
            "/api/lanes".to_string(),
            "/api/fallback".to_string(),
            "/api/attendance".to_string(),
            "/api/caduceus/status".to_string(),
            "/api/caduceus/appliance/stats".to_string(),
            "/api/caduceus/update/check".to_string(),
            "/api/caduceus/update/now".to_string(),
            "/api/caduceus/update/service/status".to_string(),
            "/api/caduceus/update/service/toggle".to_string(),
            "/api/caduceus/update/status".to_string(),
            "/api/caduceus/update/modules".to_string(),
            "/api/caduceus/update/modules/:id".to_string(),
            "/api/caduceus/update/module-mode".to_string(),
            "/api/caduceus/update/schedule".to_string(),
            "/api/caduceus/update/history".to_string(),
            "/api/caduceus/interactables".to_string(),
            "/api/caduceus/interactables/:id/:action".to_string(),
            "/api/topics".to_string(),
            "/api/monitor/pulse".to_string(),
            "/api/frontend/storage".to_string(),
            "/api/themes".to_string(),
            "/api/favorites".to_string(),
            "/api/get_starred_tab".to_string(),
            "/api/set_starred_tab".to_string(),
            "/api/boundary".to_string(),
            "/api/core/pulse".to_string(),
            "/api/core/pulse/renew".to_string(),
            "/api/stats/pulse".to_string(),
            "/api/stats/pulse/renew".to_string(),
            "/api/stats".to_string(),
            "/api/stats/current".to_string(),
            "/api/stats/roster".to_string(),
            "/api/stats/history".to_string(),

            "/api/indicators/admin".to_string(),
            "/api/faults".to_string(),
            "/admit/:tab_id".to_string(),
            "/admit/admin/toggle/:toggle_id".to_string(),
            "/admit/admin/action/:action_id".to_string(),
            "/admit/upload/tree".to_string(),
            "/api/files/browse-hierarchical".to_string(),
            "/api/tabs".to_string(),
            "/api/tabs/:tab_id/manifest".to_string(),
            "/static/vendor/htmx.min.js".to_string(),
            "/static/crown/chrome.js".to_string(),
            "/static/crown/theme.js".to_string(),
            "/static/vendor/chart.umd.min.js".to_string(),
            "/static/vendor/chartjs-plugin-datalabels.min.js".to_string(),
            "/tabs/<tab-id>/static/...".to_string(),
        ],
        tab_root: state.tab_root.display().to_string(),
        primary_tabs: PRIMARY_TABS.iter().map(|tab| (*tab).to_string()).collect(),
        first_party_panes: native_crown_panes(),
    })
}

pub(crate) async fn panes_route() -> impl IntoResponse {
    Json(serde_json::json!({
        "schema": "coronatio.panes.v1",
        "product": "Coronatio",
        "panes": native_crown_panes()
    }))
}

pub(crate) async fn stats_history_route() -> impl IntoResponse { stats_history().await }

pub(crate) async fn stats_current_route() -> Response {
    let current = indicators::caduceus_stats_sample().await;
    let projections = indicators::completed_current_indicator_projections(current.clone());
    let has_completed_sample = current.sample_id.is_some();
    let available = current.ok || has_completed_sample;
    let sample = if available { current.body } else { serde_json::Value::Null };
    let first_missing_signal = if current.first_missing_signal.is_empty() || current.first_missing_signal == "none" {
        None
    } else {
        Some(current.first_missing_signal)
    };
    let payload = serde_json::json!({
        "ok": current.ok,
        "status": current.status,
        "sampleId": current.sample_id,
        "generation": current.generation,
        "sampledAt": current.sampled_at_unix_ms,
        "sampleAgeMs": current.age.map(|age| age.as_millis().min(u64::MAX as u128) as u64),
        "stale": current.stale || !current.ok,
        "firstMissingSignal": first_missing_signal,
        "sample": sample,
        "indicators": projections,
    });
    let status = if available { StatusCode::OK } else { StatusCode::SERVICE_UNAVAILABLE };
    (status, Json(payload)).into_response()
}

pub(crate) async fn stats_roster_route() -> Response {
    let ((identity_at, roster, identity_signal), leases) = tokio::join!(
        stats_identity_roster_cached(),
        stats_kea_leases_cached(),
    );
    let identity_known = roster.status == "available";
    let identity_signal = (!identity_signal.trim().is_empty()).then_some(identity_signal);
    let leases_known = leases.sample_id.is_some();
    let leases_signal = (!leases.first_missing_signal.trim().is_empty())
        .then(|| leases.first_missing_signal.clone())
        .or_else(|| leases.stale.then(|| "stats-kea-leases-stale".to_owned()));
    let identity_entries = serde_json::to_value(&roster.entries).unwrap_or(serde_json::Value::Null);
    let raw_lease_entries = if leases_known {
        serde_json::to_value(&leases.entries).unwrap_or(serde_json::Value::Null)
    } else {
        serde_json::Value::Null
    };
    let identity_age_ms = identity_known.then(|| identity_at.elapsed().as_millis().min(u64::MAX as u128) as u64);
    let identity_sampled_at = identity_age_ms.map(|age| {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default()
            .as_millis().min(u64::MAX as u128) as u64;
        now.saturating_sub(age)
    });
    let lease_age_ms = leases.sampled_at
        .map(|at| at.elapsed().as_millis().min(u64::MAX as u128) as u64);
    let lease_sampled_at = lease_age_ms.map(|age| {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default()
            .as_millis().min(u64::MAX as u128) as u64;
        now.saturating_sub(age)
    });
    let stale = identity_signal.is_some() || leases_signal.is_some() || !identity_known || !leases_known;
    let first_missing_signal = identity_signal.clone().or_else(|| leases_signal.clone());
    let status = if identity_known || leases_known { StatusCode::OK } else { StatusCode::SERVICE_UNAVAILABLE };
    let payload = serde_json::json!({
        "ok": !stale,
        "stale": stale,
        "firstMissingSignal": first_missing_signal,
        "identityRoster": identity_entries.clone(),
        "entries": identity_entries,
        "identityStatus": roster.status,
        "identitySampleId": null,
        "identitySampledAt": identity_sampled_at,
        "identitySampleAgeMs": identity_age_ms,
        "rawLeases": raw_lease_entries.clone(),
        "leases": raw_lease_entries,
        "rawLeasesSampleId": leases.sample_id.as_deref(),
        "rawLeasesGeneration": leases.generation,
        "rawLeasesSampledAt": lease_sampled_at,
        "rawLeasesSampleAgeMs": lease_age_ms,
        "rawLeasesStale": leases.stale,
        "rawLeasesFirstMissingSignal": leases_signal,
        "lastMissedAt": leases.last_missed_at,
    });
    (status, Json(payload)).into_response()
}

pub(crate) async fn indicator_admin_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    if session_projection_from_headers(&state.attendance_cache, &headers).await != Session::Admin {
        return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({
            "ok": false,
            "firstMissingSignal": "caduceus-attendance-required",
            "sample": null,
            "sampleId": null,
        }))).into_response();
    }
    let Some(document) = crate::bands::caduceus_access::document_incarnation_from_headers(&headers) else {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({
            "ok": false,
            "firstMissingSignal": "caduceus-attendance-document-required",
            "sample": null,
            "sampleId": null,
        }))).into_response();
    };
    let Some(attendance) = crate::bands::caduceus_access::attendance_from_headers(&headers) else {
        return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({
            "ok": false,
            "firstMissingSignal": "caduceus-attendance-required",
            "sample": null,
            "sampleId": null,
        }))).into_response();
    };
    let readback = indicators::read_scoped_admin_stats_sample(&document, attendance).await;
    let status = if readback.ok { StatusCode::OK } else {
        StatusCode::from_u16(readback.status).ok().filter(|status| status.is_client_error() || status.is_server_error())
            .unwrap_or(StatusCode::BAD_GATEWAY)
    };
    (status, Json(serde_json::json!({
        "ok": readback.ok,
        "status": readback.status,
        "firstMissingSignal": readback.first_missing_signal,
        "stale": readback.stale,
        "sample": if readback.ok { Some(readback.body) } else { None },
        "sampleId": readback.sample_id,
        "generation": readback.generation,
        "sampledAt": readback.sampled_at_unix_ms,
        "sampleAgeMs": readback.age.map(|age| age.as_millis().min(u64::MAX as u128) as u64),
    }))).into_response()
}

pub(crate) async fn stats_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    let raw = stats_snapshot(&state.stats_pulse).await;
    match session_projection_from_headers(&state.attendance_cache, &headers).await {
        Session::Admin => Json(project_system_stats_admin(&raw)).into_response(),
        Session::Guest => {
            let facts = load_iris_facts_cached_status_sync(&state.xenia_status).await;
            Json(project_system_stats_guest(&raw, &facts)).into_response()
        }
    }
}

pub(crate) async fn registry_route(State(state): State<AppState>) -> impl IntoResponse {
    Json(registry_readback(&state.xenia_status).await)
}

pub(crate) async fn startup_route(State(state): State<AppState>) -> impl IntoResponse {
    Json(startup_readback(&state.xenia_status).await)
}

pub(crate) async fn lane_policy_route() -> impl IntoResponse {
    Json(lane_policy_readback())
}

pub(crate) async fn fallback_route() -> impl IntoResponse {
    Json(fallback_readback())
}



pub(crate) async fn favorites_route(State(state): State<AppState>) -> impl IntoResponse {
    match load_favorite_manifest(&state.xenia_status).await {
        Ok((source, manifest)) => Json(FavoriteManifestResponse {
            schema: "coronatio.favorite-manifest.response.v1".to_string(),
            source,
            starred_tab: manifest.starred_tab,
            tabs: manifest.tabs,
            first_load_law: "first load is a one-shot ladder: lawful URL hash, browser-local non-admin favorite, appliance default, then lockdown; the appliance value is reported without reassignment".to_string(),
        })
        .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "schema": "coronatio.favorite-manifest.error.v1",
                "ok": false,
                "error": error,
                "expected": "/etc/appliance/config.json tabs.starred",
            })),
        )
            .into_response(),
    }
}

pub(crate) async fn get_starred_tab_route(State(state): State<AppState>) -> impl IntoResponse {
    match load_favorite_manifest(&state.xenia_status).await {
        Ok((source, manifest)) => Json(StarredTabResponse {
            schema: "coronatio.starred-tab.response.v1".to_string(),
            success: true,
            starred_tab: manifest.starred_tab,
            source,
        })
        .into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "schema": "coronatio.starred-tab.error.v1",
                "success": false,
                "error": error,
            })),
        )
            .into_response(),
    }
}

pub(crate) async fn set_starred_tab_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(request): Json<SetStarredTabRequest>) -> impl IntoResponse {
    let requested = normalize_tab_id(&request.tab_name.or(request.tab).unwrap_or_default());
    let (source, facts) = match load_iris_facts(&state.xenia_status).await {
        Ok(value) => value,
        Err(error) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"success": false, "error": error}))).into_response(),
    };
    if request.is_starred == Some(false) {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({
            "schema": "coronatio.starred-tab.mutation.v1",
            "success": false,
            "error": "one-to-one port preserves one active favorite; choose another visible non-admin tab instead of clearing all favorites",
            "starred_tab": facts.starred,
            "source": source,
        }))).into_response();
    }
    let next = match iris::apply_star(&facts, &requested) {
        Ok(next) => next,
        Err(error) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({
            "schema": "coronatio.starred-tab.mutation.v1",
            "success": false,
            "error": format!("{:?}", error),
            "requested": requested,
            "starred_tab": facts.starred,
            "source": source,
        }))).into_response(),
    };
    let persisted = caduceus_guest_star_set(&state.attendance_cache, &headers, serde_json::Value::String(next.starred.clone())).await;
    if !persisted.ok {
        return caduceus_config_failure_response(persisted);
    }
    pulse::poke(&state.stats_pulse, &state.xenia_status, pulse::PokeTopic::TabsChanged);
    tab_bar_html_response_from_facts(&state.xenia_status, session_from_headers(&state.attendance_cache, &headers).await, &next).await
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TabVisibilityRequest {
    tab: Option<String>,
    tab_id: Option<String>,
    id: Option<String>,
    visible: Option<bool>,
    visibility: Option<bool>,
}

pub(crate) async fn tab_visibility_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(request): Json<TabVisibilityRequest>) -> impl IntoResponse {
    if let Some(refusal) = mutation_context_refusal(&headers) {
        return caduceus_config_failure_response(mutation_refusal_readback("/api/v1/appliance/household-config/set-one-household-config-value-by-its-path", refusal));
    }
    let tab = normalize_tab_id(&request.tab.or(request.tab_id).or(request.id).unwrap_or_default());
    let visible = request.visible.or(request.visibility).unwrap_or(true);
    let (_source, facts) = match load_iris_facts(&state.xenia_status).await {
        Ok(value) => value,
        Err(error) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"success": false, "error": error}))).into_response(),
    };
    let element_bearing = matches!(tab.as_str(), "stats" | "portals");
    let mut to_hide = Vec::new();
    let mut to_show = Vec::new();
    if element_bearing {
        let saved = if visible { caduceus_tab_visibility_lkg_read(&tab).await } else { None };
        if let Some(target) = facts.tabs.iter().find(|candidate| candidate.id == tab) {
            let is_visible = |id: &String| target.elements.iter().find(|element| &element.id == id)
                .and_then(|element| element.visibility).unwrap_or(true);
            if visible {
                let intersected: Vec<String> = saved.map(|saved| target.element_roster.iter()
                    .filter(|id| saved.contains(id)).cloned().collect()).unwrap_or_default();
                let desired = if !intersected.is_empty() {
                    Some(intersected)
                } else if iris::all_elements_hidden(target) {
                    Some(target.element_roster.clone())
                } else {
                    None
                };
                if let Some(desired) = desired {
                    to_hide = target.element_roster.iter().filter(|id| !desired.contains(id) && is_visible(id)).cloned().collect();
                    to_show = target.element_roster.iter().filter(|id| desired.contains(id) && !is_visible(id)).cloned().collect();
                }
            } else if iris::effective_tab_visible(target) {
                let prior_visible: Vec<String> = target.element_roster.iter().filter(|id| is_visible(id)).cloned().collect();
                if !prior_visible.is_empty() {
                    caduceus_tab_visibility_lkg_set(&state.attendance_cache, &headers, &tab, &prior_visible).await;
                }
            }
        }
    }
    if to_hide.iter().chain(&to_show).any(|id| id.is_empty() || id != id.trim() || id.contains(['.', '/', '\\'])) {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({
            "success": false,
            "error": "invalid-element-request",
        }))).into_response();
    }
    let mut next = facts.clone();
    for (elements, element_visible) in [(&to_hide, false), (&to_show, true)] {
        for element in elements {
            let path = format!("tabs.{tab}.visibility.elements.{element}");
            let persisted = caduceus_config_set(&state.attendance_cache, &headers, &path, serde_json::Value::Bool(element_visible)).await;
            if !persisted.ok {
                return caduceus_config_failure_response(persisted);
            }
            next = iris::apply_element_visibility(&next, &tab, element, element_visible);
        }
    }
    let visibility_path = format!("tabs.{tab}.visibility.tab");
    let persisted = caduceus_config_set(&state.attendance_cache, &headers, &visibility_path, serde_json::Value::Bool(visible)).await;
    if !persisted.ok {
        return caduceus_config_failure_response(persisted);
    }
    next = iris::apply_tab_visibility(&next, &tab, visible);
    if visible && element_bearing {
        caduceus_tab_visibility_lkg_clear(&state.attendance_cache, &headers, &tab).await;
    }
    if next.starred != facts.starred {
        let starred = caduceus_config_set(&state.attendance_cache, &headers, "tabs.starred", serde_json::Value::String(next.starred.clone())).await;
        if !starred.ok {
            return caduceus_config_failure_response(starred);
        }
    }
    pulse::poke(&state.stats_pulse, &state.xenia_status, pulse::PokeTopic::TabsChanged);
    if matches!(tab.as_str(), "stats" | "portals") {
        pulse::poke(&state.stats_pulse, &state.xenia_status, pulse::PokeTopic::ElementsChanged);
    }
    tab_bar_html_response_from_facts(&state.xenia_status, Session::Admin, &next).await
}


#[derive(Debug, Clone, Deserialize)]
pub(crate) struct TabBarFragmentQuery {
    active: Option<String>,
}

pub(crate) async fn tab_bar_fragment_route(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Query(query): Query<TabBarFragmentQuery>,
) -> impl IntoResponse {
    tab_bar_html_response_with_active(&state.xenia_status, session_projection_from_headers(&state.attendance_cache, &headers).await, query.active.as_deref()).await
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct CartridgeMutationRequest {
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    guest_class: String,
    #[serde(default)]
    admin_only: bool,
    #[serde(flatten)]
    _extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct XeniaTabRepoRequest {
    repo: String,
    #[serde(default)]
    admin_only: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct XeniaTabRemoveRequest { id: String }

fn cartridge_name_slug(name: &str) -> String {
   let mut slug = String::new();
   let mut separator = false;
   for ch in name.chars().flat_map(char::to_lowercase) {
       if ch.is_ascii_lowercase() || ch.is_ascii_digit() {
           if separator && !slug.is_empty() && slug.len() < 64 { slug.push('-'); }
           if slug.len() < 64 { slug.push(ch); }
           separator = false;
           if slug.len() == 64 { break; }
       } else {
           separator = true;
       }
   }
   slug.trim_end_matches('-').to_string()
}

async fn admin_tab_attendance(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap, route: &str) -> Result<MutationAttendance, CaduceusHttpReadback> {
   if session_from_headers(attendance_cache, headers).await != Session::Admin {
       return Err(mutation_refusal_readback(route, MutationRefusal { code: "caduceus-attendance-required".to_string(), status: 401 }));
   }
   mutation_authority(attendance_cache).authorize(&MutationRequestContext::from_headers(headers)).await
       .map_err(|refusal| mutation_refusal_readback(route, refusal))
}

async fn forward_tab_mutation(route: &str, body: serde_json::Value, attendance: &MutationAttendance) -> CaduceusHttpReadback {
   let door = match resolve_cartridge_door("POST", route).await {
       Ok(door) => door,
       Err(CartridgeRouteFailure::Unmapped) => return mutation_refusal_readback(route, MutationRefusal { code: "coronatio-caduceus-door-unmapped".to_string(), status: 0 }),
       Err(CartridgeRouteFailure::Unavailable) => return mutation_refusal_readback(route, MutationRefusal { code: "caduceus-doors-unavailable".to_string(), status: 0 }),
   };
   let timeout = match door.path.as_str() {
       "/api/v1/appliance/xenia-guest-register/verify-one-guest-xenos-manifest-admissible-without-writing-by-its-manifest-id" => Some(Duration::from_secs(60)),
       "/api/v1/appliance/xenia-guest-register/admit-one-guest-xenos-by-its-manifest-id" | "/api/v1/appliance/xenia-guest-register/uninstall-one-guest-xenos-and-drop-its-register-and-tab-rows-by-its-id" => Some(Duration::from_secs(330)),
       _ => None,
   };
   match timeout {
       Some(timeout) => caduceus_http_json_with_attendance_and_document_timeout(&door.method, &door.path, body, Some(&attendance.proof), Some(&attendance.document), timeout).await,
       None => caduceus_http_json_with_attendance_and_document(&door.method, &door.path, body, Some(&attendance.proof), Some(&attendance.document)).await,
   }
}

fn xenia_tab_response(readback: CaduceusHttpReadback) -> Response {
   let status = StatusCode::from_u16(readback.status)
       .unwrap_or_else(|_| mutation_response_status(&readback));
   (status, Json(readback.body)).into_response()
}

fn xenia_tab_refusal(readback: CaduceusHttpReadback) -> Response {
   let status = StatusCode::from_u16(readback.status).unwrap_or_else(|_| mutation_response_status(&readback));
   (status, Json(serde_json::json!({"ok": false, "firstMissingSignal": readback.first_missing_signal}))).into_response()
}

fn valid_xenia_repo(repo: &str) -> bool {
   let mut parts = repo.split('/');
   let valid_part = |part: &str| !part.is_empty() && part.bytes().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, b'.' | b'_' | b'-'));
   matches!((parts.next(), parts.next(), parts.next()), (Some(owner), Some(name), None) if valid_part(owner) && valid_part(name))
}

fn reduce_xenia_repo(input: &str) -> Result<String, (&'static str, &'static str)> {
   let foreign = ("That address is not on your HomeServer.", "Paste the repository's address from your HomeServer, like https://git.home.arpa/you/cartridge-weather.");
   let invalid = ("That address does not name a repository.", "Use the address of the repository itself, like https://git.home.arpa/you/cartridge-weather.");
   let input = input.trim();
   let repo = if let Some((_, rest)) = input.split_once("://") {
       let url = url::Url::parse(input).map_err(|_| invalid)?;
       // Inspect the original authority too: Url normalizes default ports and empty userinfo.
       let authority = rest.split(['/', '?', '#', '\\']).next().unwrap_or("");
       if !matches!(url.scheme(), "http" | "https")
           || url.host_str() != Some("git.home.arpa")
           || !url.username().is_empty() || url.password().is_some() || url.port().is_some()
           || authority.contains('@') || authority.contains(':')
       {
           return Err(foreign);
       }
       let mut parts = url.path_segments().ok_or(invalid)?;
       let owner = parts.next().ok_or(invalid)?;
       let name = parts.next().ok_or(invalid)?;
       format!("{}/{}", owner, name.strip_suffix(".git").unwrap_or(name))
   } else {
       input.to_string()
   };
   if valid_xenia_repo(&repo) { Ok(repo) } else { Err(invalid) }
}

pub(crate) async fn xenia_tabs_list_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
   if let Err(refusal) = admin_tab_attendance(&state.attendance_cache, &headers, "/api/v1/xenia-tabs").await { return xenia_tab_refusal(refusal); }
   let tabs: Vec<_> = build_tab_contracts(&registry_config_value().await, &state.xenia_status.status(true).await).await.into_iter()
       .filter(|tab| tab.xenia_entry.is_some())
       .map(|tab| {
           let entry = tab.xenia_entry.as_ref();
           let source = entry.and_then(|entry| entry.get("source"));
           let repo = source.and_then(|source| source.get("release_repo")).and_then(serde_json::Value::as_str).map(str::trim).filter(|s| !s.is_empty());
           let reference = source.and_then(|source| source.get("ref")).and_then(serde_json::Value::as_str).map(str::trim).filter(|s| !s.is_empty())
               .or(if repo.is_some() { Some("main") } else { None });
           let proved_at = tab.installed.as_ref().and_then(|installed| installed.get("proved_at"))
               .and_then(serde_json::Value::as_u64)
               .or_else(|| entry.and_then(|entry| entry.get("installed"))
                   .and_then(|installed| installed.get("proved_at")).and_then(serde_json::Value::as_u64));
           let installed_health = tab.installed.as_ref().and_then(|installed| installed.get("health")).and_then(serde_json::Value::as_str);
           let runtime_fact = |key| tab.runtime.as_ref().and_then(|runtime| runtime.get(key)).and_then(serde_json::Value::as_str);
           let health = if installed_health == Some("degraded") { installed_health } else { runtime_fact("health").or(installed_health) };
           serde_json::json!({
               "id": tab.id, "displayName": tab.display_name, "repo": repo, "ref": reference, "provedAt": proved_at,
               "health": health, "runtimeState": runtime_fact("state"), "currentness": runtime_fact("currentness"),
           })
       }).collect();
   (StatusCode::OK, Json(serde_json::json!({"tabs": tabs}))).into_response()
}

pub(crate) async fn xenia_tabs_validate_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(request): Json<XeniaTabRepoRequest>) -> Response {
   xenia_repo_mutation(&state, headers, request, "/api/v1/xenia/validate", false).await
}

pub(crate) async fn xenia_tabs_admit_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(request): Json<XeniaTabRepoRequest>) -> Response {
   xenia_repo_mutation(&state, headers, request, "/api/v1/xenia/admit", true).await
}

async fn xenia_repo_mutation(state: &AppState, headers: axum::http::HeaderMap, request: XeniaTabRepoRequest, route: &str, poke: bool) -> Response {
   let attendance = match admin_tab_attendance(&state.attendance_cache, &headers, route).await { Ok(attendance) => attendance, Err(refusal) => return xenia_tab_refusal(refusal) };
   let repo = match reduce_xenia_repo(&request.repo) {
       Ok(repo) => repo,
       Err((message, suggestion)) => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"ok": false, "firstMissingSignal": "xenia-tab-repo-invalid", "message": message, "suggestion": suggestion}))).into_response(),
   };
   let mut body = serde_json::json!({"source": {"release_repo": repo, "ref": "main"}});
   if let Some(admin_only) = request.admin_only {
       body["admin_only"] = serde_json::json!(admin_only);
   }
   let readback = forward_tab_mutation(route, body, &attendance).await;
   if poke && readback.ok { pulse::poke(&state.stats_pulse, &state.xenia_status, pulse::PokeTopic::TabsChanged); }
   if readback.status == 0 { return xenia_tab_refusal(readback); }
   xenia_tab_response(readback)
}

pub(crate) async fn xenia_tabs_remove_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(request): Json<XeniaTabRemoveRequest>) -> Response {
   xenia_remove_mutation(&state, headers, request).await
}

async fn xenia_remove_mutation(state: &AppState, headers: axum::http::HeaderMap, request: XeniaTabRemoveRequest) -> Response {
   let route = "/api/v1/xenia/remove";
   let attendance = match admin_tab_attendance(&state.attendance_cache, &headers, route).await { Ok(attendance) => attendance, Err(refusal) => return xenia_tab_refusal(refusal) };
   if !is_safe_tab_id(&request.id) {
       return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"ok": false, "firstMissingSignal": "xenia-tab-id-invalid"}))).into_response();
   }
   let readback = forward_tab_mutation(route, serde_json::json!({"id": request.id}), &attendance).await;
   if readback.ok { pulse::poke(&state.stats_pulse, &state.xenia_status, pulse::PokeTopic::TabsChanged); }
   if readback.status == 0 { return xenia_tab_refusal(readback); }
   xenia_tab_response(readback)
}

fn cartridge_proxy_response(readback: CaduceusHttpReadback) -> Response {
    let status = if readback.ok { StatusCode::OK } else { mutation_response_status(&readback) };
    (status, Json(serde_json::json!({"ok": readback.ok, "cartridges": readback.body, "firstMissingSignal": readback.first_missing_signal}))).into_response()
}

#[derive(Clone, Debug)]
struct CartridgeResolvedRoute {
    method: String,
    path: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CartridgeRouteFailure {
    Unmapped,
    Unavailable,
}

// Compatibility is deliberately confined to the already-live cartridge lane.
// A flat route advertisement supplies reachability, never attendance or admin rights.
async fn resolve_cartridge_door(method: &str, route: &str) -> Result<CartridgeResolvedRoute, CartridgeRouteFailure> {
    let advertised = match (method, route) {
        ("GET", "/api/v1/cartridges") => "/api/v1/appliance/guest-cartridge-registry/list-all-guest-cartridges-from-the-registry-file",
        ("POST", "/api/v1/cartridges/admit") => "/api/v1/appliance/guest-cartridge-registry/add-one-guest-cartridge-by-its-id",
        ("POST", "/api/v1/cartridges/remove") => "/api/v1/appliance/guest-cartridge-registry/remove-one-guest-cartridge-by-its-id",
        ("POST", "/api/v1/xenia/validate") => "/api/v1/appliance/xenia-guest-register/verify-one-guest-xenos-manifest-admissible-without-writing-by-its-manifest-id",
        ("POST", "/api/v1/xenia/admit") => "/api/v1/appliance/xenia-guest-register/admit-one-guest-xenos-by-its-manifest-id",
        ("POST", "/api/v1/xenia/remove") => "/api/v1/appliance/xenia-guest-register/uninstall-one-guest-xenos-and-drop-its-register-and-tab-rows-by-its-id",
        _ => return Err(CartridgeRouteFailure::Unmapped),
    };
    let readback = caduceus_http("POST", "/api/v1/appliance/caduceus-doors/read-the-door-route-list-of-the-active-profile").await;
    if !readback.ok {
        return Err(CartridgeRouteFailure::Unavailable);
    }
    if readback.body.get("schema").and_then(|value| value.as_str()) != Some("caduceus.doors.readback.v1")
        && !caduceus_receipt_matches_path(&readback.body, &readback.path)
    {
        return Err(CartridgeRouteFailure::Unavailable);
    }
    let Some(routes) = readback.body.get("routes").and_then(|value| value.as_array()) else {
        return Err(CartridgeRouteFailure::Unavailable);
    };
    if !routes.iter().any(|value| value.as_str() == Some(advertised)) {
        return Err(CartridgeRouteFailure::Unmapped);
    }
    Ok(CartridgeResolvedRoute {
        method: "POST".to_string(),
        path: advertised.to_string(),
    })
}

pub(crate) async fn cartridges_read_proxy_route() -> Response {
    let route = "/api/v1/cartridges";
    let readback = match resolve_cartridge_door("GET", route).await {
        Ok(door) => caduceus_http(&door.method, &door.path).await,
        Err(CartridgeRouteFailure::Unmapped) => mutation_refusal_readback(route, MutationRefusal { code: "coronatio-caduceus-door-unmapped".to_string(), status: 0 }),
        Err(CartridgeRouteFailure::Unavailable) => mutation_refusal_readback(route, MutationRefusal { code: "caduceus-doors-unavailable".to_string(), status: 0 }),
    };
    cartridge_proxy_response(readback)
}

pub(crate) async fn cartridges_admit_proxy_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(request): Json<CartridgeMutationRequest>) -> Response {
    cartridge_mutation_proxy_response(&state, headers, "/api/v1/cartridges/admit", request, true).await
}

pub(crate) async fn cartridges_remove_proxy_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(request): Json<CartridgeMutationRequest>) -> Response {
    cartridge_mutation_proxy_response(&state, headers, "/api/v1/cartridges/remove", request, false).await
}

async fn cartridge_mutation_proxy_response(state: &AppState, headers: axum::http::HeaderMap, route: &str, request: CartridgeMutationRequest, admitting: bool) -> Response {
    let attendance = match admin_tab_attendance(&state.attendance_cache, &headers, route).await {
        Ok(attendance) => attendance,
        Err(refusal) => return cartridge_proxy_response(refusal),
    };
    let id = if admitting { cartridge_name_slug(&request.title) } else { normalize_tab_id(&request.id) };
    if admitting && id.is_empty() {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"ok": false, "firstMissingSignal": "cartridge-name-has-no-letters"}))).into_response();
    }
    let valid = is_safe_tab_id(&id) && (!admitting || (!request.title.trim().is_empty() && safe_cartridge_url(&request.url).is_some() && request.guest_class == "iframe"));
    if !valid {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"ok": false, "firstMissingSignal": "invalid-cartridge-request"}))).into_response();
    }
    // Caduceus admits strict raw Json<Cartridge> / Json<CartridgeRemoveBody>
    // bodies here, not a caduceus.staff.v1 envelope. Coronatio may tolerate
    // flattened browser extras, but this seam never forwards them upstream.
    let mut body = serde_json::json!({"id": id});
    if admitting {
        body["title"] = serde_json::json!(request.title.trim());
        body["url"] = serde_json::json!(request.url);
        body["guest_class"] = serde_json::json!("iframe");
        body["admin_only"] = serde_json::json!(request.admin_only);
    }
    let readback = forward_tab_mutation(route, body, &attendance).await;
    if readback.ok { pulse::poke(&state.stats_pulse, &state.xenia_status, pulse::PokeTopic::TabsChanged); }
    cartridge_proxy_response(readback)
}

async fn tab_bar_html_response_from_facts(xenia_status: &XeniaStatusService, session: Session, facts: &IrisFacts) -> Response {
    let body = render_plan_tabbar_projection_from_facts(xenia_status, facts, session, None).await;
    let mut response = (StatusCode::OK, Html(body)).into_response();
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(CROWN_CONTENT_SECURITY_POLICY));
    response
}

async fn tab_bar_html_response_with_active(xenia_status: &XeniaStatusService, session: Session, active: Option<&str>) -> Response {
    let body = render_plan_tabbar_fragment_with_active(xenia_status, session, active).await;
    let mut response = (StatusCode::OK, Html(body)).into_response();
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(CROWN_CONTENT_SECURITY_POLICY));
    response
}

pub(crate) async fn load_homeserver_json_sync() -> Result<(String, serde_json::Value), String> {
    let readback = caduceus_http_json(
        "POST",
        "/api/v1/appliance/household-config/read-the-whole-public-household-config",
        serde_json::json!({}),
        None,
    ).await;
    if !readback.ok {
        if readback.first_missing_signal == "caduceus-household-config-missing" {
            return Err(format!("appliance config unreadable at {}: {}", APPLIANCE_CONFIG_JSON, std::io::Error::from_raw_os_error(2)));
        }
        return Err(format!("/etc/appliance/config.json unreadable: {}", readback.first_missing_signal));
    }
    let path = readback.body.get("path").and_then(serde_json::Value::as_str)
        .ok_or_else(|| "/etc/appliance/config.json invalid: missing path".to_string())?;
    let document = readback.body.get("document").cloned()
        .ok_or_else(|| "/etc/appliance/config.json invalid: missing document".to_string())?;
    Ok((path.to_string(), document))
}

async fn load_homeserver_json() -> Result<(String, serde_json::Value), String> {
    load_homeserver_json_sync().await
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ApplianceCartridgeRegistry {
    #[serde(default, alias = "rows")]
    cartridges: Vec<ApplianceCartridge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ApplianceCartridge {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) url: String,
    guest_class: String,
    admin_only: bool,
}

pub(crate) fn safe_cartridge_url(raw: &str) -> Option<String> {
    let parsed = url::Url::parse(raw).ok()?;
    matches!(parsed.scheme(), "http" | "https").then(|| raw.to_string())
}

pub(crate) async fn load_appliance_cartridges() -> Vec<ApplianceCartridge> {
    read_appliance_cartridges().await.unwrap_or_default()
}

pub(crate) async fn read_appliance_cartridges() -> Option<Vec<ApplianceCartridge>> {
    let path = "/api/v1/appliance/guest-cartridge-registry/list-all-guest-cartridges-from-the-registry-file";
    let readback = caduceus_http_json("POST", path, serde_json::json!({}), None).await;
    if !readback.ok || !caduceus_receipt_matches_path(&readback.body, path) { return None; }
    let registry = serde_json::from_value::<ApplianceCartridgeRegistry>(readback.body).ok()?;
    let mut seen = BTreeSet::new();
    Some(registry.cartridges.into_iter().filter_map(|mut cartridge| {
        cartridge.id = normalize_tab_id(&cartridge.id);
        cartridge.title = cartridge.title.trim().to_string();
        cartridge.url = safe_cartridge_url(&cartridge.url)?;
        (is_safe_tab_id(&cartridge.id) && !cartridge.title.is_empty() && cartridge.guest_class == "iframe" && seen.insert(cartridge.id.clone())).then_some(cartridge)
    }).collect())
}

pub(crate) async fn appliance_cartridge(tab_id: &str) -> Option<ApplianceCartridge> {
    load_appliance_cartridges().await.into_iter().find(|cartridge| cartridge.id == tab_id)
}

pub(crate) async fn registry_config_value() -> serde_json::Value {
    load_homeserver_json_sync().await.map(|(_, value)| value).unwrap_or_else(|_| serde_json::json!({}))
}

pub(crate) fn registry_starred(value: &serde_json::Value) -> &str {
    value.get("tabs").and_then(|tabs| tabs.get("starred")).and_then(serde_json::Value::as_str).unwrap_or("stats")
}

// One composition point; execution routing and discovery belong to R1.
pub(crate) async fn build_tab_contracts(value: &serde_json::Value, status: &serde_json::Value) -> Vec<CoronatioTabContract> {
    build_tab_contracts_from_inputs(value, status, &load_appliance_cartridges().await)
}

pub(crate) fn build_tab_contracts_from_inputs(value: &serde_json::Value, status: &serde_json::Value, cartridges: &[ApplianceCartridge]) -> Vec<CoronatioTabContract> {
    let mut tabs = native_tab_contracts();
    let next_order = tabs.iter().map(|tab| tab.order).max().unwrap_or(0) + 1;
    for (offset, cartridge) in cartridges.iter().enumerate() {
        if tabs.iter().any(|tab| tab.id == cartridge.id) { continue; }
        tabs.push(CoronatioTabContract { id: cartridge.id.clone(), display_name: cartridge.title.clone(), order: next_order + offset as i64, enabled: true, admin_only: cartridge.admin_only, visibility: TabVisibility::default(), install_mode: InstallMode::DynamicCartridge, route: format!("/#{}", cartridge.id), state_route: format!("/admit/{}", cartridge.id), data: None, kind: None, client_class: None, transport: None, granted: None, installed: None, discovered: None, listeners: None, runtime: None, xenia_entry: None });
    }
    if let Some(tabs_obj) = value.get("tabs").and_then(serde_json::Value::as_object) {
        if let Some(xenoi) = status.get("xenoi").and_then(serde_json::Value::as_object) {
            for (id, entry) in xenoi {
                // Pending entries and dangling presentation rows are not guests.
                if !is_safe_tab_id(id) || !entry.is_object()
                    || entry.get("id").is_some_and(|entry_id| entry_id.as_str() != Some(id.as_str()))
                    || !tabs_obj.get(id).is_some_and(serde_json::Value::is_object)
                    || tabs.iter().any(|tab| &tab.id == id) { continue; }
                let runtime = status.get("runtime").and_then(|runtime| runtime.get(id)).cloned();
                tabs.push(CoronatioTabContract {
                    id: id.clone(), display_name: id.clone(), order: 100,
                    enabled: entry.get("enabled").and_then(serde_json::Value::as_bool).unwrap_or(true),
                    admin_only: false, visibility: TabVisibility::default(),
                    install_mode: InstallMode::DynamicCartridge,
                    route: format!("/#{id}"), state_route: format!("/admit/{id}"),
                    data: None,
                    kind: entry.get("kind").cloned(),
                    client_class: entry.get("client_class").cloned(),
                    transport: entry.get("transport").cloned(),
                    granted: entry.get("granted").cloned(),
                    installed: entry.get("installed").cloned(),
                    discovered: entry.get("discovered").cloned(),
                    listeners: runtime.as_ref().and_then(|runtime| runtime.get("listeners")).or_else(|| entry.get("listeners")).cloned(),
                    runtime,
                    // Unknown additive execution facts survive for R1.
                    xenia_entry: Some(entry.clone()),
                });
            }
        }
        for tab in tabs.iter_mut() {
            let Some(raw) = tabs_obj.get(&tab.id) else { continue; };
            if tab.xenia_entry.is_some() {
                let config = raw.get("config");
                let presentation = |key: &str| raw.get(key).or_else(|| config.and_then(|config| config.get(key)));
                if let Some(name) = presentation("displayName").and_then(serde_json::Value::as_str) { tab.display_name = name.to_string(); }
                if let Some(order) = presentation("order").and_then(serde_json::Value::as_i64) { tab.order = order; }
                if let Some(admin_only) = presentation("adminOnly").and_then(serde_json::Value::as_bool) { tab.admin_only = admin_only; }
                if let Some(enabled) = config.and_then(|config| config.get("isEnabled")).and_then(serde_json::Value::as_bool) { tab.enabled &= enabled; }
            } else if let Some(config) = raw.get("config").and_then(serde_json::Value::as_object) {
                // Keep native and cartridges.json presentation behavior unchanged.
                if let Some(name) = config.get("displayName").and_then(serde_json::Value::as_str) { tab.display_name = name.to_string(); }
                if let Some(enabled) = config.get("isEnabled").and_then(serde_json::Value::as_bool) { tab.enabled = enabled; }
                if let Some(admin_only) = config.get("adminOnly").and_then(serde_json::Value::as_bool) { tab.admin_only = admin_only; }
            }
            tab.data = raw.get("data").cloned();
            if tab.xenia_entry.is_some() && xenia_discovery::health_degraded(&tab.id) {
                match tab.installed.as_mut() {
                    Some(serde_json::Value::Object(installed)) => {
                        installed.insert("health".to_string(), serde_json::Value::String("degraded".to_string()));
                    }
                    Some(serde_json::Value::Null) | None => {
                        tab.installed = Some(serde_json::json!({"health": "degraded"}));
                    }
                    Some(_) => {}
                }
            }
            if let Some(visibility) = raw.get("visibility").and_then(serde_json::Value::as_object) {
                if let Some(visible) = visibility.get("tab").and_then(serde_json::Value::as_bool) { tab.visibility.tab = visible; }
                if let Some(elements) = visibility.get("elements").and_then(serde_json::Value::as_object) {
                    tab.visibility.elements = elements.iter().filter_map(|(id, v)| v.as_bool().map(|visible| { let canonical = if tab.id == "stats" { canonical_stats_element_id(id) } else { id.as_str() }; (canonical.to_string(), visible) })).collect();
                }
            }
        }
    }
    tabs.sort_by(|left, right| left.order.cmp(&right.order).then(left.id.cmp(&right.id)));
    tabs
}

async fn favorite_manifest_from_homeserver(xenia_status: &XeniaStatusService, value: &serde_json::Value) -> Result<FavoriteManifest, String> {
    let tabs_obj = value
        .get("tabs")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(|| "/etc/appliance/config.json missing tabs object".to_string())?;
    let facts = iris_facts_from_homeserver_value(xenia_status, value).await;
    let starred_tab = match iris::plan(&facts, Session::Guest).starred {
        StarTarget::Tab(id) => id,
        StarTarget::Fallback => "fallback".to_string(),
    };
    let mut tabs = Vec::new();
    for (id, tab) in tabs_obj {
        if id == "starred" || !is_safe_tab_id(id) {
            continue;
        }
        let config = tab.get("config").and_then(serde_json::Value::as_object);
        let visibility = tab.get("visibility").and_then(serde_json::Value::as_object);
        let configured_visible = visibility
            .and_then(|v| v.get("tab"))
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(true);
        let enabled = config
            .and_then(|c| c.get("isEnabled"))
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(true);
        let admin_only = config
            .and_then(|c| c.get("adminOnly"))
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false);
        let display_name = config
            .and_then(|c| c.get("displayName"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or(id)
            .to_string();
        tabs.push(FavoriteTabManifest {
            id: id.to_string(),
            display_name,
            starred: id == &starred_tab,
            visible: facts.tabs.iter().find(|fact| fact.id == *id)
                .map(|fact| fact.is_enabled && iris::effective_tab_visible(fact))
                .unwrap_or(configured_visible && enabled),
            admin_only,
        });
    }
    tabs.sort_by(|a, b| a.id.cmp(&b.id));
    let manifest = FavoriteManifest {
        schema: "coronatio.favorite-manifest.v1".to_string(),
        starred_tab,
        tabs,
    };
    validate_favorite_manifest(&manifest)?;
    Ok(manifest)
}

async fn load_favorite_manifest(xenia_status: &XeniaStatusService) -> Result<(String, FavoriteManifest), String> {
    let (source, value) = load_homeserver_json().await?;
    let manifest = favorite_manifest_from_homeserver(xenia_status, &value).await?;
    Ok((source, manifest))
}

fn validate_favorite_manifest(manifest: &FavoriteManifest) -> Result<(), String> {
    if manifest.schema != "coronatio.favorite-manifest.v1" { return Err(format!("unexpected favorite manifest schema {}", manifest.schema)); }
    let mut starred_count = 0;
    for tab in &manifest.tabs {
        if !is_safe_tab_id(&tab.id) { return Err(format!("favorite tab id {} is not forward-safe", tab.id)); }
        if tab.starred { starred_count += 1; }
        if tab.starred != (tab.id == manifest.starred_tab) { return Err(format!("favorite manifest star flag disagrees with configured starred tab {}", manifest.starred_tab)); }
    }
    if starred_count > 1 { return Err(format!("favorite manifest must carry at most one starred tab, found {}", starred_count)); }
    Ok(())
}

pub(crate) async fn load_iris_facts(xenia_status: &XeniaStatusService) -> Result<(String, IrisFacts), String> {
    let (source, value) = load_homeserver_json().await?;
    Ok((source, iris_facts_from_homeserver_value(xenia_status, &value).await))
}

pub(crate) fn canonical_stats_element_id(id: &str) -> &str {
    match id {
        "network" => "network-chart",
        "memory" => "memory-usage",
        "process-list" => "process-usage",
        canonical => canonical,
    }
}

pub(crate) async fn iris_facts_from_homeserver_value(xenia_status: &XeniaStatusService, value: &serde_json::Value) -> IrisFacts {
    iris::from_coronatio_contracts(&build_tab_contracts(value, &xenia_status.status(true).await).await, registry_starred(value))
}

pub(crate) fn caduceus_config_failure_response(readback: CaduceusHttpReadback) -> Response {
    let status = mutation_response_status(&readback);
    (status, Json(serde_json::json!({
        "success": false,
        "firstMissingSignal": readback.first_missing_signal,
        "caduceus": readback,
    }))).into_response()
}

pub(crate) async fn themes_route() -> impl IntoResponse {
    match load_theme_catalog().await {
        Ok(catalog) => Json(catalog).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "schema": "coronatio.theme-catalog.error.v1",
                "ok": false,
                "error": error,
                "expected": "/etc/appliance/config.json global.theme.name",
            })),
        )
            .into_response(),
    }
}

async fn load_theme_catalog() -> Result<ThemeCatalogResponse, String> {
    let (source, value) = load_homeserver_json().await?;
    theme_catalog_response(&source, &value)
}

pub(crate) fn theme_catalog_response(source: &str, value: &serde_json::Value) -> Result<ThemeCatalogResponse, String> {
    let default = value
        .get("global")
        .and_then(|global| global.get("theme"))
        .and_then(|theme| theme.get("name"))
        .and_then(serde_json::Value::as_str);
    let catalog = firmware_theme_catalog(default)?;
    validate_theme_catalog(&catalog)?;
    Ok(ThemeCatalogResponse {
        schema: "coronatio.theme-catalog.response.v1".to_string(),
        source: format!("{} global.theme.name; firmware catalog", source),
        default: catalog.default,
        required: REQUIRED_THEME_KEYS.iter().map(|key| (*key).to_string()).collect(),
        themes: catalog.themes,
    })
}

const FIRMWARE_THEME_CATALOG: &str = xenia_kit::style::THEME_CATALOG;

fn firmware_theme_catalog(default: Option<&str>) -> Result<ThemeCatalog, String> {
    let mut catalog: ThemeCatalog = serde_json::from_str(FIRMWARE_THEME_CATALOG)
        .map_err(|error| format!("parse embedded firmware theme catalog: {error}"))?;
    if let Some(name) = default.filter(|name| catalog.themes.contains_key(*name)) {
        catalog.default = name.to_string();
    }
    Ok(catalog)
}

fn validate_theme_catalog(catalog: &ThemeCatalog) -> Result<(), String> {
    if catalog.schema != "coronatio.theme-catalog.v1" {
        return Err(format!("unexpected theme catalog schema {}", catalog.schema));
    }
    if catalog.themes.is_empty() {
        return Err("theme catalog has no themes".to_string());
    }
    if !catalog.themes.contains_key(&catalog.default) {
        return Err(format!("default theme {} is absent", catalog.default));
    }
    for (name, theme) in &catalog.themes {
        if name.trim().is_empty() || !name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') {
            return Err(format!("theme name {} is not forward-safe", name));
        }
        for key in REQUIRED_THEME_KEYS {
            let value = theme
                .get(*key)
                .ok_or_else(|| format!("theme {} missing key {}", name, key))?;
            if value.trim().is_empty() {
                return Err(format!("theme {} key {} is empty", name, key));
            }
        }
    }
    Ok(())
}
