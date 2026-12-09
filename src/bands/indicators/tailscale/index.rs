pub(crate) fn tailscale_manifest() -> IndicatorManifest {
    IndicatorManifest { id: "tailscale", topic_id: "tailscale.status", order: 10, title: "Tailscale Configuration", icon_id: "network-wired", initial_state: "loading", admin_interactive: true, render_indicator: render_tailscale_indicator, render_modal: render_tailscale_modal, collector: Some(tailscale_collector) }
}

fn render_tailscale_indicator(ctx: IndicatorRenderContext) -> String { let _ = ctx.session; r##"<button type="button" class="indicator loading tailscale-indicator" data-indicator="tailscale" data-modal-kind="tailscale" data-modal-title="Tailscale Configuration" aria-label="Tailscale Status" title="Checking Tailscale status…"><svg class="indicator-icon" data-packed-icon="network-wired" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 5h16v8H4V5zm2 2v4h12V7H6zm5 8h2v2h7v2h-2v-2H4v-2h7v-2z"/></svg></button>"##.to_string() }
fn render_tailscale_modal(ctx: IndicatorRenderContext) -> String {
    let _ = ctx.session;
    let update_tailnet_dot = maud::Render::render(&xenia_kit::explain_dot!(
        "Update Tailnet",
        "Reads this server's tailnet name from Tailscale and updates DNS entries and TLS certificates to match.",
        Does,
        "Restarts the website and Tailscale service."
    ));
    r##"<div class="tailscale-status-modal" data-modal-kind-body="tailscale" data-flask-react-quarry="TailscaleIndicator">
        <section data-tailscale-view="overview" aria-label="Overview">
          <div class="status-section"><p class="status-text loading" data-modal-status data-route-read="/api/status/tailscale"><span data-spinner>⟳</span> LOADING...</p></div>
          ${indicatorAdminSection(`<div class="current-tailnet"><span class="label">Current Tailnet:</span><span class="value" data-tailscale-tailnet data-route-read="/api/status/tailscale/config">Loading...</span></div>
          <ul class="ui-setting-rows" aria-label="Tailscale settings">
            <li class="ui-setting-rows__item">
              <button type="button" class="ui-button ui-button--plain ui-button--full-width ui-setting-row ui-setting-row--inline" data-tailscale-open-view="settings">
                <span class="ui-setting-row__text"><span class="ui-setting-row__label">Settings</span></span>
                <span class="ui-button__icon" aria-hidden="true">›</span>
              </button>
            </li>
          </ul>`)}
        </section>
        ${headerState.isAdmin ? `
        <section data-tailscale-view="settings" aria-labelledby="tailscale-settings-heading" hidden>
          <div class="ui-detail-sheet__head">
            <button type="button" class="ui-button ui-button--secondary ui-button--small" data-tailscale-back>← Back</button>
            <h3 class="ui-detail-sheet__name" id="tailscale-settings-heading">Settings</h3>
          </div>
          <div class="controls-section">
            <div class="connection-buttons">
              <button type="button" class="primary-button" data-tailscale-action="connect" data-modal-fetch="/api/status/tailscale/connect" data-method="POST" data-operation-label="Connecting...">Connect</button>
              <button type="button" class="primary-button" data-tailscale-action="disconnect" data-modal-fetch="/api/status/tailscale/disconnect" data-method="POST" data-operation-label="Disconnecting...">Disconnect</button>
            </div>
            <div class="service-controls">
              <button type="button" class="primary-button" data-tailscale-action="enable" data-modal-fetch="/api/status/tailscale/enable" data-method="POST" data-operation-label="Enabling...">Enable Service</button>
              <button type="button" class="primary-button" data-tailscale-action="disable" data-modal-fetch="/api/status/tailscale/disable" data-method="POST" data-operation-label="Disabling...">Disable Service</button>
            </div>
          </div>
          <div class="config-form"><div class="button-row">
            <button type="button" class="primary-button" data-tailscale-action="update-tailnet" data-modal-fetch="/api/status/tailscale/update-tailnet" data-method="POST" data-operation-label="Updating...">Update Tailnet</button>
            __TAILSCALE_UPDATE_TAILNET_DOT__
          </div></div>
          <div class="login-required-section" data-tailscale-login-section hidden>
            <div class="login-message"><strong>Authentication Required</strong><p>Tailscale service needs authentication. Complete login using the link below:</p></div>
            <div class="login-url-container"><a href="#" target="_blank" rel="noopener noreferrer" class="login-url-link" data-tailscale-login-url hidden></a><span data-tailscale-login-unavailable hidden>Login link unavailable.</span><button class="copy-url-button" data-copy-login-url title="Copy URL to clipboard" hidden>Copy URL</button></div>
            <div class="login-instructions"><p><strong>Instructions:</strong></p><ol><li>Open the authentication link above</li><li>Sign in to your Tailscale account</li><li>Authorize this device</li><li>Return here - the status should update automatically</li></ol></div>
          </div>
          <div class="authkey-section" data-tailscale-authkey-section hidden><div class="authkey-form">
            <label for="tailscale-authkey">Auth Key</label>
            <input id="tailscale-authkey" class="authkey-input" data-authkey-input type="password" autocomplete="new-password" placeholder="Enter your Tailscale auth key">
            <button type="button" class="primary-button" data-tailscale-action="authkey" data-modal-fetch="/api/status/tailscale/authkey" data-method="POST" data-operation-label="Authenticating...">Authenticate</button>
          </div></div>
          <p class="tailscale-action-feedback" data-tailscale-feedback role="status" hidden></p>
          <div class="tailscale-action-login" data-tailscale-action-login-section hidden><a href="#" target="_blank" rel="noopener noreferrer" data-tailscale-action-login-url></a></div>
        </section>` : ''}
      </div>"##.replace("__TAILSCALE_UPDATE_TAILNET_DOT__", &update_tailnet_dot.0)
}
fn tailscale_collector(session: Session) -> Result<serde_json::Value, String> { collect_indicator_topic("tailscale.status", session) }
