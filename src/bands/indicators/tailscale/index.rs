use super::registry::{
    indicator_chip_seats, indicator_seat, IndicatorManifest, IndicatorModal,
    IndicatorRenderContext,
};

pub(crate) fn tailscale_manifest() -> IndicatorManifest {
    IndicatorManifest { id: "tailscale", topic_id: "tailscale.status", order: 10, render_indicator: render_tailscale_indicator, render_modal: render_tailscale_modal }
}

fn render_tailscale_indicator(_ctx: IndicatorRenderContext) -> String {
    use maud::{PreEscaped, Render};
    use xenia_kit::ux::{IndicatorChip, IndicatorState};

    IndicatorChip {
        kind_class: Some("tailscale-indicator".into()),
        state: Some(IndicatorState::Loading),
        title: Some("Checking Tailscale status…".into()),
        aria_label: "Tailscale Status".into(),
        icon: PreEscaped(r#"<svg class="indicator-icon" data-packed-icon="network-wired" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 5h16v8H4V5zm2 2v4h12V7H6zm5 8h2v2h7v2h-2v-2H4v-2h7v-2z"/></svg>"#.into()),
        seats: indicator_chip_seats("tailscale", "Tailscale"),
        ..IndicatorChip::default()
    }.render().into_string()
}

fn render_tailscale_modal(ctx: IndicatorRenderContext) -> IndicatorModal {
    use maud::{html, Render};
    use xenia_kit::composite::{
        DrillDown, DrillDownSeats, DrillDownView, DrillDownViewSeats,
        ManagedRow, ManagedRowSeats, ManagedRows,
        MarkTone, ScaleTone, StatTile, StatTileSeats, StatTileToggle, StatTiles, StatusMark,
    };
    use xenia_kit::review::{ResultLine, ResultLineSeats};
    use xenia_kit::ux::{Button, ButtonTone, Card, CardBody, Input, Size};

    let _ = ctx.session;
    let seat = indicator_seat;
    let action = |label, tone, verb, pending| Button {
        tone: Some(tone), size: Some(Size::Small), button_type: true,
        seats: vec![
            seat("data-method", Some("POST")),
            seat("data-tailscale-action", Some(verb)),
            seat("data-modal-fetch", Some(&format!("/api/status/tailscale/{verb}"))),
            seat("data-operation-label", Some(pending)),
        ],
        ..Button::new(label)
    };
    // The login section starts hidden; hydration reveals both it and this button only with a login URL.
    let copy_url = Button {
        tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true,
        title: Some("Copy URL to clipboard".into()),
        seats: vec![seat("data-copy-login-url", None)],
        ..Button::new("Copy URL")
    };
    let auth_key = Input {
        id: Some("tailscale-authkey".into()),
        aria_label: Some("Tailscale auth key".into()),
        kind: Some("password".into()),
        placeholder: Some("Enter your tskey-auth-... or tskey-client-... key".into()),
        autocomplete: Some("new-password".into()),
        seats: vec![seat("data-authkey-input", None)],
        ..Input::default()
    };
    let tailnet_input = Input {
        id: Some("tailscale-tailnet-input".into()),
        label: Some("New tailnet name".into()),
        aria_describedby: Some("tailscale-tailnet-help".into()),
        kind: Some("text".into()),
        placeholder: Some("For example, tail1a2b3c".into()),
        autocomplete: Some("off".into()),
        seats: vec![seat("data-tailscale-tailnet-input", None)],
        ..Input::default()
    };
    let status_tiles = |include_admin_controls: bool| {
        let mut tiles = vec![StatTile {
            label: String::new(),
            reading: String::new(),
            detail: (!include_admin_controls).then(String::new),
            tone: Some(ScaleTone::Muted),
            status_mark: Some(StatusMark::new(MarkTone::Idle, "Checking…")),
            seats: StatTileSeats {
                tile: vec![seat("data-tailscale-status-tile", None)],
                status_mark: vec![
                    seat("data-modal-status", None),
                    seat("data-route-read", Some("/api/status/tailscale")),
                ],
                detail: if include_admin_controls { vec![] } else { vec![seat("data-tailscale-guest-detail", None)] },
                ..Default::default()
            },
            toggle: include_admin_controls.then(|| StatTileToggle {
                aria_label: "Connect Tailscale".into(),
                disabled: true,
                hidden: true,
                seats: vec![seat("data-tailscale-switch", Some("connected"))],
                wrapper_seats: vec![seat("data-tailscale-logged-in-controls", None)],
                ..Default::default()
            }),
            ..Default::default()
        }];
        if include_admin_controls {
            tiles.push(StatTile {
                label: "Start automatically".into(),
                reading: String::new(),
                detail: Some("Checking…".into()),
                tone: Some(ScaleTone::Muted),
                hidden: true,
                seats: StatTileSeats {
                    tile: vec![seat("data-tailscale-logged-in-controls", None), seat("data-tailscale-boot-tile", None)],
                    detail: vec![seat("data-tailscale-service-state", None)],
                    ..Default::default()
                },
                toggle: Some(StatTileToggle {
                    aria_label: "Start Tailscale automatically".into(),
                    disabled: true,
                    seats: vec![seat("data-tailscale-switch", Some("enabled"))],
                    ..Default::default()
                }),
                ..Default::default()
            });
        }
        StatTiles {
            label: "Tailscale status".into(),
            row: true,
            tiles,
        }
    };
    let tailnet_row = ManagedRow {
        name: "Tailnet name".into(),
        source: Some("Checking…".into()),
        source_links: vec![],
        action: Button {
            tone: Some(ButtonTone::Secondary),
            size: Some(Size::Small),
            button_type: true,
            ..Button::new("Change")
        },
        seats: ManagedRowSeats {
            source: vec![seat("data-tailscale-tailnet-summary", None)],
            action: vec![seat("data-tailscale-open-view", Some("tailnet"))],
            ..Default::default()
        },
    };
    let overview = DrillDown {
        rows_label: "Tailscale settings".into(),
        overview: html! { div class="ui-stacked-cards" {
            p class="tailscale-intro" { "Reach your HomeServer privately from your phone or laptop, even when you're away from home." }
            (status_tiles(false))
        } },
        seats: DrillDownSeats { overview: vec![seat("data-tailscale-view", Some("overview"))], ..DrillDownSeats::default() },
        ..DrillDown::default()
    };
    let guest = overview.render();
    let admin = DrillDown {
        overview: html! {
            div class="ui-stacked-cards" {
                p class="tailscale-intro" { "Reach your HomeServer privately from your phone or laptop, even when you're away from home." }
                (status_tiles(true))
                div data-tailscale-tailnet-card hidden {
                    (ManagedRows {
                        label: "Tailscale settings".into(),
                        rows: vec![tailnet_row],
                        ..Default::default()
                    })
                }
                div data-tailscale-login-section hidden {
                    (Card {
                        header: Some("Authentication Required".into()),
                        body_wrapper: true,
                        body: CardBody::Markup(html! {
                            div class="ui-stacked-cards" {
                                p { "Tailscale service is running but needs authentication. Click the link below to complete login:" }
                                div class="login-url-container" {
                                    a target="_blank" rel="noopener noreferrer" class="login-url-link" data-tailscale-login-url {}
                                    (copy_url)
                                }
                                div class="login-instructions" {
                                    p { strong { "Instructions:" } }
                                    ol {
                                        li { "Click the authentication link above (opens in new tab)" }
                                        li { "Sign in to your Tailscale account" }
                                        li { "Authorize this device" }
                                        li { "Return here - the status should update automatically" }
                                    }
                                }
                            }
                        }),
                        ..Default::default()
                    })
                }
                div data-tailscale-authkey-section hidden {
                    (Card {
                        header: Some("Use an Auth Key".into()),
                        body_wrapper: true,
                        body: CardBody::Markup(html! {
                            div class="ui-stacked-cards" {
                                p class="alternative-text" {
                                    strong { "Alternative:" } " If the login link isn't working, you can use an auth key instead."
                                }
                                (auth_key)
                                div { (action("Authenticate", ButtonTone::Primary, "authkey", "Authenticating...")) }
                                p { "Get your auth key from the Tailscale admin console under Settings → Keys." }
                            }
                        }),
                        ..Default::default()
                    })
                }
            }
        },
        views: vec![DrillDownView {
            title: "Change tailnet name".into(),
            title_id: Some("tailscale-tailnet-heading".into()),
            back_label: "← Back".into(),
            seats: DrillDownViewSeats {
                section: vec![seat("data-tailscale-view", Some("tailnet"))],
                back: vec![seat("data-tailscale-back", None)],
            },
            body: html! {
                div class="ui-stacked-cards" {
                    (StatTiles {
                        label: "Current tailnet name".into(),
                        row: true,
                        tiles: vec![StatTile {
                            label: "Current tailnet name".into(),
                            reading: "Checking…".into(),
                            seats: StatTileSeats {
                                reading: vec![
                                    seat("data-tailscale-tailnet", None),
                                    seat("data-route-read", Some("/api/status/tailscale/config")),
                                ],
                                ..Default::default()
                            },
                            ..Default::default()
                        }],
                    })
                    (Card {
                        header: None,
                        body_wrapper: true,
                        body: CardBody::Markup(html! {
                            div class="ui-stacked-cards" {
                                (tailnet_input)
                                p id="tailscale-tailnet-help" { "You'll find it on the DNS page of your Tailscale account." }
                                div { (action("Save name", ButtonTone::Primary, "update-tailnet", "Saving…")) }
                            }
                        }),
                        ..Default::default()
                    })
                    (Card {
                        header: Some("When you save".into()),
                        body_wrapper: true,
                        body: CardBody::Markup(html! {
                            ul {
                                li { "HomeServer's website and Tailscale restart. Wait for them to come back, then refresh this page." }
                                li { "HomeServer makes a new security certificate that matches the new name." }
                                li { "Installed the old certificate on a phone or computer? Open HomeServer in a private (incognito) window on that device and download the new one. Until then, its browser may warn that the name doesn't match, both at home and away." }
                            }
                        }),
                        ..Default::default()
                    })
                }
            },
            ..DrillDownView::default()
        }],
        ..overview
    }.render();
    let feedback = ResultLine {
        words: String::new(),
        seats: ResultLineSeats { line: vec![seat("data-tailscale-feedback", None)], ..Default::default() },
        ..Default::default()
    };
    let admin = html! {
        (admin)
        (feedback)
        div class="tailscale-action-login" data-tailscale-action-login-section hidden {
            a target="_blank" rel="noopener noreferrer" data-tailscale-action-login-url {}
        }
    };
    IndicatorModal::ByRole {
        before: r#"<div class="tailscale-status-modal" data-modal-kind-body="tailscale">"#.into(),
        guest,
        admin,
        after: "</div>",
    }
}
