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

pub(super) enum IndicatorModal {
    Literal(String),
    ByRole {
        before: String,
        guest: maud::Markup,
        admin: maud::Markup,
        after: &'static str,
    },
}

impl IndicatorModal {
    pub(super) fn by_role(guest: maud::Markup, admin: maud::Markup) -> Self {
        Self::ByRole { before: String::new(), guest, admin, after: "" }
    }

    fn script_expression(self) -> String {
        match self {
            Self::Literal(body) => script_string(&body),
            Self::ByRole { before, guest, admin, after } => {
                let before = script_string(&before);
                let guest = script_string(&guest.into_string());
                let admin = script_string(&admin.into_string());
                let after = script_string(after);
                // Only this fixed expression is code; role is read when the modal opens.
                format!("{before} + (headerState.isAdmin ? indicatorAdminSection({admin}) : {guest}) + {after}")
            }
        }
    }
}

fn script_string(body: &str) -> String {
    serde_json::to_string(&body)
        .expect("indicator markup serializes as a string")
        .replace('<', r"\u003c")
}

#[derive(Clone, Copy)]
pub(crate) struct IndicatorManifest {
    pub(crate) id: &'static str,
    pub(crate) topic_id: &'static str,
    pub(crate) order: u16,
    pub(crate) render_indicator: IndicatorRenderer,
    pub(super) render_modal: fn(IndicatorRenderContext) -> IndicatorModal,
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

pub(crate) fn render_indicator_modal_registry(session: Session) -> String {
    let ctx = IndicatorRenderContext { session };
    let entries = catalog();
    let rows = entries.iter().map(|entry| {
        let id = script_string(entry.id);
        let body = (entry.render_modal)(ctx).script_expression();
        format!("{id}: () => {body}")
    }).collect::<Vec<_>>().join(",\n    ");
    let topics = entries.iter().map(|entry| entry.topic_id).collect::<Vec<_>>();
    format!("const indicatorModalTemplates = {{\n{}\n}};\nconst indicatorTopicIds = {};", rows, serde_json::to_string(&topics).unwrap())
}
