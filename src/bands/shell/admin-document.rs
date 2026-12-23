// Attendance is the sole content-admission event for this document. This fragment
// is never part of a fresh crown shell.
fn shell_admin_document_patch() -> String {
    use maud::{html, PreEscaped, Render};
    use xenia_kit::{
        composite::{InformedBoolean, PaneFrame, PaneTone, ScaleTone},
        fragment::DataSeat,
        ux::{Button, ButtonTone, Card, CardBody, DialogId, Hx, Size, Swap},
    };

    let guide = Button {
        tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true,
        left_icon: Some("ⓘ".into()), aria_label: Some("View Full Guide & Critical Warnings".into()),
        seats: vec![DataSeat::new("data-manager-open", Some("key-guide".into())).expect("valid seat")],
        ..Button::new("View Full Guide & Critical Warnings")
    };

    let mut pane = String::from(r####"      <section class="pane" id="pane-admin" data-pane-panel="admin" data-view-panel="admin" data-admin-only-pane="true" data-scaffold-root data-guest-id="admin" data-scaffold-version="1" role="tabpanel" aria-label="Admin">

        <div class="admin-tablet" data-admin-only="true" data-admin-viewport="admin">
          <section class="mb-6">
            __SYSTEM_FRAME_START__<div class="system-controls-container" aria-label="System controls">
              <div class="system-controls" data-admin-action-strip="wrapped-row" data-admin-action-strip-count="6">
"####);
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
    for button in [
        Button {
            tone: Some(ButtonTone::Primary), size: Some(Size::Medium), button_type: true, left_icon: Some("⬇".into()),
            seats: vec![seat("data-admin-action-id", Some("update")), seat("data-update-manager-open", None)],
            ..Button::new("Update")
        },
        power_action("Restart", "⟳", ButtonTone::Primary, "restart", "Restart the HomeServer now? It, and the network it runs, will be down until it is back, usually a few minutes."),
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
            ..Button::new("View Logs")
        },
    ] {
        pane.push_str(&button.render().into_string());
    }
    pane.push_str(r####"
                __HESTIA_CERTIFICATE_OPENER__
              </div>
              <div class="system-service-controls" data-admin-service-controls>
                __SSH_PASSWORD__
                __SSH_SERVICE__
                __SAMBA__
              </div>
              <div class="update-status-container" data-admin-action-result data-og-affordance="toast-mapped-to-result-strip" aria-live="polite"></div>
            </div>__SYSTEM_FRAME_END__
          </section>

          <section class="mb-6">
            __KEY_FRAME_START__<div class="key-manager">
              <div class="key-manager-content">
                <div class="key-manager-left">
                  <div class="security-status">
                    __VAULT_CARD__
                  </div>
                </div>
                <div class="key-manager-right"><div class="key-actions">
"####);
    for button in [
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
    ] {
        pane.push_str(&button.render().into_string());
    }
    pane.push_str(r####"
                </div></div>
              </div>
            </div>__KEY_FRAME_END__
          </section>

          <section class="mb-6">
            __DISK_FRAME_START__<div class="disk-manager">
              <div class="disk-manager-container">
                <div class="disk-column"><p class="admin-nas-status" data-admin-nas-status aria-live="polite"><span class="ui-skeleton__line ui-skeleton__line--medium" aria-hidden="true"></span></p><div class="disk-list" data-disk-census-readback="/api/v1/storage/disk/census" data-scaffold-slot="admin-disk-census" data-scaffold-placeholder="available devices"><div class="ui-skeleton" aria-hidden="true"><span class="ui-skeleton__line"></span><span class="ui-skeleton__line ui-skeleton__line--short"></span><span class="ui-skeleton__block"></span></div></div></div>
              </div>
              <div class="nas-setup-result" data-admin-nas-setup-result aria-live="polite"></div>
              __DRIVE_TEMPLATES__
            </div>__DISK_FRAME_END__
          </section>
        </div>
"####);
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
        }.into_string()
    };
    pane = pane.replace("__SSH_PASSWORD__", &service("ssh-password-authentication", InformedBoolean {
        icon: Some("🔒".into()), active_tone: ScaleTone::Warning,
        ..InformedBoolean::new("SSH Password Auth", xenia_kit::explain_dot!("SSH Password Auth", "Lets you sign in over SSH with a password instead of a key.", Does, "Turn off when SSH keys are set up."))
    })).replace("__SSH_SERVICE__", &service("ssh-service", InformedBoolean {
        active_tone: ScaleTone::Success,
        ..InformedBoolean::new("SSH Service", xenia_kit::explain_dot!("SSH Service", "Turns remote terminal access (SSH) on or off for this HomeServer.", Does, "Existing settings are kept when stopped."))
    })).replace("__SAMBA__", &service("samba-file-sharing", InformedBoolean {
        active_tone: ScaleTone::Success,
        ..InformedBoolean::new("Samba File Sharing", xenia_kit::explain_dot!("Samba File Sharing", "Shares your NAS folders over your local network (SMB).", Does, "Devices on the LAN will lose share access when off."))
    }));
    let vault = Card {
        body: CardBody::Markup(html! { div class="status-item" { span class="status-icon secure" { "🛡" } div class="status-details" { p { "This is the key to your vault. When you boot your HOMESERVER and visit home.arpa, this is what unlocks your encrypted storage system - just like unlocking your smartphone. Your /vault partition contains the sensitive keys stored on the device. Unlock the vault and everything HOMESERVER specifically stores is accessible. This is the device's master key." } } } }),
        footer: vec![guide], ..Card::default()
    };
    pane = pane.replace("__VAULT_CARD__", &vault.render().into_string());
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
    pane = pane.replace("__DRIVE_TEMPLATES__", &html! { template data-drive-card-template { (drive_card) } template data-drive-empty-template { (empty_card) } template data-nas-census-refresh-template { (refresh) } template data-drive-copy-template { (copy) } }.into_string());
    for (start, end, tone, title) in [
        ("__SYSTEM_FRAME_START__", "__SYSTEM_FRAME_END__", PaneTone::Accent, None),
        ("__KEY_FRAME_START__", "__KEY_FRAME_END__", PaneTone::Info, Some("⚿ Key Management".to_string())),
        ("__DISK_FRAME_START__", "__DISK_FRAME_END__", PaneTone::Success, None),
    ] {
        let (before, rest) = pane.split_once(start).expect("frame start");
        let (body, after) = rest.split_once(end).expect("frame end");
        let frame = PaneFrame { tone, title, body: PreEscaped(body.to_string()), ..PaneFrame::default() };
        pane = format!("{}{}{}", before, frame.render().into_string(), after);
    }
    pane.push_str(&shell_admin_dialogs().into_string());
    pane.push_str("\n      </section>\n");
    pane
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
        (dialog("admin-appliance-logs-clear-confirm", "Clear the activity log?", DialogSize::Small,
            html! { p { "All activity entries will be permanently deleted." } })
            .with_action_row(ActionRow::new(
                Button { tone: Some(ButtonTone::Secondary), seats: vec![DataSeat::new("data-admin-log-cancel", None).expect("valid seat")], ..Button::dismiss("Cancel") },
                Button { tone: Some(ButtonTone::Danger), button_type: true,
                    hx: Hx { post: Some("/admit/admin/action/view-logs-clear".into()), target: Some("#admin-log-slot".into()), swap: Some(Swap::InnerHtml), disabled_elt: Some("this".into()), trigger: Some("click queue:none".into()), ..Hx::default() },
                    seats: vec![DataSeat::new("data-admin-log-clear", None).expect("valid seat")], ..Button::new("Clear log") }
            )))
        (dialog("admin-user-keys", "Your Keys", DialogSize::Large, html! { div id="admin-user-keys-slot" {} })
            .with_seats(DialogSeats {
                dialog: vec![DataSeat::new("data-keys-modal", None).expect("valid seat")],
                ..DialogSeats::default()
            }))
    }
}
