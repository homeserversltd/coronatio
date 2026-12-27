pub(crate) use registry_startup::default_enabled;
#[path = "registry-startup.rs"]
mod registry_startup;
#[path = "session-topics-frontend.rs"]
mod session_topics_frontend;
#[path = "service-installer.rs"]
mod service_installer;
#[path = "stats-tabbar.rs"]
mod stats_tabbar;
#[path = "element-fragments.rs"]
mod element_fragments;

pub(crate) use element_fragments::{
    default_element_grant_from_facts, element_fragment_route, element_visibility_route,
    portal_kind_explain_route, portals_elements_fragment_route,
    render_guest_shell_stats_elements, render_stats_elements_fragment,
    stats_elements_fragment_route, update_mode_guide_route, your_own_tab_link_route,
};
pub(crate) use registry_startup::{
    fallback_readback, lane_policy_readback, native_crown_panes, native_tab_contracts,
    normalize_tab_id, registry_readback, startup_readback, topic_catalog_readback,
    validate_tab_manifest,
};
pub(crate) use service_installer::{
    boundary_readback, stats_caduceus_snapshot, stats_history, stats_snapshot,
};
pub(crate) use session_topics_frontend::{frontend_storage_readback, monitor_pulse_readback};
pub(crate) use stats_tabbar::{
    caduceus_admin_service_state, invalidate_shell_presentation, invalidate_stats_identity_roster_cache,
    load_iris_facts_cached_status_sync, load_iris_facts_sync,
    render_admin_service_card_result_html, render_plan_tabbar,
    render_plan_tabbar_fragment_with_active, render_plan_tabbar_projection_from_facts,
    shell_presentation, ShellPresentation, stats_identity_roster_cached, stats_kea_leases_cached,
};
