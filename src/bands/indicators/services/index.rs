pub(crate) fn services_manifest() -> IndicatorManifest {
    IndicatorManifest { id: "services", topic_id: "services.status", order: 40, render_indicator: render_services_indicator, render_modal: render_services_modal }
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
fn render_services_modal(_ctx: IndicatorRenderContext) -> String {
    use maud::html;
    use xenia_kit::composite::{BubbleCard, EmptyState, MarkTone, StatusMark};
    use xenia_kit::ux::Badge;

    let empty_item = |title: &str| html! {
        li data-service-status-empty {
            (EmptyState { title: title.into(), ..EmptyState::default() })
        }
    };
    let service_item = html! {
        li class="service-status-item unknown" data-service-status-item aria-label="Service status unknown" {
            div class="service-item-content" {
                div class="service-item-info" {
                    span class="service-description" data-service-description {
                        (StatusMark::new(MarkTone::Idle, "Unknown"))
                    }
                }
                div class="service-item-anchor" {
                    span class="service-name" data-service-name {}
                    (indicator_drilldown_by_role(html! {}, html! {
                        span class="service-enabled-status" data-service-enabled-status data-enabled="true" hidden {
                            (Badge::new("enabled"))
                        }
                    }))
                }
            }
        }
    };
    let service_content = html! {
        ul class="service-status-list" data-service-status-list {
            (empty_item("Loading service status"))
        }
        template data-service-status-item-template { (service_item) }
        template data-service-status-empty-template {
            (empty_item("No service rows returned."))
        }
    };

    html! {
        div class="services-status-modal" data-modal-kind-body="services" data-route-read="/api/status/services" {
            (BubbleCard {
                title: "Services".into(),
                body: service_content,
                ..BubbleCard::default()
            })
        }
    }.into_string()
}
