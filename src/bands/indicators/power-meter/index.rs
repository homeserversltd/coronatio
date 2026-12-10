pub(crate) fn power_meter_manifest() -> IndicatorManifest {
    IndicatorManifest { id: "power-meter", topic_id: "power.status", order: 50, title: "Power Consumption", icon_id: "bolt", initial_state: "loading", admin_interactive: true, render_indicator: render_power_meter_indicator, render_modal: render_power_meter_modal, collector: Some(power_meter_collector) }
}

fn render_power_meter_indicator(_ctx: IndicatorRenderContext) -> String {
    use maud::{html, PreEscaped, Render};
    use xenia_kit::ux::IndicatorChip;

    IndicatorChip {
        kind_class: Some("power-indicator".into()),
        title: Some("Measuring power usage".into()),
        aria_label: "Measuring Power Usage".into(),
        icon: PreEscaped(r#"<svg class="indicator-icon" data-packed-icon="bolt" viewBox="0 0 24 24" aria-hidden="true"><path d="M13 2 4 14h7l-1 8 10-13h-7l1-7z"/></svg>"#.into()),
        badge: Some(html! {
            span class="power-value-small" data-power-indicator-value {
                span class="power-value-small-number" { "—" }
                span class="power-value-small-unit" { "W" }
                span class="power-calibration-label" data-power-factor-label hidden {}
            }
        }),
        seats: indicator_chip_seats("power-meter", "Power Consumption"),
        ..IndicatorChip::default()
    }.render().into_string()
}

fn render_power_meter_modal(_ctx: IndicatorRenderContext) -> String {
    use maud::{html, PreEscaped};
    use xenia_kit::ux::{Button, ButtonTone, Input};

    let calibration = indicator_template_string(html! {
        div class="power-calibration-controls" data-power-calibration-controls {
            div class="power-calibration-meta" data-power-calibration-meta {
                div data-power-processor { "Processor: Reading…" }
                div data-power-default { "Known default: —" }
            }
            (Input {
                label: Some("Calibration factor".into()),
                kind: Some("range".into()),
                step: Some("0.01".into()),
                value: Some("1".into()),
                seats: vec![indicator_seat("data-power-factor-slider", None)],
                ..Input::default()
            })
            (Input {
                label: Some("Factor".into()),
                kind: Some("number".into()),
                step: Some("0.01".into()),
                value: Some("1".into()),
                seats: vec![indicator_seat("data-power-factor-number", None)],
                ..Input::default()
            })
            (Button {
                tone: Some(ButtonTone::Secondary),
                button_type: true,
                disabled: true,
                seats: vec![indicator_seat("data-power-factor-reset", None)],
                ..Button::new("Reset to default")
            })
            div class="power-calibration-status" data-power-calibration-status role="status" aria-live="polite" {
                "Reading current calibration…"
            }
        }
    });
    let admin = PreEscaped(format!("${{indicatorAdminSection({calibration})}}"));
    html! {
        div class="power-meter-modal" data-modal-kind-body="power-meter" {
            div class="power-usage-display" {
                div class="power-value" {
                    span class="power-value-number" { "Loading power…" }
                    span class="power-value-unit" { "Watts" }
                    span class="power-calibration-label" data-power-modal-factor hidden {}
                }
                div class="power-reading-signal" data-power-reading-signal hidden {}
                div class="power-reading-timestamp" data-power-timestamp {}
            }
            div class="power-history-section" {
                div class="power-averages" {
                    @for seconds in [5, 30, 60] {
                        div class="power-average-row" {
                            div class="power-average-label" { (seconds) "s average:" }
                            div class="power-average-value" data-power-average=(seconds) { "—W" }
                        }
                    }
                }
                div class="power-graph-container" {
                    (admin)
                    div class="chart-container power-chart-container" {
                        canvas data-power-chart class="coronatio-chart-canvas" aria-label="Power usage over time" {}
                    }
                }
            }
        }
    }.into_string()
}
fn power_meter_collector(session: Session) -> Result<serde_json::Value, String> { collect_indicator_topic("power.status", session) }
