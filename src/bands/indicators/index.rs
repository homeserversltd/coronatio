#[path = "registry/index.rs"]
mod registry;
#[path = "stats-cache/index.rs"]
mod stats_cache;
#[path = "core-events/index.rs"]
mod core_events;
#[path = "tailscale/index.rs"]
mod tailscale;
#[path = "internet/index.rs"]
mod internet;
#[path = "openvpn/index.rs"]
mod openvpn;
#[path = "services/index.rs"]
mod services;
#[path = "power-meter/index.rs"]
mod power_meter;
#[path = "notifications/index.rs"]
mod notifications;
pub(crate) use notifications::invalidate_notifications_cache;

pub(crate) use core_events::{
    collect_indicator_topic_for_request, completed_current_indicator_projections,
    core_pulse_downgrade_route, core_pulse_route,
    CoreStreamService, core_pulse_upgrade_route, downgrade_core_document, IndicatorTopicSample,
    read_scoped_admin_stats_sample,
};
pub(crate) use notifications::notifications_routes;
pub(crate) use registry::{render_indicator_modal_registry, render_indicator_strip};
pub(crate) use stats_cache::{
    caduceus_stats_history, caduceus_stats_sample,
    invalidate_caduceus_stats_sample, invalidate_indicator_household_config,
    invalidate_indicator_metadata, invalidate_indicator_portal_metadata,
};
