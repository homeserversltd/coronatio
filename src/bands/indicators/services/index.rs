pub(crate) fn services_manifest() -> IndicatorManifest {
    IndicatorManifest { id: "services", topic_id: "services.status", order: 40, title: "Services Status", icon_id: "server", initial_state: "loading", admin_interactive: true, render_indicator: render_services_indicator, render_modal: render_services_modal, collector: Some(services_collector) }
}

fn render_services_indicator(_ctx: IndicatorRenderContext) -> String {
    use maud::{PreEscaped, Render};
    use xenia_kit::ux::{IndicatorChip, IndicatorState};

    IndicatorChip {
        kind_class: Some("services-indicator".into()),
        state: Some(IndicatorState::Loading),
        title: Some("Services Status".into()),
        aria_label: "Services Status".into(),
        icon: PreEscaped(r#"<svg class="indicator-icon" data-packed-icon="server" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 3h16v8H4V3zm2 2v4h12V5H6zm-2 8h16v8H4v-8zm2 2v4h12v-4H6zm9-8h2v2h-2V7zm0 10h2v2h-2v-2z"/></svg>"#.into()),
        seats: indicator_chip_seats("services", "Services Status"),
        ..IndicatorChip::default()
    }.render().into_string()
}
fn render_services_modal(ctx: IndicatorRenderContext) -> String { let _ = ctx.session; r##"<div class="services-status-modal" data-modal-kind-body="services" data-route-read="/api/status/services"><ul class="service-status-list"><li>Loading service status…</li></ul></div>"##.to_string() }
fn services_collector(session: Session) -> Result<serde_json::Value, String> { collect_indicator_topic("services.status", session) }
