// Attendance is the sole content-admission event for this document. This fragment
// is never part of a fresh crown shell.
fn shell_admin_document_patch() -> &'static str {
    r####"      <section class="pane" id="pane-admin" data-pane-panel="admin" data-view-panel="admin" data-admin-only-pane="true" data-scaffold-root data-guest-id="admin" data-scaffold-version="1" role="tabpanel" aria-label="Admin">

        <div class="admin-tablet" data-admin-only="true" data-admin-viewport="admin">
          <section class="mb-6" style="margin-bottom: 0.5rem">
            <div class="system-controls-container ui-panel" aria-label="System controls">
              <div class="system-controls" data-admin-action-strip="wrapped-row" data-admin-action-strip-count="6">
                <button type="button" class="ui-button ui-button--primary ui-button--medium system-controls-btn" data-admin-action-id="update" data-update-manager-open><span class="admin-action-icon">⬇</span><span>Update</span></button>
                <button type="button" class="ui-button ui-button--primary ui-button--medium system-controls-btn" data-admin-action-id="restart" hx-post="/admit/admin/action/restart" hx-target="[data-admin-action-result]" hx-swap="innerHTML" hx-disabled-elt="this" hx-confirm="Restart the HomeServer now? It, and the network it runs, will be down until it is back, usually a few minutes."><span class="admin-action-icon">⟳</span><span>Restart</span></button>
                <button type="button" class="ui-button ui-button--danger ui-button--medium system-controls-btn" data-admin-action-id="shutdown" hx-post="/admit/admin/action/shutdown" hx-target="[data-admin-action-result]" hx-swap="innerHTML" hx-disabled-elt="this" hx-confirm="Shut down the HomeServer now? It, and the network it runs, will stay off until someone turns it on again."><span class="admin-action-icon">⏻</span><span>Shutdown</span></button>
                <button type="button" class="ui-button ui-button--primary ui-button--medium system-controls-btn" data-admin-only="true" data-crown-dialog-open="admin-restart" aria-haspopup="dialog" aria-controls="admin-restart"><span class="admin-action-icon">↻</span><span>Restart Website</span></button>
                <button type="button" class="ui-button ui-button--secondary ui-button--medium system-controls-btn" data-admin-action-id="view-logs" data-admin-only="true" data-crown-dialog-open="admin-appliance-logs" aria-haspopup="dialog" aria-controls="admin-appliance-logs" hx-get="/admit/admin/action/view-logs" hx-trigger="click queue:none" hx-target="#admin-log-slot" hx-swap="innerHTML"><span class="admin-action-icon">▤</span><span>View Logs</span></button>
                <button type="button" class="ui-button ui-button--primary ui-button--medium system-controls-btn" data-hestia-certificate-open><span class="admin-action-icon">◆</span><span>Install Certificate</span></button>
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
                    <div class="status-item"><span class="status-icon secure">🛡</span><div class="status-details"><p>This is the key to your vault. When you boot your HOMESERVER and visit home.arpa, this is what unlocks your encrypted storage system - just like unlocking your smartphone. Your /vault partition contains the sensitive keys stored on the device. Unlock the vault and everything HOMESERVER specifically stores is accessible. This is the device's master key.<button type="button" class="ui-button ui-button--secondary ui-button--small" data-manager-open="key-guide" aria-label="View Full Guide &amp; Critical Warnings"><span>ⓘ</span> View Full Guide &amp; Critical Warnings</button></p></div></div>
                  </div>
                </div>
                <div class="key-manager-right"><div class="key-actions">
                  <button type="button" class="ui-button ui-button--primary ui-button--large ui-button--full-width" data-manager-open="create-key" title="Choose a new encryption password for the system vault, your mounted NAS drives, or both."><span>+ Set New Encryption Key</span></button>
                  <button type="button" class="ui-button ui-button--primary ui-button--large ui-button--full-width" data-manager-open="update-key" title="Copy this HomeServer's current NAS key from the vault onto an encrypted drive."><span>⟳ Sync Vault Key to Drive</span></button>
                  <button type="button" class="ui-button ui-button--primary ui-button--large ui-button--full-width" data-manager-open="admin-password" title="Update the system administrator password"><span>🔒 Admin Password</span></button>
                  <button type="button" class="ui-button ui-button--secondary ui-button--large ui-button--full-width" data-admin-only="true" data-crown-dialog-open="admin-user-keys" aria-haspopup="dialog" aria-controls="admin-user-keys" hx-get="/admit/admin/user-keys" hx-trigger="click queue:none" hx-target="#admin-user-keys-slot" hx-swap="innerHTML">Your Keys</button>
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
        <dialog class="crown-dialog" id="admin-restart" data-size="large" aria-labelledby="admin-restart-title">
          <button type="button" class="crown-dialog__close" data-modal-dismiss aria-label="Close">×</button>
          <h2 class="crown-dialog__title" id="admin-restart-title">Restart</h2>
          <div id="admin-restart-slot" style="display: contents"></div>
        </dialog>
        <dialog class="crown-dialog" id="admin-appliance-logs" data-size="full" aria-labelledby="admin-appliance-logs-title">
          <button type="button" class="crown-dialog__close" data-modal-dismiss aria-label="Close">×</button>
          <h2 class="crown-dialog__title" id="admin-appliance-logs-title">Appliance Logs</h2>
          <!-- Keep one swap target without wrapping the scrolling body and pinned actions in a layout box. -->
          <div id="admin-log-slot" style="display: contents"></div>
        </dialog>
        <dialog class="crown-dialog" id="admin-user-keys" data-size="large" aria-labelledby="admin-user-keys-title" data-modal-sticky>
          <button type="button" class="crown-dialog__close" data-modal-dismiss aria-label="Close">×</button>
          <h2 class="crown-dialog__title" id="admin-user-keys-title">Your Keys</h2>
          <div id="admin-user-keys-slot" style="display: contents"></div>
        </dialog>
      </section>
"####
}
