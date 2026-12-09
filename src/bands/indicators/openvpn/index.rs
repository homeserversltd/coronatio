pub(crate) fn openvpn_manifest() -> IndicatorManifest {
    IndicatorManifest { id: "openvpn", topic_id: "vpn.status", order: 30, title: "VPN & Transmission", icon_id: "lock", initial_state: "loading", admin_interactive: true, render_indicator: render_openvpn_indicator, render_modal: render_openvpn_modal, collector: Some(openvpn_collector) }
}

fn render_openvpn_indicator(ctx: IndicatorRenderContext) -> String { let _ = ctx.session; r##"<button type="button" class="indicator loading openvpn-indicator" data-indicator="openvpn" data-modal-kind="openvpn" data-modal-title="VPN &amp; Transmission" aria-label="VPN &amp; Transmission" title="VPN &amp; Transmission"><svg class="indicator-icon" data-packed-icon="lock" viewBox="0 0 24 24" aria-hidden="true"><path d="M7 10V8a5 5 0 0 1 10 0v2h2v11H5V10h2zm2 0h6V8a3 3 0 0 0-6 0v2zm2 4v3h2v-3h-2z"/></svg></button>"##.to_string() }

fn render_openvpn_modal(ctx: IndicatorRenderContext) -> String {
    use maud::{html, Render};
    use xenia_kit::composite::{
        DrillDown, DrillDownSeats, DrillDownView, DrillDownViewSeats,
        ManagedRow, ManagedRowSeats, ManagedRows, UtilityRow, UtilityRowSeats, UtilityRows,
    };
    use xenia_kit::layout::{ServiceAction, ServiceActions};
    use xenia_kit::review::{ResultLine, ResultLineSeats};
    use xenia_kit::ux::{Button, ButtonTone, Card, CardBody, Form, Input, Select, SelectOption, Size};

    let _ = ctx.session;
    let seat = indicator_modal_seat;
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
    let nav_card = |label: &str, rows| Card {
        body: CardBody::Markup(ManagedRows {
            label: label.into(),
            rows,
            ..Default::default()
        }.render()),
        ..Default::default()
    };
    let status_row = |label: &str, seats| UtilityRow {
        label: label.into(),
        state: "Loading…".into(),
        seats: UtilityRowSeats { state: seats, ..Default::default() },
        ..Default::default()
    };
    let status_card = |include_service: bool| {
        let mut rows = vec![
            status_row("VPN Status", vec![seat("data-modal-status", None), seat("data-route-read", Some("/api/status/vpn/pia"))]),
            status_row("Transmission", vec![seat("data-modal-secondary-status", None)]),
        ];
        if include_service {
            rows.push(status_row("Service", vec![seat("data-vpn-summary", Some("service"))]));
        }
        Card {
            body: CardBody::Markup(UtilityRows {
                label: "VPN & Transmission status".into(),
                rows,
            }.render()),
            ..Default::default()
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
    let login = |service, label: &str, submit| Form {
        method_post: true,
        seats: vec![
            seat("data-vpn-login", Some(service)),
            seat("data-vpn-submit-to", Some("/api/transmission/keys/replace")),
        ],
        body: html! {
            (Input {
                label: Some(format!("{label} Username")), kind: Some("text".into()),
                required: true, autocomplete: Some("username".into()),
                seats: vec![seat("data-transmission-username", None)],
                ..Default::default()
            })
            (Input {
                label: Some(format!("{label} Password")), kind: Some("password".into()),
                required: true, autocomplete: Some("new-password".into()),
                seats: vec![seat("data-transmission-password", None)],
                ..Default::default()
            })
            (Button { tone: Some(ButtonTone::Primary), ..Button::new(submit) })
        },
        ..Default::default()
    };
    let login_card = |service, label: &str, submit| Card {
        header: Some(format!("{label} Credentials")),
        body: CardBody::Markup(html! {
            (line("Loading…", vec![seat("data-transmission-key-presence", Some(service))]))
            (login(service, label, submit))
        }),
        ..Default::default()
    };
    let provider_settings = Form {
        method_post: true,
        seats: vec![seat("data-vpn-submit-to", Some("/api/v1/transmission/vpn/settings"))],
        body: html! {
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
            (Button { tone: Some(ButtonTone::Primary), disabled: true, ..Button::new("Save") })
        },
        ..Default::default()
    };
    let overview = DrillDown {
        rows_label: "VPN & Transmission controls".into(),
        overview: html! { (status_card(false)) },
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
            (status_card(true))
            (ServiceActions {
                rows: vec![
                    vec![service_action("Start", "start"), service_action("Stop", "stop")],
                    vec![service_action("Enable at boot", "enable"), service_action("Disable at boot", "disable")],
                ],
                ..Default::default()
            })
            (nav_card("Settings", vec![nav_row("Settings", "settings", "settings")]))
            (feedback())
        },
        views: vec![
            DrillDownView {
                body: html! {
                    div class="ui-stacked-cards" {
                        (nav_card("Settings", vec![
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
                            body: CardBody::Markup(provider_settings.render()),
                            ..Default::default()
                        })
                        (login_card("pia", "PIA VPN", "Update PIA Key"))
                    }
                    (feedback())
                },
                ..view("VPN Provider", "settings-provider", "settings")
            },
            DrillDownView {
                body: html! {
                    div class="ui-stacked-cards" {
                        (login_card("transmission", "Transmission", "Update Transmission"))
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
