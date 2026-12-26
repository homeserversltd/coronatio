use crate::bands::iris::Session;
use super::internet::internet_manifest;
use super::notifications::{notifications_manifest, NOTIFICATIONS_TOPIC};
use super::openvpn::openvpn_manifest;
use super::power_meter::power_meter_manifest;
use super::services::services_manifest;
use super::tailscale::tailscale_manifest;

#[derive(Debug, Clone, Copy)]
pub(crate) struct IndicatorRenderContext {
    pub(crate) session: Session,
}

pub(crate) type IndicatorRenderer = fn(IndicatorRenderContext) -> String;

pub(super) fn indicator_seat(name: &str, value: Option<&str>) -> xenia_kit::fragment::DataSeat {
    xenia_kit::fragment::DataSeat::new(name, value.map(str::to_owned)).expect("valid indicator data seat")
}

pub(super) fn indicator_chip_seats(kind: &str, title: &str) -> Vec<xenia_kit::fragment::DataSeat> {
    vec![
        indicator_seat("data-indicator", Some(kind)),
        indicator_seat("data-modal-kind", Some(kind)),
        indicator_seat("data-modal-title", Some(title)),
    ]
}

// Serialize kit markup as a string inside a ${...} expression, not a nested HTML template.
fn indicator_template_string(markup: maud::Markup) -> String {
    serde_json::to_string(&markup.into_string()).expect("indicator markup serializes as a string")
}

pub(super) fn indicator_drilldown_by_role(guest: maud::Markup, admin: maud::Markup) -> maud::Markup {
    let guest = indicator_template_string(guest);
    let admin = indicator_template_string(admin);
    maud::PreEscaped(format!("${{headerState.isAdmin ? indicatorAdminSection({admin}) : {guest}}}"))
}

#[derive(Clone, Copy)]
pub(crate) struct IndicatorManifest {
    pub(crate) id: &'static str,
    pub(crate) topic_id: &'static str,
    pub(crate) order: u16,
    pub(crate) render_indicator: IndicatorRenderer,
    pub(crate) render_modal: IndicatorRenderer,
}

const TOPIC_IDS: &[&str] = &["tailscale.status", "internet.status", "vpn.status", "services.status", "power.status", NOTIFICATIONS_TOPIC];

pub(crate) fn catalog() -> Vec<IndicatorManifest> {
    let mut entries = vec![tailscale_manifest(), internet_manifest(), openvpn_manifest(), services_manifest(), power_meter_manifest(), notifications_manifest()];
    validate_catalog(&entries).expect("invalid compiled indicator catalog");
    entries.sort_by_key(|entry| (entry.order, entry.id));
    entries
}

pub(crate) fn validate_catalog(entries: &[IndicatorManifest]) -> Result<(), String> {
    let mut ids = std::collections::BTreeSet::new();
    let mut orders = std::collections::BTreeSet::new();
    for entry in entries {
        if entry.id.is_empty() || !entry.id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') {
            return Err(format!("invalid indicator id: {}", entry.id));
        }
        if !ids.insert(entry.id) { return Err(format!("duplicate indicator id: {}", entry.id)); }
        if !orders.insert(entry.order) { return Err(format!("duplicate indicator order: {}", entry.order)); }
        if !TOPIC_IDS.contains(&entry.topic_id) { return Err(format!("unknown indicator topic: {}", entry.topic_id)); }
    }
    Ok(())
}

pub(crate) fn render_indicator_strip(session: Session) -> String {
    let ctx = IndicatorRenderContext { session };
    catalog().into_iter().map(|entry| (entry.render_indicator)(ctx)).collect::<Vec<_>>().join("
")
}

pub(crate) fn render_indicator_modal(id: &str, session: Session) -> Option<String> {
    let ctx = IndicatorRenderContext { session };
    catalog().into_iter().find(|entry| entry.id == id).map(|entry| (entry.render_modal)(ctx))
}

pub(crate) fn render_indicator_modal_registry(session: Session) -> String {
    let rows = catalog().into_iter().filter_map(|entry| {
        let body = render_indicator_modal(entry.id, session)?;
        Some(format!("{}: () => `{}`", serde_json::to_string(entry.id).unwrap(), body))
    }).collect::<Vec<_>>().join(",
");
    let topics = catalog().iter().map(|entry| entry.topic_id).collect::<Vec<_>>();
    format!("const indicatorModalTemplates = {{\n{}\n}};\nconst indicatorTopicIds = {};", rows, serde_json::to_string(&topics).unwrap())
}
