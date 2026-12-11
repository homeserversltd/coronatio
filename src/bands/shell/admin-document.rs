// Attendance is the sole content-admission event for this document. This fragment
// is never part of a fresh crown shell.
fn shell_admin_document_patch() -> String {
    use maud::Render;
    use xenia_kit::{
        fragment::DataSeat,
        ux::{Button, ButtonTone, DialogId, Hx, Size, Swap},
    };

    let mut pane = String::from(r####"      <section class="pane" id="pane-admin" data-pane-panel="admin" data-view-panel="admin" data-admin-only-pane="true" data-scaffold-root data-guest-id="admin" data-scaffold-version="1" role="tabpanel" aria-label="Admin">

        <div class="admin-tablet" data-admin-only="true" data-admin-viewport="admin">
          <section class="mb-6" style="margin-bottom: 0.5rem">
            <div class="system-controls-container ui-panel" aria-label="System controls">
              <div class="system-controls" data-admin-action-strip="wrapped-row" data-admin-action-strip-count="6">
                <button type="button" class="ui-button ui-button--primary ui-button--medium system-controls-btn" data-admin-action-id="update" data-update-manager-open><span class="admin-action-icon">⬇</span><span>Update</span></button>
                <button type="button" class="ui-button ui-button--primary ui-button--medium system-controls-btn" data-admin-action-id="restart" hx-post="/admit/admin/action/restart" hx-target="[data-admin-action-result]" hx-swap="innerHTML" hx-disabled-elt="this" hx-confirm="Restart the HomeServer now? It, and the network it runs, will be down until it is back, usually a few minutes."><span class="admin-action-icon">⟳</span><span>Restart</span></button>
                <button type="button" class="ui-button ui-button--danger ui-button--medium system-controls-btn" data-admin-action-id="shutdown" hx-post="/admit/admin/action/shutdown" hx-target="[data-admin-action-result]" hx-swap="innerHTML" hx-disabled-elt="this" hx-confirm="Shut down the HomeServer now? It, and the network it runs, will stay off until someone turns it on again."><span class="admin-action-icon">⏻</span><span>Shutdown</span></button>
                <button type="button" class="ui-button ui-button--primary ui-button--medium system-controls-btn" data-admin-only="true" data-crown-dialog-open="admin-restart" aria-haspopup="dialog" aria-controls="admin-restart"><span class="admin-action-icon">↻</span><span>Restart Website</span></button>
                <button type="button" class="ui-button ui-button--secondary ui-button--medium system-controls-btn" data-admin-action-id="view-logs" data-admin-only="true" data-crown-dialog-open="admin-appliance-logs" aria-haspopup="dialog" aria-controls="admin-appliance-logs" hx-get="/admit/admin/action/view-logs" hx-trigger="click queue:none" hx-target="#admin-log-slot" hx-swap="innerHTML"><span class="admin-action-icon">▤</span><span>View Logs</span></button>
                __HESTIA_CERTIFICATE_OPENER__
              </div>
              <div class="system-service-controls" data-admin-service-controls>
                <div class="ssh-controls">
                  <div class="ssh-control ui-panel ui-panel--filled" data-service-card="ssh-password-authentication" hx-get="/admit/admin/service/ssh-password-authentication" hx-trigger="admin-ready" hx-target="this" hx-swap="innerHTML"><div class="ssh-status" data-admin-toggle-card="ssh-password-authentication"><h3>SSH Password Authentication</h3><div class="ssh-toggle"><span class="toggle-label">Loading…</span></div></div></div>
                  <div class="ssh-control ui-panel ui-panel--filled" data-service-card="ssh-service" hx-get="/admit/admin/service/ssh-service" hx-trigger="admin-ready" hx-target="this" hx-swap="innerHTML"><div class="ssh-status" data-admin-toggle-card="ssh-service"><h3>SSH Service</h3><div class="ssh-toggle"><span class="toggle-label">Loading…</span></div></div></div>
                </div>
                <div class="samba-control ui-panel ui-panel--filled" data-service-card="samba-file-sharing" hx-get="/admit/admin/service/samba-file-sharing" hx-trigger="admin-ready" hx-target="this" hx-swap="innerHTML"><div class="samba-status" data-admin-toggle-card="samba-file-sharing"><h3>Samba File Sharing</h3><div class="samba-toggle"><span class="toggle-label">Loading…</span></div></div></div>
              </div>
              <div class="update-status-container" data-admin-action-result data-og-affordance="toast-mapped-to-result-strip" aria-live="polite"></div>
            </div>
          </section>

          <section class="mb-6" style="margin-bottom: 0.5rem">
            <div class="key-manager ui-panel">
              <h3><span class="admin-action-icon">⚿</span> Key Management</h3>
              <div class="key-manager-content">
                <div class="key-manager-left">
                  <div class="security-status">
                    <div class="status-item"><span class="status-icon secure">🛡</span><div class="status-details"><p>This is the key to your vault. When you boot your HOMESERVER and visit home.arpa, this is what unlocks your encrypted storage system - just like unlocking your smartphone. Your /vault partition contains the sensitive keys stored on the device. Unlock the vault and everything HOMESERVER specifically stores is accessible. This is the device's master key."####);
    let guide_label = "View Full Guide & Critical Warnings";
    let guide = Button {
        tone: Some(ButtonTone::Secondary),
        size: Some(Size::Small),
        button_type: true,
        left_icon: Some("ⓘ".into()),
        aria_label: Some(guide_label.into()),
        seats: vec![DataSeat::new("data-manager-open", Some("key-guide".into())).expect("valid seat")],
        ..Button::new(guide_label)
    };
    pane.push_str(&guide.render().into_string());
    pane.push_str(r####"</p></div></div>
                  </div>
                </div>
                <div class="key-manager-right"><div class="key-actions">
"####);
    for button in [
        Button {
            tone: Some(ButtonTone::Primary),
            size: Some(Size::Large),
            full_width: true,
            button_type: true,
            title: Some("Choose a new encryption password for the system vault, your mounted NAS drives, or both.".into()),
            seats: vec![DataSeat::new("data-manager-open", Some("create-key".into())).expect("valid seat")],
            ..Button::new("+ Set New Encryption Key")
        },
        Button {
            tone: Some(ButtonTone::Primary),
            size: Some(Size::Large),
            full_width: true,
            button_type: true,
            title: Some("Copy this HomeServer's current NAS key from the vault onto an encrypted drive.".into()),
            seats: vec![DataSeat::new("data-manager-open", Some("update-key".into())).expect("valid seat")],
            ..Button::new("⟳ Sync Vault Key to Drive")
        },
        Button {
            tone: Some(ButtonTone::Primary),
            size: Some(Size::Large),
            full_width: true,
            button_type: true,
            title: Some("Update the system administrator password".into()),
            seats: vec![DataSeat::new("data-manager-open", Some("admin-password".into())).expect("valid seat")],
            ..Button::new("🔒 Admin Password")
        },
        Button {
            tone: Some(ButtonTone::Secondary),
            size: Some(Size::Large),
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
            </div>
          </section>

          <section class="mb-6" style="margin-bottom: 0.5rem">
            <div class="disk-manager ui-panel">
              <div class="disk-manager-container">
                <div class="disk-column"><p class="admin-nas-status" data-admin-nas-status aria-live="polite"><span class="ui-skeleton__line ui-skeleton__line--medium" aria-hidden="true"></span></p><div class="disk-list" data-disk-census-readback="/api/v1/storage/disk/census" data-scaffold-slot="admin-disk-census" data-scaffold-placeholder="available devices"><div class="ui-skeleton" aria-hidden="true"><span class="ui-skeleton__line"></span><span class="ui-skeleton__line ui-skeleton__line--short"></span><span class="ui-skeleton__block"></span></div></div></div>
              </div>
              <div class="nas-setup-result" data-admin-nas-setup-result aria-live="polite"></div>
            </div>
          </section>
        </div>
"####);
    pane.push_str(&shell_admin_dialogs().into_string());
    pane.push_str("\n      </section>\n");
    pane
}

fn shell_admin_dialogs() -> maud::Markup {
    use maud::html;
    use xenia_kit::{fragment::DataSeat, ux::{Dialog, DialogId, DialogSeats, DialogSize, Form}};

    let dialog = |id, title, size, body| {
        Dialog::new(DialogId::new(id).expect("valid Admin dialog id"), title, size, body)
    };
    html! {
        (dialog("admin-restart", "Restart", DialogSize::Large, html! { div id="admin-restart-slot" {} }))
        // The kit's in-form layout keeps the log footer pinned inside one HTMX slot.
        // Paging and Clear are non-submit buttons; their requests still belong to HTMX.
        (dialog("admin-appliance-logs", "Appliance Logs", DialogSize::Full,
            Form::render_dialog("admin-log-slot", html! {})))
        (dialog("admin-user-keys", "Your Keys", DialogSize::Large, html! { div id="admin-user-keys-slot" {} })
            .with_seats(DialogSeats {
                dialog: vec![DataSeat::new("data-keys-modal", None).expect("valid seat")],
                ..DialogSeats::default()
            }))
    }
}
