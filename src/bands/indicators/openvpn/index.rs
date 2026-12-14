pub(crate) fn openvpn_manifest() -> IndicatorManifest {
    IndicatorManifest { id: "openvpn", topic_id: "vpn.status", order: 30, title: "VPN & Transmission", icon_id: "lock", initial_state: "loading", admin_interactive: true, render_indicator: render_openvpn_indicator, render_modal: render_openvpn_modal, collector: Some(openvpn_collector) }
}

fn render_openvpn_indicator(_ctx: IndicatorRenderContext) -> String {
    use maud::{PreEscaped, Render};
    use xenia_kit::ux::{IndicatorChip, IndicatorState};

    IndicatorChip {
        kind_class: Some("openvpn-indicator".into()),
        state: Some(IndicatorState::Loading),
        title: Some("VPN & Transmission".into()),
        aria_label: "VPN & Transmission".into(),
        icon: PreEscaped(r#"<svg class="indicator-icon" data-packed-icon="lock" viewBox="0 0 24 24" aria-hidden="true"><path d="M7 10V8a5 5 0 0 1 10 0v2h2v11H5V10h2zm2 0h6V8a3 3 0 0 0-6 0v2zm2 4v3h2v-3h-2z"/></svg>"#.into()),
        seats: indicator_chip_seats("openvpn", "VPN & Transmission"),
        ..IndicatorChip::default()
    }.render().into_string()
}

fn render_openvpn_modal(ctx: IndicatorRenderContext) -> String {
    use maud::{html, Render};
    use xenia_kit::composite::{
        BubbleCard, DrillDown, DrillDownSeats, DrillDownView, DrillDownViewSeats, Guide, GuideLine,
        ManagedRow, ManagedRowSeats, ManagedRows,
        SecretTile, SecretTileField, SecretTileFieldKind, SecretTileSeats, SettingField, SettingForm,
        StatTile, StatTileSeats, StatTiles,
    };
    use xenia_kit::layout::{ServiceAction, ServiceActions};
    use xenia_kit::review::{ResultLine, ResultLineSeats};
    use xenia_kit::ux::{Button, ButtonTone, Card, CardBody, Form, LinkButton, Select, SelectOption, Size};

    let _ = ctx.session;
    let seat = indicator_seat;
    let line = |words: &str, seats| ResultLine {
        words: words.into(),
        seats: ResultLineSeats { words: seats, ..Default::default() },
        ..Default::default()
    };
    let feedback = || line("", vec![seat("data-modal-output", None)]);
    let nav_row = |label: &str, view, summary| ManagedRow {
        name: label.into(),
        source: Some("Loading…".into()),
        action: Button {
            tone: Some(ButtonTone::Secondary),
            size: Some(Size::Small),
            button_type: true,
            ..Button::new("Open ›")
        },
        seats: ManagedRowSeats {
            source: vec![seat("data-vpn-summary", Some(summary))],
            action: vec![seat("data-vpn-open-view", Some(view))],
            ..Default::default()
        },
    };
    let nav_card = |header: &str, label: &str, rows| Card {
        header: Some(header.into()),
        body_wrapper: true,
        body: CardBody::Markup(ManagedRows {
            label: label.into(),
            rows,
            ..Default::default()
        }.render()),
        ..Default::default()
    };
    let stat_tile = |label: &str, seats| StatTile {
        label: label.into(),
        reading: "Loading…".into(),
        seats: StatTileSeats { reading: seats, ..Default::default() },
        ..Default::default()
    };
    let status_tiles = |include_service: bool| {
        let mut tiles = vec![
            stat_tile("VPN Status", vec![seat("data-modal-status", None), seat("data-route-read", Some("/api/status/vpn/pia"))]),
            stat_tile("Transmission", vec![seat("data-modal-secondary-status", None)]),
        ];
        if include_service {
            tiles.push(StatTile {
                label: "Service".into(),
                reading: "Loading…".into(),
                detail: Some(String::new()),
                seats: StatTileSeats {
                    reading: vec![seat("data-vpn-summary", Some("service"))],
                    detail: vec![seat("data-vpn-summary", Some("service-boot"))],
                    ..Default::default()
                },
                ..Default::default()
            });
        }
        StatTiles {
            label: "VPN & Transmission status".into(),
            row: true,
            tiles,
        }
    };
    let view = |title: &str, id, parent| DrillDownView {
        title: title.into(),
        title_id: Some(format!("vpn-{id}-heading")),
        seats: DrillDownViewSeats {
            section: vec![seat("data-vpn-view", Some(id))],
            back: vec![seat("data-vpn-back", Some(parent))],
        },
        ..Default::default()
    };
    let secret_card = |service, label: &str, submit: &str| SecretTile {
        label: format!("{label} Credentials"),
        status: Some("Loading…".into()),
        word: Some("Checking".into()),
        fields: vec![
            SecretTileField {
                field: SettingField { name: "username".into(), ..Default::default() },
                label: Some(format!("{label} Username")),
                kind: SecretTileFieldKind::Text,
                pattern: None,
            },
            SecretTileField {
                field: SettingField { name: "password".into(), new_password: true, ..Default::default() },
                label: Some(format!("{label} Password")),
                kind: SecretTileFieldKind::Password,
                pattern: None,
            },
        ],
        action: Button { tone: Some(ButtonTone::Primary), ..Button::new(submit) },
        form: SettingForm {
            action: "/api/transmission/keys/replace".into(),
            seats: vec![
                seat("data-vpn-login", Some(service)),
                seat("data-vpn-submit-to", Some("/api/transmission/keys/replace")),
            ],
        },
        seats: SecretTileSeats {
            status: vec![seat("data-transmission-key-presence", Some(service))],
            word: vec![seat("data-transmission-key-badge", Some(service))],
            ..Default::default()
        },
        ..Default::default()
    };
    let provider_settings = Form {
        method_post: true,
        seats: vec![seat("data-vpn-submit-to", Some("/api/v1/transmission/vpn/settings"))],
        body: html! {
            div class="ui-stacked-cards" {
                (Select {
                    label: "VPN Provider".into(),
                    seats: vec![seat("data-vpn-provider", None)],
                    choices: vec![
                        SelectOption { value: "pia".into(), label: "PIA".into(), selected: true, disabled: false },
                        SelectOption { value: "".into(), label: "More providers coming soon".into(), selected: false, disabled: true },
                    ],
                    ..Default::default()
                })
                (Select {
                    label: "Protocol".into(), required: true, disabled: true,
                    seats: vec![seat("data-vpn-protocol", None)],
                    choices: vec![
                        SelectOption { value: "openvpn".into(), label: "OpenVPN".into(), ..Default::default() },
                        SelectOption { value: "wireguard".into(), label: "WireGuard".into(), ..Default::default() },
                    ],
                    ..Default::default()
                })
                div { (Button { tone: Some(ButtonTone::Primary), disabled: true, ..Button::new("Save") }) }
            }
        },
        ..Default::default()
    };
    let overview = DrillDown {
        rows_label: "VPN & Transmission controls".into(),
        overview: html! { div class="ui-stacked-cards" { (status_tiles(false)) } },
        seats: DrillDownSeats {
            root: vec![seat("data-modal-kind-body", Some("openvpn"))],
            overview: vec![seat("data-vpn-view", Some("overview"))],
        },
        ..Default::default()
    };
    let guest = overview.render();
    let service_action = |label: &str, action: &str| ServiceAction {
        label: label.into(), title: label.into(), action: Some(action.into()),
    };
    let admin = DrillDown {
        overview: html! {
            div class="ui-stacked-cards" {
                (status_tiles(true))
                (ServiceActions {
                    rows: vec![
                        vec![service_action("Start", "start"), service_action("Stop", "stop")],
                        vec![service_action("Enable at boot", "enable"), service_action("Disable at boot", "disable")],
                    ],
                    ..Default::default()
                })
                (nav_card("Settings", "Settings", vec![nav_row("VPN Provider & Transmission", "settings", "settings")]))
                (feedback())
            }
        },
        views: vec![
            DrillDownView {
                body: html! {
                    div class="ui-stacked-cards" {
                        (nav_card("Configuration", "Settings", vec![
                            nav_row("VPN Provider", "settings-provider", "provider"),
                            nav_row("Transmission", "settings-transmission", "transmission"),
                        ]))
                    }
                },
                ..view("Settings", "settings", "overview")
            },
            DrillDownView {
                body: html! {
                    div class="ui-stacked-cards" {
                        (Card {
                            header: Some("Provider & Protocol".into()),
                            body_wrapper: true,
                            body: CardBody::Markup(provider_settings.render()),
                            ..Default::default()
                        })
                        (secret_card("pia", "PIA VPN", "Update PIA Key"))
                        (BubbleCard {
                            title: "About VPN Providers".into(),
                            body: html! {
                                (Guide {
                                    lines: vec![
                                        GuideLine {
                                            text: "Private Internet Access (PIA) is the first VPN provider wired in out of the box. Your HomeServer is built so other VPN providers can be slotted in as support grows — you are never locked to one service.".into(),
                                            ..Default::default()
                                        },
                                        GuideLine {
                                            text: "HomeServer is not affiliated with Private Internet Access. Private Internet Access is a trademark of Private Internet Access, Inc.".into(),
                                            ..Default::default()
                                        },
                                    ],
                                })
                                div {
                                    (LinkButton {
                                        tone: Some(ButtonTone::Secondary),
                                        size: Some(Size::Small),
                                        target: Some("_blank".into()),
                                        rel: Some("noopener noreferrer".into()),
                                        aria_label: Some("Visit Private Internet Access website (opens in a new tab)".into()),
                                        ..LinkButton::new("https://www.privateinternetaccess.com/", "Visit Private Internet Access ↗")
                                    })
                                }
                            },
                            ..Default::default()
                        })
                    }
                    (feedback())
                },
                ..view("VPN Provider", "settings-provider", "settings")
            },
            DrillDownView {
                body: html! {
                    div class="ui-stacked-cards" {
                        (secret_card("transmission", "Transmission", "Update Transmission"))
                    }
                    (feedback())
                },
                ..view("Transmission", "settings-transmission", "settings")
            },
        ],
        ..overview
    }.render();
    indicator_drilldown_by_role(guest, admin).into_string()
}
fn openvpn_collector(session: Session) -> Result<serde_json::Value, String> { collect_indicator_topic("vpn.status", session) }
