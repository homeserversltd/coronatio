pub(crate) fn openvpn_manifest() -> IndicatorManifest {
    IndicatorManifest { id: "openvpn", topic_id: "vpn.status", order: 30, title: "VPN & Transmission", icon_id: "lock", initial_state: "loading", admin_interactive: true, render_indicator: render_openvpn_indicator, render_modal: render_openvpn_modal, collector: Some(openvpn_collector) }
}

fn render_openvpn_indicator(ctx: IndicatorRenderContext) -> String { let _ = ctx.session; r##"<button type="button" class="indicator loading openvpn-indicator" data-indicator="openvpn" data-modal-kind="openvpn" data-modal-title="VPN &amp; Transmission" aria-label="VPN &amp; Transmission" title="VPN &amp; Transmission"><svg class="indicator-icon" data-packed-icon="lock" viewBox="0 0 24 24" aria-hidden="true"><path d="M7 10V8a5 5 0 0 1 10 0v2h2v11H5V10h2zm2 0h6V8a3 3 0 0 0-6 0v2zm2 4v3h2v-3h-2z"/></svg></button>"##.to_string() }

fn render_openvpn_modal(ctx: IndicatorRenderContext) -> String {
    use maud::{html, Render};
    use xenia_kit::composite::{DrillDown, DrillDownRow, DrillDownRowSeats, DrillDownSeats, DrillDownView, DrillDownViewSeats};
    use xenia_kit::ux::{ButtonTone, Form, Input, Select, SelectOption};

    let _ = ctx.session;
    let service_action = |label, tone, action| {
        indicator_modal_post(label, tone, false, &format!(r#"data-modal-fetch="/api/service/control" data-service-action="{action}""#))
    };
    let provider = indicator_modal_control(Select {
        label: "VPN Provider".into(),
        choices: vec![
            SelectOption { value: "pia".into(), label: "PIA (OpenVPN)".into(), selected: true, disabled: false },
            SelectOption { value: "".into(), label: "More providers coming soon".into(), selected: false, disabled: true },
        ],
        ..Select::default()
    }.render(), "select", " data-vpn-provider");
    let username = indicator_modal_control(Input {
        label: Some("Username".into()),
        kind: Some("text".into()),
        ..Input::default()
    }.render(), "input", r#" data-transmission-username autocomplete="username""#);
    let password = indicator_modal_control(Input {
        label: Some("Password".into()),
        kind: Some("password".into()),
        ..Input::default()
    }.render(), "input", r#" data-transmission-password autocomplete="new-password""#);
    let login = indicator_modal_control(Form {
        method_post: true,
        hx: Default::default(),
        body: html! {
            (username)
            (password)
            (indicator_modal_post("Update PIA Key", ButtonTone::Primary, true, r#"data-modal-fetch="/api/transmission/keys/replace""#))
        },
    }.render(), "form", r#" class="credential-group" data-vpn-login"#);
    let status = html! {
        div class="status-section" { div class="service-statuses" {
            div class="status-item loading" {
                span { "VPN Status:" } " " span data-modal-status data-route-read="/api/status/vpn/pia" { "Loading…" }
            }
            div class="status-item loading" {
                span { "Transmission Status:" } " " span data-modal-secondary-status { "Loading…" }
            }
        } }
    };
    let overview = DrillDown {
        rows_label: "VPN & Transmission controls".into(),
        overview: status.clone(),
        seats: DrillDownSeats { overview: vec![indicator_modal_seat("data-vpn-view", Some("overview"))], ..DrillDownSeats::default() },
        ..DrillDown::default()
    };
    let guest = overview.render();
    let admin = DrillDown {
        overview: html! {
            (status)
            div class="status-item" { span { "Service:" } " " span data-vpn-summary="service" { "Loading…" } }
            (provider)
            div class="button-row" {
                (service_action("Start", ButtonTone::Primary, "start"))
                (service_action("Stop", ButtonTone::Secondary, "stop"))
                (service_action("Enable at boot", ButtonTone::Primary, "enable"))
                (service_action("Disable at boot", ButtonTone::Secondary, "disable"))
            }
        },
        rows: vec![DrillDownRow {
            label: "Credentials".into(),
            summary: Some("Loading…".into()),
            seats: DrillDownRowSeats {
                button: vec![indicator_modal_seat("data-vpn-open-view", Some("credentials"))],
                summary: vec![indicator_modal_seat("data-vpn-summary", Some("credentials"))],
            },
        }],
        views: vec![DrillDownView {
            title: "Credentials".into(),
            title_id: Some("vpn-credentials-heading".into()),
            back_label: "← Back".into(),
            seats: DrillDownViewSeats {
                section: vec![indicator_modal_seat("data-vpn-view", Some("credentials"))],
                back: vec![indicator_modal_seat("data-vpn-back", None)],
            },
            body: html! {
                div data-transmission-key-presence="pia" { "PIA key: Loading…" }
                div data-transmission-key-presence="transmission" { "Transmission RPC key: Loading…" }
                (login)
                (indicator_modal_post("Rotate Transmission RPC Key", ButtonTone::Secondary, false, r#"data-modal-fetch="/api/transmission/keys/rotate""#))
            },
        }],
        ..overview
    }.render();
    html! {
        div class="vpn-status-modal" data-modal-kind-body="openvpn" {
            (indicator_drilldown_by_role(guest, admin))
            pre class="readout action-output" data-modal-output hidden {}
        }
    }.into_string()
}
fn openvpn_collector(session: Session) -> Result<serde_json::Value, String> { collect_indicator_topic("vpn.status", session) }
