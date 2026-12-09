pub(crate) fn openvpn_manifest() -> IndicatorManifest {
    IndicatorManifest { id: "openvpn", topic_id: "vpn.status", order: 30, title: "VPN & Transmission", icon_id: "lock", initial_state: "loading", admin_interactive: true, render_indicator: render_openvpn_indicator, render_modal: render_openvpn_modal, collector: Some(openvpn_collector) }
}

fn render_openvpn_indicator(ctx: IndicatorRenderContext) -> String { let _ = ctx.session; r##"<button type="button" class="indicator loading openvpn-indicator" data-indicator="openvpn" data-modal-kind="openvpn" data-modal-title="VPN &amp; Transmission" aria-label="VPN &amp; Transmission" title="VPN &amp; Transmission"><svg class="indicator-icon" data-packed-icon="lock" viewBox="0 0 24 24" aria-hidden="true"><path d="M7 10V8a5 5 0 0 1 10 0v2h2v11H5V10h2zm2 0h6V8a3 3 0 0 0-6 0v2zm2 4v3h2v-3h-2z"/></svg></button>"##.to_string() }

fn render_openvpn_modal(ctx: IndicatorRenderContext) -> String {
    use maud::{html, Render};
    use xenia_kit::composite::{DrillDown, DrillDownRow, DrillDownRowSeats, DrillDownSeats, DrillDownView, DrillDownViewSeats};
    use xenia_kit::layout::{ServiceAction, ServiceActions};
    use xenia_kit::review::{ResultLine, ResultLineSeats};
    use xenia_kit::ux::{Button, ButtonTone, Form, Input, Select, SelectOption};

    let _ = ctx.session;
    let seat = indicator_modal_seat;
    let line = |words: &str, seats| ResultLine {
        words: words.into(),
        seats: ResultLineSeats { words: seats, ..Default::default() },
        ..Default::default()
    };
    let feedback = || line("", vec![seat("data-modal-output", None)]);
    let row = |label: &str, view, summary_seat, summary_value| DrillDownRow {
        label: label.into(),
        summary: Some("Loading…".into()),
        seats: DrillDownRowSeats {
            button: vec![seat("data-vpn-open-view", Some(view))],
            summary: vec![seat(summary_seat, Some(summary_value))],
        },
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
    let login = |service, label, submit| Form {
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
    let login_body = |service, label, submit| html! {
        (line("Loading…", vec![seat("data-transmission-key-presence-detail", Some(service))]))
        (login(service, label, submit))
        (feedback())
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
    let status = html! {
        (line("VPN Status: Loading…", vec![seat("data-modal-status", None), seat("data-route-read", Some("/api/status/vpn/pia"))]))
        (line("Transmission Status: Loading…", vec![seat("data-modal-secondary-status", None)]))
    };
    let overview = DrillDown {
        rows_label: "VPN & Transmission controls".into(),
        overview: status.clone(),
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
            (status)
            (line("Service: Loading…", vec![seat("data-vpn-summary", Some("service"))]))
            (ServiceActions {
                rows: vec![
                    vec![service_action("Start", "start"), service_action("Stop", "stop")],
                    vec![service_action("Enable at boot", "enable"), service_action("Disable at boot", "disable")],
                ],
                ..Default::default()
            })
            (feedback())
        },
        rows: vec![
            row("Credentials", "credentials", "data-vpn-summary", "credentials"),
            row("Settings", "settings", "data-vpn-summary", "settings"),
        ],
        views: vec![
            DrillDownView {
                rows_label: "Credentials".into(),
                rows: vec![
                    row("PIA VPN Login", "credentials-pia", "data-transmission-key-presence", "pia"),
                    row("Transmission Login", "credentials-transmission", "data-transmission-key-presence", "transmission"),
                ],
                ..view("Credentials", "credentials", "overview")
            },
            DrillDownView {
                body: login_body("pia", "PIA", "Update PIA Key"),
                ..view("PIA VPN Login", "credentials-pia", "credentials")
            },
            DrillDownView {
                body: login_body("transmission", "Transmission", "Update Transmission"),
                ..view("Transmission Login", "credentials-transmission", "credentials")
            },
            DrillDownView {
                rows_label: "Settings".into(),
                rows: vec![row("VPN Provider", "settings-provider", "data-vpn-summary", "provider")],
                ..view("Settings", "settings", "overview")
            },
            DrillDownView {
                body: html! { (provider_settings) (feedback()) },
                ..view("VPN Provider", "settings-provider", "settings")
            },
        ],
        ..overview
    }.render();
    indicator_drilldown_by_role(guest, admin).into_string()
}
fn openvpn_collector(session: Session) -> Result<serde_json::Value, String> { collect_indicator_topic("vpn.status", session) }
