use crate::bands::iris;
use crate::bands::contracts::{
    AdminSessionReadback, CaduceusMembrane, CoronatioTabContract, CrownPane, FallbackReadback,
    InstallLanePolicy, InstallMode, LanePolicyReadback, RegistryReadback, StartupReadback,
    TabManifest, TabTopicContract, TabVisibility, TopicCatalogReadback, ValidationRule,
};
use crate::bands::iris::{RenderState, Session};
use crate::bands::routes::{
    build_tab_contracts, registry_config_value, registry_starred, xenia_status,
};
use crate::bands::shell::is_safe_tab_id;
use super::session_topics_frontend::{admin_topic_contracts, core_topic_contracts};
use super::stats_tabbar::load_iris_facts_sync;

pub(crate) fn native_crown_panes() -> Vec<CrownPane> {
    vec![
        CrownPane {
            id: "admin".to_string(),
            title: "Admin".to_string(),
            role: "session and crown policy".to_string(),
            summary: "PIN depth, capability posture, install receipts, and controlled mutation entrypoints.".to_string(),
            order: 0,
            admin_only: true,
            install_mode: InstallMode::FirstPartyNative,
            route: "/#admin".to_string(),
            state_route: "/api/panes/admin".to_string(),
        },
        CrownPane {
            id: "portals".to_string(),
            title: "Portals".to_string(),
            role: "service ingress".to_string(),
            summary: "Admitted HOMESERVER services, local ingress, remote ingress, and service currentness.".to_string(),
            order: 10,
            admin_only: false,
            install_mode: InstallMode::FirstPartyNative,
            route: "/#portals".to_string(),
            state_route: "/api/panes/portals".to_string(),
        },
        CrownPane {
            id: "upload".to_string(),
            title: "Upload".to_string(),
            role: "file ingress".to_string(),
            summary: "Safe file admission into HOMESERVER storage with policy and receipt readbacks.".to_string(),
            order: 20,
            admin_only: false,
            install_mode: InstallMode::FirstPartyNative,
            route: "/#upload".to_string(),
            state_route: "/api/panes/upload".to_string(),
        },
        CrownPane {
            id: "stats".to_string(),
            title: "Stats".to_string(),
            role: "machine telemetry".to_string(),
            summary: "System load, service health, storage posture, and later SSE live readback.".to_string(),
            order: 30,
            admin_only: false,
            install_mode: InstallMode::FirstPartyNative,
            route: "/#stats".to_string(),
            state_route: "/api/stats".to_string(),
        },
        CrownPane {
            id: "backblaze".to_string(),
            title: "Backups".to_string(),
            role: "backup service tab".to_string(),
            summary: "Backup jobs, schedules and recent runs.".to_string(),
            order: 40,
            admin_only: true,
            install_mode: InstallMode::FirstPartyNative,
            route: "/#backblaze".to_string(),
            state_route: "/api/panes/backblaze".to_string(),
        },

        CrownPane {
            id: "linker".to_string(),
            title: "Linker".to_string(),
            role: "hardlink admission".to_string(),
            summary: "Admin-attended source selection, destination review, and Caduceus-backed hardlink deployment.".to_string(),
            order: 70,
            admin_only: true,
            install_mode: InstallMode::FirstPartyNative,
            route: "/#linker".to_string(),
            state_route: "/admit/linker".to_string(),
        },
        CrownPane {
            id: "devices".to_string(),
            title: "Devices".to_string(),
            role: "device roster".to_string(),
            summary: "Every device the house knows, one tile each; a tap opens its window.".to_string(),
            order: 79,
            admin_only: true,
            install_mode: InstallMode::FirstPartyNative,
            route: "/#devices".to_string(),
            state_route: "/api/panes/devices".to_string(),
        },

    ]
}

pub(crate) fn default_enabled() -> bool {
    true
}

pub(crate) fn validate_tab_manifest(manifest: &TabManifest) -> Result<(), String> {
    if !is_safe_tab_id(&manifest.id) {
        return Err("id must be lowercase hyphen-case ascii".to_string());
    }
    if manifest.title.trim().is_empty() {
        return Err("title must be present".to_string());
    }
    if manifest.install_mode == InstallMode::FirstPartyNative {
        return Err(
            "first-party-native panes are compiled crown law, not user cartridge manifests"
                .to_string(),
        );
    }
    if manifest.order < 0 {
        return Err("order must be non-negative".to_string());
    }
    if manifest.route_prefix.is_empty() {
        return Err("routePrefix must be present".to_string());
    }
    let expected = format!("/api/tabs/{}", manifest.id);
    if manifest.route_prefix != expected {
        return Err(format!("routePrefix must equal {expected}"));
    }
    if manifest.static_dir.contains("..") || manifest.static_dir.starts_with('/') {
        return Err("staticDir must be relative and stay inside the tab root".to_string());
    }
    Ok(())
}

pub(crate) async fn registry_readback() -> RegistryReadback {
    let value = registry_config_value().await;
    let native_tab_contracts = build_tab_contracts(&value, &xenia_status(true).await).await;
    let facts = iris::from_coronatio_contracts(&native_tab_contracts, registry_starred(&value));
    RegistryReadback {
        schema: "coronatio.registry.v1".to_string(),
        source_contract: "/etc/appliance/config.json tabs{} presentation + native crown panes + /etc/appliance/cartridges.json legacy lane + Caduceus GET /api/v1/xenia/status paired execution facts".to_string(),
        starred_tab: registry_starred(&value).to_string(),
        default_route_tab: iris::initial_tab(&iris::plan(&facts, Session::Guest)),
        force_tab_bar_visibility: false,
        visible_tabs_user: visible_tab_ids(&native_tab_contracts, false),
        visible_tabs_admin: visible_tab_ids(&native_tab_contracts, true),
        validation_rules: registry_validation_rules(),
        native_tab_contracts,
    }
}

pub(crate) fn native_tab_contracts() -> Vec<CoronatioTabContract> {
    native_crown_panes()
        .into_iter()
        .map(|pane| {
            let visibility = TabVisibility::default();
            CoronatioTabContract {
                id: pane.id.clone(),
                display_name: pane.title.clone(),
                order: pane.order,
                enabled: true,
                admin_only: pane.admin_only,
                visibility,
                install_mode: pane.install_mode,
                route: pane.route,
                state_route: pane.state_route,
                data: None,
                kind: None,
                client_class: None,
                transport: None,
                granted: None,
                installed: None,
                discovered: None,
                listeners: None,
                runtime: None,
                xenia_entry: None,
            }
        })
        .collect()
}

fn visible_tab_ids(tabs: &[CoronatioTabContract], is_admin: bool) -> Vec<String> {
    let facts = iris::from_coronatio_contracts(tabs, "stats");
    iris::plan(&facts, registry_session(is_admin))
        .tabs
        .into_iter()
        .filter(|grant| grant.tab_id != "fallback")
        .map(|grant| grant.tab_id)
        .collect()
}

fn selectable_tab_ids(tabs: &[CoronatioTabContract], is_admin: bool) -> Vec<String> {
    let facts = iris::from_coronatio_contracts(tabs, "stats");
    iris::plan(&facts, registry_session(is_admin))
        .tabs
        .into_iter()
        .filter(|grant| grant.tab_id != "fallback" && grant.state == RenderState::Visible)
        .map(|grant| grant.tab_id)
        .collect()
}

fn eligible_starred_tab_ids(tabs: &[CoronatioTabContract]) -> Vec<String> {
    let facts = iris::from_coronatio_contracts(tabs, "stats");
    iris::plan(&facts, Session::Admin)
        .tabs
        .into_iter()
        .filter(|grant| grant.star_eligible)
        .map(|grant| grant.tab_id)
        .collect()
}

fn registry_session(is_admin: bool) -> Session {
    if is_admin {
        Session::Admin
    } else {
        Session::Guest
    }
}

fn registry_validation_rules() -> Vec<ValidationRule> {
    vec![
        ValidationRule { field: "id".to_string(), rule: "lowercase ascii letters, digits, and hyphen only; @ is normalized away before lookup".to_string() },
        ValidationRule { field: "displayName/title".to_string(), rule: "human visible title is required".to_string() },
        ValidationRule { field: "visibility.tab".to_string(), rule: "regular users see only enabled visible non-admin tabs; admin sessions render enabled non-fallback tabs, including hidden regular tabs as restorable rows and admin-only tabs".to_string() },
        ValidationRule { field: "order".to_string(), rule: "non-negative sort key; ties sort by tab id for deterministic recovery".to_string() },
        ValidationRule { field: "starred".to_string(), rule: "default route pointer; invalid, disabled, hidden, admin-only, or fallback resolves to first visible non-admin tab then fallback".to_string() },
        ValidationRule { field: "installMode".to_string(), rule: "dynamic-cartridge for runtime tabs, source-injection-recompile for trusted source lanes, first-party-native only for compiled crown panes".to_string() },
    ]
}

pub(crate) async fn initial_tab(connection_ok: bool, forced_tab: Option<&str>, is_admin: bool) -> String {
    if !connection_ok {
        return "fallback".to_string();
    }
    let facts = load_iris_facts_sync().await;
    let plan = iris::plan(&facts, registry_session(is_admin));
    let selectable = plan.tabs.iter().filter(|grant| grant.state == RenderState::Visible).map(|grant| grant.tab_id.clone()).collect::<Vec<_>>();
    if let Some(tab) = forced_tab {
        let normalized = normalize_tab_id(tab);
        if selectable.iter().any(|candidate| candidate == &normalized) {
            return normalized;
        }
    }
    iris::initial_tab(&plan)
}

pub(crate) async fn startup_readback() -> StartupReadback {
    StartupReadback {
        schema: "coronatio.startup.v1".to_string(),
        phases: vec!["idle", "loading-config", "connecting-events", "app-ready", "fallback", "error"]
            .into_iter()
            .map(String::from)
            .collect(),
        current_phase: "app-ready".to_string(),
        connection_status: "snapshot-only-ready".to_string(),
        initial_tab: initial_tab(true, None, false).await,
        default_route_law: "forced tab wins; failed connection uses fallback; valid visible starred tab wins; else first visible tab by order; else fallback".to_string(),
        fallback_tab: "fallback".to_string(),
        tab_bar_law: "admin sessions show the tab bar; regular sessions show it when more than two tabs are visible unless forceTabBarVisibility overrides".to_string(),
    }
}

pub(crate) fn lane_policy_readback() -> LanePolicyReadback {
    LanePolicyReadback {
        schema: "coronatio.lane-policy.v1".to_string(),
        policies: vec![
            InstallLanePolicy { install_mode: InstallMode::DynamicCartridge, success_contract: "manifest validates, staticDir remains inside tab root, optional service health is read separately, routePrefix is /api/tabs/<id>".to_string(), failure_contract: "missing manifest/static asset/service health yields tab-local error and fallback recovery candidate, not host failure".to_string(), recovery_contract: "choose next visible accessible tab; if none, activate fallback receipt".to_string() },
            InstallLanePolicy { install_mode: InstallMode::SourceInjectionRecompile, success_contract: "trusted package injects declared source, host rebuilds, cargo fmt/test/build passes, and this house's internal review pipeline admits source".to_string(), failure_contract: "compile/test/admission failure rejects the package and preserves previous admitted host".to_string(), recovery_contract: "keep old host binary standing; emit source-injection failure receipt".to_string() },
            InstallLanePolicy { install_mode: InstallMode::FirstPartyNative, success_contract: "pane is compiled into Coronatio and present in native registry".to_string(), failure_contract: "native pane missing is a build/test failure, not a runtime cartridge problem".to_string(), recovery_contract: "fallback pane remains reachable while source repair proceeds through this house's internal review pipeline".to_string() },
        ],
    }
}

pub(crate) fn fallback_readback() -> FallbackReadback {
    FallbackReadback {
        schema: "coronatio.fallback.v1".to_string(),
        safe_pane: "fallback".to_string(),
        activation_reasons: vec![
            "connection_failed",
            "startup_timeout",
            "no_visible_tabs",
            "module_load_error",
            "invalid_native_pane",
            "critical_startup_error",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        recovery_sequence: vec![
            "classify reason",
            "preserve previous active tab in receipt",
            "choose starred visible tab if lawful",
            "choose first visible accessible tab",
            "activate fallback when no lawful pane exists",
            "emit recovery receipt",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        receipt_fields: vec![
            "schema",
            "reason",
            "previousTab",
            "candidateTab",
            "selectedTab",
            "connectionStatus",
            "startupPhase",
            "timestamp",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
    }
}

pub(crate) fn normalize_tab_id(tab_id: &str) -> String {
    tab_id.strip_prefix('@').unwrap_or(tab_id).to_string()
}

fn admin_session_readback() -> AdminSessionReadback {
    AdminSessionReadback {
        schema: "coronatio.admin.session.v1".to_string(),
        pin_validation: "POST /api/v1/attendance/open proxies one PIN presentation to Caduceus for the current document".to_string(),
        session_timeout_seconds: 30 * 60,
        keepalive_route: "/api/v1/attendance/validate".to_string(),
        logout_route: "/api/v1/attendance/invalidate".to_string(),
        token_header: "x-caduceus-attendance document proof".to_string(),
        token_policy: vec![
            "tokens are generated from random bytes, timestamp, and uuid".to_string(),
            "token expiry refreshes on validation".to_string(),
            "logout invalidates the token".to_string(),
            "PIN fallback compatibility is retired behind Caduceus before privileged mutation".to_string(),
        ],
        caduceus_membrane: CaduceusMembrane {
            schema: "coronatio.caduceus.membrane.v1".to_string(),
            privileged_mutations: vec![
                "pin change".to_string(),
                "service restart".to_string(),
                "legacy-installer/source installation".to_string(),
                "disk/vault/key operations".to_string(),
            ],
            coronatio_role: "session readback, capability request shaping, and non-secret UI state".to_string(),
            caduceus_role: "privileged host mutation, token mint/refresh, command execution, and mutation receipts".to_string(),
            first_missing_signal: "live Caduceus admin token minting endpoint not wired".to_string(),
        },
    }
}

pub(crate) fn topic_catalog_readback() -> TopicCatalogReadback {
    TopicCatalogReadback {
        schema: "coronatio.topic-catalog.v1".to_string(),
        transport: "SSE EventSource plus POST renew".to_string(),
        stream_policy: "open a pane stream only while the pane is active and document is visible; core topics stay independent of active pane".to_string(),
        renew_policy: "client renews a stream id before the 30s lease expires; expired streams emit pulse.expired and close".to_string(),
        core_topics: core_topic_contracts(),
        admin_topics: admin_topic_contracts(),
        tab_topics: vec![
            TabTopicContract {
                pane_id: "stats".to_string(),
                topics: vec!["tabs.changed".to_string()],
                event_route: "/api/stats/pulse".to_string(),
                renew_route: "/api/stats/pulse/renew".to_string(),
                lifecycle: "active pane + visible document".to_string(),
            },
            TabTopicContract { pane_id: "upload".to_string(), topics: vec![], event_route: "snapshot-only".to_string(), renew_route: "snapshot-only".to_string(), lifecycle: "no live stream yet".to_string() },
            TabTopicContract { pane_id: "portals".to_string(), topics: vec![], event_route: "snapshot-only".to_string(), renew_route: "snapshot-only".to_string(), lifecycle: "no live stream yet".to_string() },
        ],
    }
}
