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
            }
        }),
        seats: indicator_chip_seats("power-meter", "Power Consumption"),
        ..IndicatorChip::default()
    }.render().into_string()
}

fn render_power_meter_modal(_ctx: IndicatorRenderContext) -> String {
    use maud::{html, Render};
    use xenia_kit::composite::{BubbleCard, DrillDown, DrillDownSeats, DrillDownView, DrillDownViewSeats, InlineControlRow, LineChart, LineChartSeats, ManagedRow, ManagedRowSeats, ManagedRows, StatTile, StatTileSeats, StatTiles};
    use xenia_kit::ux::{ActionRow, Button, ButtonTone, Input, Size};

    let seat = indicator_seat;
    let overview = || html! {
        (StatTiles {
            label: "Power consumption".into(), row: true,
            tiles: [("Current", "current"), ("5s avg", "5"), ("30s avg", "30"), ("60s avg", "60")]
                .into_iter().map(|(label, key)| StatTile {
                    label: label.into(), reading: "—".into(), unit: Some("W".into()), raised: true,
                    seats: StatTileSeats { reading: vec![seat("data-power-reading", Some(key))], ..Default::default() },
                    ..Default::default()
                }).collect(),
        })
        (LineChart {
            title: "Power history".into(), subtitle: Some("Last 60s".into()),
            unit: "W".into(), label: "Power consumption over the last 60 seconds".into(),
            seats: LineChartSeats { root: vec![seat("data-power-chart", None)], ..Default::default() },
            ..Default::default()
        })
    };
    let root = || DrillDownSeats {
        root: vec![seat("data-modal-kind-body", Some("power-meter"))],
        overview: vec![seat("data-power-view", Some("overview"))],
    };
    let guest = DrillDown {
        overview: html! { div class="ui-stacked-cards" { (overview()) } },
        seats: root(), ..Default::default()
    }.render();
    let admin = DrillDown {
        overview: html! { div class="ui-stacked-cards" {
            (overview())
            (ManagedRows {
                label: "Power settings".into(),
                rows: vec![ManagedRow {
                    name: "Settings".into(), source: Some("CPU ×1.00".into()),
                    action: Button { tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true, ..Button::new("Open ›") },
                    seats: ManagedRowSeats {
                        source: vec![seat("data-power-settings-summary", None)],
                        action: vec![seat("data-power-open-view", Some("settings"))], ..Default::default()
                    },
                }], ..Default::default()
            })
        } },
        views: vec![DrillDownView {
            title: "Settings".into(), title_id: Some("power-settings-heading".into()), back_label: "← Back".into(),
            seats: DrillDownViewSeats { section: vec![seat("data-power-view", Some("settings"))], back: vec![seat("data-power-back", Some("overview"))] },
            body: html! { div class="ui-stacked-cards" { (BubbleCard {
                title: "CPU Calibration".into(),
                badge: Some("Reading…".into()),
                badge_seats: vec![seat("data-power-source", None)],
                body: html! {
                    p class="ui-bubble-card__meta" { span data-power-processor { "Reading…" } " · " span data-power-default { "Default —" } }
                    (InlineControlRow {
                        items: html! {
                            (Input { label: Some("Factor".into()), kind: Some("number".into()), min: Some("0.1".into()), max: Some("10.0".into()), step: Some("0.01".into()), value: Some("1".into()), compact: true, size: Some(Size::Small), seats: vec![seat("data-power-factor-number", None)], ..Default::default() })
                            (ActionRow::new(
                                Button { tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true, disabled: true, seats: vec![seat("data-power-factor-reset", None)], ..Button::new("Reset") },
                                Button { tone: Some(ButtonTone::Primary), size: Some(Size::Small), button_type: true, seats: vec![seat("data-power-save-cpu", None)], ..Button::new("Save CPU") },
                            ))
                        }, ..Default::default()
                    })
                    div data-power-calibration-status role="status" aria-live="polite" {}
                }, ..Default::default()
            }) } },
            ..Default::default()
        }],
        seats: root(), ..Default::default()
    }.render();
    indicator_drilldown_by_role(guest, admin).into_string()
}
fn power_meter_collector(session: Session) -> Result<serde_json::Value, String> { collect_indicator_topic("power.status", session) }
