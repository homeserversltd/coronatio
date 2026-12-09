pub(crate) fn tailscale_manifest() -> IndicatorManifest {
    IndicatorManifest { id: "tailscale", topic_id: "tailscale.status", order: 10, title: "Tailscale Configuration", icon_id: "network-wired", initial_state: "loading", admin_interactive: true, render_indicator: render_tailscale_indicator, render_modal: render_tailscale_modal, collector: Some(tailscale_collector) }
}

fn render_tailscale_indicator(ctx: IndicatorRenderContext) -> String { let _ = ctx.session; r##"<button type="button" class="indicator loading tailscale-indicator" data-indicator="tailscale" data-modal-kind="tailscale" data-modal-title="Tailscale Configuration" aria-label="Tailscale Status" title="Checking Tailscale status…"><svg class="indicator-icon" data-packed-icon="network-wired" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 5h16v8H4V5zm2 2v4h12V7H6zm5 8h2v2h7v2h-2v-2H4v-2h7v-2z"/></svg></button>"##.to_string() }

fn indicator_modal_seat(name: &str, value: Option<&str>) -> xenia_kit::fragment::DataSeat {
    xenia_kit::fragment::DataSeat::new(name, value.map(str::to_owned)).expect("valid indicator modal seat")
}

// This kit pin does not expose delegated seats on these individual controls.
// Attach only static caller-owned attributes to the builder's rendered tag.
fn indicator_modal_control(mut markup: maud::Markup, tag: &str, attrs: &str) -> maud::Markup {
    let start = markup.0.find(&format!("<{tag} ")).expect("kit rendered the named control");
    markup.0.insert_str(start + tag.len() + 1, attrs);
    markup
}

fn indicator_modal_post(label: &str, tone: xenia_kit::ux::ButtonTone, submit: bool, attrs: &str) -> maud::Markup {
    use maud::Render;
    use xenia_kit::ux::{Button, Size};
    let button = Button {
        tone: Some(tone),
        size: Some(Size::Small),
        button_type: !submit,
        ..Button::new(label)
    };
    let kind = if submit { r#" type="submit""# } else { "" };
    indicator_modal_control(button.render(), "button", &format!(r#"{kind} data-method="POST" {attrs}"#))
}

fn indicator_drilldown_by_role(guest: maud::Markup, admin: maud::Markup) -> maud::Markup {
    let escape = |markup: maud::Markup| markup.0.replace('\\', "\\\\").replace('`', "\\`").replace("${", "\\${");
    // The chrome registry evaluates this inside its outer template literal. Only
    // the chosen role's complete kit tree mounts; hidden admin controls are not guest markup.
    maud::PreEscaped(format!("${{headerState.isAdmin ? indicatorAdminSection(`{}`) : `{}`}}", escape(admin), escape(guest)))
}

fn render_tailscale_modal(ctx: IndicatorRenderContext) -> String {
    use maud::{html, Render};
    use xenia_kit::composite::{DrillDown, DrillDownRow, DrillDownRowSeats, DrillDownSeats, DrillDownView, DrillDownViewSeats};
    use xenia_kit::ux::{Button, ButtonTone, Input, Size};

    let _ = ctx.session;
    let action = |label, tone, verb, pending| {
        indicator_modal_post(label, tone, false, &format!(
            r#"data-tailscale-action="{verb}" data-modal-fetch="/api/status/tailscale/{verb}" data-operation-label="{pending}""#,
        ))
    };
    let copy_url = indicator_modal_control(Button {
        tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true, ..Button::new("Copy URL")
    }.render(), "button", r#" data-copy-login-url title="Copy URL to clipboard" hidden"#);
    let auth_key = indicator_modal_control(Input {
        label: Some("Auth Key".into()),
        kind: Some("password".into()),
        placeholder: Some("Enter your Tailscale auth key".into()),
        ..Input::default()
    }.render(), "input", r#" id="tailscale-authkey" data-authkey-input autocomplete="new-password""#);
    let update_tailnet_dot = xenia_kit::explain_dot!(
        "Update Tailnet",
        "Reads this server's tailnet name from Tailscale and updates DNS entries and TLS certificates to match.",
        Does,
        "Restarts the website and Tailscale service."
    );
    let status = html! {
        div class="status-section" {
            p class="status-text loading" data-modal-status data-route-read="/api/status/tailscale" {
                span data-spinner { "⟳" } " LOADING..."
            }
        }
    };
    let overview = DrillDown {
        rows_label: "Tailscale settings".into(),
        overview: status.clone(),
        seats: DrillDownSeats { overview: vec![indicator_modal_seat("data-tailscale-view", Some("overview"))], ..DrillDownSeats::default() },
        ..DrillDown::default()
    };
    let guest = overview.render();
    let admin = DrillDown {
        overview: html! {
            (status)
            div class="current-tailnet" {
                span class="label" { "Current Tailnet:" }
                span class="value" data-tailscale-tailnet data-route-read="/api/status/tailscale/config" { "Loading..." }
            }
        },
        rows: vec![DrillDownRow {
            label: "Settings".into(),
            seats: DrillDownRowSeats { button: vec![indicator_modal_seat("data-tailscale-open-view", Some("settings"))], ..DrillDownRowSeats::default() },
            ..DrillDownRow::default()
        }],
        views: vec![DrillDownView {
            title: "Settings".into(),
            title_id: Some("tailscale-settings-heading".into()),
            back_label: "← Back".into(),
            seats: DrillDownViewSeats {
                section: vec![indicator_modal_seat("data-tailscale-view", Some("settings"))],
                back: vec![indicator_modal_seat("data-tailscale-back", None)],
            },
            body: html! {
                div class="controls-section" {
                    div class="connection-buttons" {
                        (action("Connect", ButtonTone::Primary, "connect", "Connecting..."))
                        (action("Disconnect", ButtonTone::Secondary, "disconnect", "Disconnecting..."))
                    }
                    div class="service-controls" {
                        (action("Enable Service", ButtonTone::Primary, "enable", "Enabling..."))
                        (action("Disable Service", ButtonTone::Secondary, "disable", "Disabling..."))
                    }
                }
                div class="config-form" { div class="button-row" {
                    (action("Update Tailnet", ButtonTone::Primary, "update-tailnet", "Updating..."))
                    (update_tailnet_dot)
                } }
                div class="login-required-section" data-tailscale-login-section hidden {
                    div class="login-message" {
                        strong { "Authentication Required" }
                        p { "Tailscale service needs authentication. Complete login using the link below:" }
                    }
                    div class="login-url-container" {
                        a href="#" target="_blank" rel="noopener noreferrer" class="login-url-link" data-tailscale-login-url hidden {}
                        span data-tailscale-login-unavailable hidden { "Login link unavailable." }
                        (copy_url)
                    }
                    div class="login-instructions" {
                        p { strong { "Instructions:" } }
                        ol {
                            li { "Open the authentication link above" }
                            li { "Sign in to your Tailscale account" }
                            li { "Authorize this device" }
                            li { "Return here - the status should update automatically" }
                        }
                    }
                }
                div class="authkey-section" data-tailscale-authkey-section hidden { div class="authkey-form" {
                    (auth_key)
                    (action("Authenticate", ButtonTone::Primary, "authkey", "Authenticating..."))
                } }
                p class="tailscale-action-feedback" data-tailscale-feedback role="status" hidden {}
                div class="tailscale-action-login" data-tailscale-action-login-section hidden {
                    a href="#" target="_blank" rel="noopener noreferrer" data-tailscale-action-login-url {}
                }
            },
            ..DrillDownView::default()
        }],
        ..overview
    }.render();
    html! {
        div class="tailscale-status-modal" data-modal-kind-body="tailscale" data-flask-react-quarry="TailscaleIndicator" {
            (indicator_drilldown_by_role(guest, admin))
        }
    }.into_string()
}
fn tailscale_collector(session: Session) -> Result<serde_json::Value, String> { collect_indicator_topic("tailscale.status", session) }
