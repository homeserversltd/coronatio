pub(crate) fn internet_manifest() -> IndicatorManifest {
    IndicatorManifest { id: "internet", topic_id: "internet.status", order: 20, render_indicator: render_internet_indicator, render_modal: render_internet_modal }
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
    use maud::html;
    use xenia_kit::composite::{BubbleCard, InlineControlRow, StatTile, StatTileSeats, StatTiles};
    use xenia_kit::review::{ResultLine, ResultLineSeats};
    use xenia_kit::ux::{Button, ButtonTone};

    let seat = indicator_seat;
    let connection = StatTiles {
        label: "Internet connection".into(),
        row: true,
        tiles: vec![StatTile {
            label: "Connection".into(),
            reading: "Checking…".into(),
            detail: Some(String::new()),
            seats: StatTileSeats {
                reading: vec![
                    seat("data-internet-connection", None),
                    seat("data-route-read", Some("/api/status")),
                ],
                detail: vec![seat("data-internet-detail", None)],
                ..Default::default()
            },
            ..Default::default()
        }],
        ..Default::default()
    };

    let admin_card = {
        let results = StatTiles {
            label: "Speed test results".into(),
            row: true,
            tiles: vec![
                StatTile {
                    label: "Download".into(),
                    reading: "—".into(),
                    unit: Some("Mbps".into()),
                    seats: StatTileSeats {
                        reading: vec![seat("data-internet-download", None)],
                        ..Default::default()
                    },
                    ..Default::default()
                },
                StatTile {
                    label: "Upload".into(),
                    reading: "—".into(),
                    unit: Some("Mbps".into()),
                    seats: StatTileSeats {
                        reading: vec![seat("data-internet-upload", None)],
                        ..Default::default()
                    },
                    ..Default::default()
                },
                StatTile {
                    label: "Latency".into(),
                    reading: "—".into(),
                    unit: Some("ms".into()),
                    seats: StatTileSeats {
                        reading: vec![seat("data-internet-latency", None)],
                        ..Default::default()
                    },
                    ..Default::default()
                },
            ],
        };
        let speed_test_button = Button {
            tone: Some(ButtonTone::Primary),
            button_type: true,
            seats: vec![
                seat("data-speed-test-button", None),
                seat("data-modal-fetch", Some("/api/status/internet/speedtest")),
                seat("data-method", Some("POST")),
            ],
            ..Button::new("Run Speed Test")
        };
        let speed_error = ResultLine {
            seats: ResultLineSeats {
                line: vec![
                    seat("data-internet-speed-error", None),
                ],
                ..Default::default()
            },
            ..Default::default()
        };
        BubbleCard {
            title: "Speed Test".into(),
            body: html! {
                (results)
                (InlineControlRow { items: html! { (speed_test_button) }, ..Default::default() })
                (speed_error)
            },
            seats: vec![seat("data-admin-only", Some("true"))],
            ..Default::default()
        }
    };

    html! {
        div class="internet-status-modal" data-modal-kind-body="internet" {
            (connection)
            (indicator_drilldown_by_role(html! {}, html! { (admin_card) }))
        }
    }.into_string()
}
