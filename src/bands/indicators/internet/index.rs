pub(crate) fn internet_manifest() -> IndicatorManifest {
    IndicatorManifest { id: "internet", topic_id: "internet.status", order: 20, title: "Internet Status", icon_id: "plug", initial_state: "loading", admin_interactive: true, render_indicator: render_internet_indicator, render_modal: render_internet_modal, collector: Some(internet_collector) }
}

fn render_internet_indicator(_ctx: IndicatorRenderContext) -> String {
    use maud::{PreEscaped, Render};
    use xenia_kit::ux::{IndicatorChip, IndicatorState};

    let mut seats = indicator_chip_seats("internet", "Internet Status");
    seats.push(indicator_seat("data-internet-status-indicator", None));
    IndicatorChip {
        kind_class: Some("internet-indicator".into()),
        state: Some(IndicatorState::Loading),
        title: Some("Checking internet connection...".into()),
        aria_label: "Checking Internet Status".into(),
        icon: PreEscaped(concat!(
            r#"<svg class="indicator-icon indicator-icon-plug" data-packed-icon="plug" viewBox="0 0 24 24" aria-hidden="true"><path d="M7 2h2v5h2V2h2v5h2V2h2v7a5 5 0 0 1-4 4.9V17h3v2h-3v3h-2v-3H8v-2h3v-3.1A5 5 0 0 1 7 9V2z"/></svg>"#,
            r#"<svg class="indicator-icon indicator-icon-spinner" data-packed-icon="spinner" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2a10 10 0 0 1 10 10h-3a7 7 0 0 0-7-7V2z"/></svg>"#,
        ).into()),
        seats,
        ..IndicatorChip::default()
    }.render().into_string()
}

fn render_internet_modal(_ctx: IndicatorRenderContext) -> String {
    use maud::{html, PreEscaped, Render};
    use xenia_kit::ux::{Button, ButtonTone};

    let speed_test = |text, disabled| indicator_template_string(Button {
        tone: Some(ButtonTone::Primary),
        button_type: true,
        disabled,
        seats: vec![
            indicator_seat("data-speed-test-button", None),
            indicator_seat("data-modal-fetch", Some("/api/status/internet/speedtest")),
            indicator_seat("data-method", Some("POST")),
        ],
        ..Button::new(text)
    }.render());
    let running = speed_test("Running Speed Test...", true);
    let loading = speed_test("Run Speed Test", true);
    let ready = speed_test("Run Speed Test", false);
    let admin = PreEscaped(format!(
        r#"${{indicatorAdminSection(`<div class="speed-test-section"><div class="button-row">${{internetState.isSpeedTesting ? {running} : internetState.status === 'loading' ? {loading} : {ready}}}</div>${{internetSpeedTestHtml()}}</div>`)}}"#,
    ));
    html! {
        div class="internet-status-modal" data-modal-kind-body="internet" {
            div class="status-section" {
                p class="status-text ${internetState.status}" data-modal-status data-route-read="/api/status" {
                    "${internetStatusModalText()}"
                }
            }
            (admin)
            pre class="readout action-output" data-modal-output {}
        }
    }.into_string()
}
fn internet_collector(session: Session) -> Result<serde_json::Value, String> { collect_indicator_topic("internet.status", session) }
