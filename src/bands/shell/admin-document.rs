
// Attendance is the sole content-admission event for this document. This fragment
// is never part of a fresh crown shell.
pub(super) fn shell_admin_pane_body(hestia_certificate_opener: maud::Markup) -> maud::Markup {
    use maud::html;
    use xenia_kit::{
        composite::{InformedBoolean, PaneFrame, PaneTone, ScaleTone},
        fragment::DataSeat,
        ux::{ActionRow, Button, ButtonTone, Card, CardBody, Checkbox, Dialog, DialogId, DialogSeats, DialogSize, Hx, Input, Size, Swap},
    };

    let guide = Button {
        tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true,
        left_icon: Some("ⓘ".into()), aria_label: Some("View Full Guide & Critical Warnings".into()),
        seats: vec![DataSeat::new("data-manager-open", Some("key-guide".into())).expect("valid seat")],
        ..Button::new("View Full Guide & Critical Warnings")
    };

    let seat = |name, value: Option<&str>| DataSeat::new(name, value.map(str::to_owned)).expect("valid admin seat");
    let power_action = |label: &str, icon: &str, tone, id: &str, confirm: &str| Button {
        tone: Some(tone), size: Some(Size::Medium), button_type: true, left_icon: Some(icon.into()),
        hx: Hx {
            post: Some(format!("/admit/admin/action/{id}")), target: Some("[data-admin-action-result]".into()),
            swap: Some(Swap::InnerHtml), disabled_elt: Some("this".into()), confirm: Some(confirm.into()),
            ..Hx::default()
        },
        seats: vec![seat("data-admin-action-id", Some(id))], ..Button::new(label)
    };
    let system_actions = [
        Button {
            tone: Some(ButtonTone::Primary), size: Some(Size::Medium), button_type: true, left_icon: Some("⬇".into()),
            seats: vec![seat("data-admin-action-id", Some("update")), seat("data-update-manager-open", None)],
            ..Button::new("Update")
        },
        power_action("Restart", "⟳", ButtonTone::Warning, "restart", "Restart the HomeServer now? It, and the network it runs, will be down until it is back, usually a few minutes."),
        power_action("Shutdown", "⏻", ButtonTone::Danger, "shutdown", "Shut down the HomeServer now? It, and the network it runs, will stay off until someone turns it on again."),
        Button {
            tone: Some(ButtonTone::Primary), size: Some(Size::Medium), button_type: true, left_icon: Some("↻".into()),
            crown_dialog_open: Some(DialogId::new("admin-restart").expect("valid dialog id")),
            seats: vec![seat("data-admin-only", Some("true"))], ..Button::new("Restart Services")
        },
        Button {
            tone: Some(ButtonTone::Secondary), size: Some(Size::Medium), button_type: true, left_icon: Some("▤".into()),
            crown_dialog_open: Some(DialogId::new("admin-appliance-logs").expect("valid dialog id")),
            hx: Hx { get: Some("/admit/admin/action/view-logs".into()), trigger: Some("click queue:none".into()), target: Some("#admin-log-slot".into()), swap: Some(Swap::InnerHtml), ..Hx::default() },
            seats: vec![seat("data-admin-action-id", Some("view-logs")), seat("data-admin-only", Some("true"))],
            ..Button::new("View Activity")
        },
    ];
    let key_actions = [
        Button {
            tone: Some(ButtonTone::Primary),
            size: Some(Size::Medium),
            full_width: true,
            button_type: true,
            title: Some("Choose a new encryption password for the system vault, your mounted NAS drives, or both.".into()),
            seats: vec![DataSeat::new("data-manager-open", Some("create-key".into())).expect("valid seat")],
            ..Button::new("+ Set New Encryption Key")
        },
        Button {
            tone: Some(ButtonTone::Primary),
            size: Some(Size::Medium),
            full_width: true,
            button_type: true,
            title: Some("Copy this HomeServer's current NAS key from the vault onto an encrypted drive.".into()),
            seats: vec![DataSeat::new("data-manager-open", Some("update-key".into())).expect("valid seat")],
            ..Button::new("⟳ Sync Vault Key to Drive")
        },
        Button {
            tone: Some(ButtonTone::Primary),
            size: Some(Size::Medium),
            full_width: true,
            button_type: true,
            title: Some("Update the system administrator password".into()),
            seats: vec![DataSeat::new("data-manager-open", Some("admin-password".into())).expect("valid seat")],
            ..Button::new("🔒 Admin Password")
        },
        Button {
            tone: Some(ButtonTone::Secondary),
            size: Some(Size::Medium),
            full_width: true,
            button_type: true,
            crown_dialog_open: Some(DialogId::new("admin-user-keys").expect("valid id")),
            hx: Hx {
                get: Some("/admit/admin/user-keys".into()),
                trigger: Some("click queue:none".into()),
                target: Some("#admin-user-keys-slot".into()),
                swap: Some(Swap::InnerHtml),
                ..Hx::default()
            },
            seats: vec![DataSeat::new("data-admin-only", Some("true".into())).expect("valid seat")],
            ..Button::new("Your Keys")
        },
    ];
    let service = |id: &str, mut pill: InformedBoolean| {
        pill.disabled = true;
        pill.aria_label = Some(format!("{} — state loading", pill.label));
        pill.seats = vec![DataSeat::new("data-admin-toggle-card", Some(id.into())).expect("valid seat")];
        html! {
            div class="admin-service-pill-host" data-service-card=(id)
                hx-get=(format!("/admit/admin/service/{id}")) hx-trigger="admin-ready" hx-target="this" hx-swap="innerHTML" {
                (pill)
                span data-native-read-status=(id) { span class="toggle-label" aria-live="polite" { "Loading…" } }
            }
        }
    };
    let services = [service("ssh-password-authentication", InformedBoolean {
        icon: Some("🔒".into()), active_tone: ScaleTone::Warning,
        ..InformedBoolean::new("SSH Password Auth", xenia_kit::explain_dot!("SSH Password Auth", "Lets you sign in over SSH with a password instead of a key.", Does, "Turn off when SSH keys are set up."))
    }), service("ssh-service", InformedBoolean {
        active_tone: ScaleTone::Success,
        ..InformedBoolean::new("SSH Service", xenia_kit::explain_dot!("SSH Service", "Turns remote terminal access (SSH) on or off for this HomeServer.", Does, "Existing settings are kept when stopped."))
    }), service("samba-file-sharing", InformedBoolean {
        active_tone: ScaleTone::Success,
        ..InformedBoolean::new("Samba File Sharing", xenia_kit::explain_dot!("Samba File Sharing", "Shares your NAS folders over your local network (SMB).", Does, "Devices on the LAN will lose share access when off."))
    }), service("passwordless-sudo", InformedBoolean {
        active_tone: ScaleTone::Warning,
        ..InformedBoolean::new("Passwordless sudo", xenia_kit::explain_dot!("Passwordless sudo", "Lets the owner use sudo without entering their account password.", Does, "Turn off to require the owner password."))
    })];
    let vault = Card {
        body: CardBody::Markup(html! { div class="status-item" { span class="status-icon secure" { "🛡" } div class="status-details" { p { "This is the key to your vault. When you boot your HOMESERVER and visit home.arpa, this is what unlocks your encrypted storage system - just like unlocking your smartphone. Your /vault partition contains the sensitive keys stored on the device. Unlock the vault and everything HOMESERVER specifically stores is accessible. This is the device's master key." } } } }),
        footer: vec![guide], ..Card::default()
    };
    let drive_card = Card {
        seats: vec![DataSeat::new("data-drive-card", None).expect("valid seat")],
        body: CardBody::Markup(html! { div class="drive-card-content" { span class="disk-icon" aria-hidden="true" { "▣" } div class="disk-info" { div class="disk-name" {} div class="drive-card-facts" {} p class="drive-card-status" {} p class="drive-card-space" hidden {} span class="drive-space-bar" aria-hidden="true" hidden { span class="drive-space-fill" {} } p class="drive-card-hint" hidden {} } } }),
        ..Card::default()
    };
    let empty_card = Card { body: CardBody::Markup(html! { div class="drive-card-content" { span class="disk-icon" aria-hidden="true" { "▣" } div class="disk-info" { div class="disk-name" { "No disks found." } } } }), ..Card::default() };
    let refresh = Button {
        tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true,
        seats: vec![DataSeat::new("data-nas-census-refresh", None).expect("valid refresh seat")],
        ..Button::new("Read disk status again")
    };
    let copy = Button {
        tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true,
        seats: vec![DataSeat::new("data-drive-copy", None).expect("valid copy seat")],
        ..Button::new("Copy")
    };

    let system_frame = PaneFrame {
        tone: PaneTone::Accent,
        body: html! {
            div class="system-controls-container" aria-label="System controls" {
                div class="system-controls" data-admin-action-strip="wrapped-row" data-admin-action-strip-count="6" {
                    @for button in &system_actions { (button) }
                    (hestia_certificate_opener)
                }
                div class="system-service-controls" data-admin-service-controls {
                    @for service in &services { (service) }
                }
                div class="update-status-container" data-admin-action-result data-og-affordance="toast-mapped-to-result-strip" aria-live="polite" {}
            }
        },
        ..PaneFrame::default()
    };
    let breaker_dialog = Dialog::new(
        DialogId::new("manager-flip-breaker-dialog").expect("valid dialog id"),
        "Flip the Breaker (Remove Factory Sticker)",
        DialogSize::Medium,
        html! {
            p { strong { "Your physical Appliance Skeleton Key sticker will permanently stop working as a device password and vault recovery key." } }
            p { "HOMESERVER LLC cannot recover your device if you forget your Owner Password." }
            p { "Update your offline Backblaze disaster-recovery records. This action does not update them for you." }
            p { "If individual web app accounts (such as Forgejo, FileBrowser, or Calibre-Web) still use the initial sticker password, change it inside each app." }
            (Input {
                label: Some("Current Owner Password".into()), kind: Some("password".into()),
                autocomplete: Some("current-password".into()), size: Some(Size::Medium),
                seats: vec![seat("data-keyman-breaker-password", None)], ..Input::default()
            })
            (Checkbox {
                label: "I understand that my Appliance Skeleton Key sticker will no longer recover the device and this cannot be undone.".into(),
                seats: vec![seat("data-keyman-breaker-ack", None)], ..Checkbox::default()
            })
            p data-manager-route-state aria-live="polite" hidden {}
        },
    ).with_seats(DialogSeats {
        dialog: vec![seat("data-manager-modal", Some("flip-breaker"))],
        close: vec![seat("data-manager-close", None)],
        ..DialogSeats::default()
    }).with_action_row(ActionRow::new(
        Button { tone: Some(ButtonTone::Secondary), seats: vec![seat("data-manager-close", None)], ..Button::dismiss("Cancel") },
        Button {
            tone: Some(ButtonTone::Danger), button_type: true, disabled: true,
            seats: vec![seat("data-manager-confirm", None)], ..Button::new("Permanently Remove Factory Sticker")
        },
    ));
    let key_frame = PaneFrame {
        tone: PaneTone::Info,
        title: Some("⚿ Key Management".into()),
        body: html! {
            div class="key-manager" {
                div class="key-manager-content" {
                    div class="key-manager-left" {
                        div class="security-status" {
                            (vault)
                        }
                    }
                    div class="key-manager-right" {
                        div class="key-actions" {
                            @for button in &key_actions { (button) }
                        }
                        div {
                            (Button {
                                tone: Some(ButtonTone::Danger), size: Some(Size::Medium), button_type: true,
                                seats: vec![seat("data-manager-open", Some("flip-breaker"))],
                                ..Button::new("Flip the Breaker (Remove Factory Sticker)")
                            })
                        }
                        template data-manager-dialog-template="flip-breaker" { (breaker_dialog) }
                    }
                }
            }
        },
        ..PaneFrame::default()
    };
    let disk_frame = PaneFrame {
        tone: PaneTone::Success,
        body: html! {
            div class="disk-manager" {
                div class="disk-manager-container" {
                    div class="disk-column" {
                        p class="admin-nas-status" data-admin-nas-status aria-live="polite" {
                            span class="ui-skeleton__line ui-skeleton__line--medium" aria-hidden="true" {}
                        }
                        div class="disk-list" data-disk-census-readback="/api/v1/storage/disk/census" data-scaffold-slot="admin-disk-census" data-scaffold-placeholder="available devices" {
                            div class="ui-skeleton" aria-hidden="true" {
                                span class="ui-skeleton__line" {}
                                span class="ui-skeleton__line ui-skeleton__line--short" {}
                                span class="ui-skeleton__block" {}
                            }
                        }
                    }
                }
                div class="nas-setup-result" data-admin-nas-setup-result aria-live="polite" {}
                template data-drive-card-template { (drive_card) }
                template data-drive-empty-template { (empty_card) }
                template data-nas-census-refresh-template { (refresh) }
                template data-drive-copy-template { (copy) }
            }
        },
        ..PaneFrame::default()
    };
    html! {
        div class="admin-tablet" data-admin-only="true" data-admin-viewport="admin" {
            section class="mb-6" {
                (system_frame)
            }
            section class="mb-6" {
                (key_frame)
            }
            section class="mb-6" {
                (disk_frame)
            }
        }
        (shell_admin_dialogs())
    }
}

fn shell_admin_dialogs() -> maud::Markup {
    use maud::html;
    use xenia_kit::{fragment::DataSeat, ux::{ActionRow, Button, ButtonTone, Dialog, DialogId, DialogSeats, DialogSize, Form, Hx, Swap}};

    let dialog = |id, title, size, body| {
        Dialog::new(DialogId::new(id).expect("valid Admin dialog id"), title, size, body)
    };
    html! {
        (dialog("admin-restart", "Restart Services", DialogSize::Large, html! { div id="admin-restart-slot" {} }))
        // The kit's in-form layout keeps the log footer pinned inside one HTMX slot.
        // Paging and Clear are non-submit buttons; their requests still belong to HTMX.
        (dialog("admin-appliance-logs", "Activity", DialogSize::Full,
            Form::render_dialog("admin-log-slot", html! {})))
        (dialog("admin-appliance-logs-clear-confirm", "Clear activity?", DialogSize::Small,
            html! { p { "All activity entries will be deleted. If entries were deleted, one entry noting that you cleared it will remain." } })
            .with_action_row(ActionRow::new(
                Button { tone: Some(ButtonTone::Secondary), seats: vec![DataSeat::new("data-admin-log-cancel", None).expect("valid seat")], ..Button::dismiss("Cancel") },
                Button { tone: Some(ButtonTone::Danger), button_type: true,
                    hx: Hx { post: Some("/admit/admin/action/view-logs-clear".into()), target: Some("#admin-log-slot".into()), swap: Some(Swap::InnerHtml), disabled_elt: Some("this".into()), trigger: Some("click queue:none".into()), ..Hx::default() },
                    seats: vec![DataSeat::new("data-admin-log-clear", None).expect("valid seat")], ..Button::new("Clear activity") }
            )))
        (dialog("admin-appliance-logs-verbose-confirm", "Increase recording detail?", DialogSize::Small,
            html! { p { "This level writes heavily to the solid-state drive (SSD) and can wear it faster. Return to Basic when you finish troubleshooting." } })
            .with_action_row(ActionRow::new(
                Button { tone: Some(ButtonTone::Secondary), ..Button::dismiss("Cancel") },
                Button { tone: Some(ButtonTone::Danger), button_type: true,
                    seats: vec![DataSeat::new("data-admin-log-level-confirm", None).expect("valid seat")], ..Button::new("Turn on") }
            )))
        (dialog("admin-user-keys", "Your Keys", DialogSize::Large, html! { div id="admin-user-keys-slot" {} })
            .with_seats(DialogSeats {
                dialog: vec![DataSeat::new("data-keys-modal", None).expect("valid seat")],
                ..DialogSeats::default()
            }))
    }
}
