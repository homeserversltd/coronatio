pub(crate) fn openvpn_manifest() -> IndicatorManifest {
    IndicatorManifest { id: "openvpn", topic_id: "vpn.status", order: 30, title: "VPN & Transmission", icon_id: "lock", initial_state: "loading", admin_interactive: true, render_indicator: render_openvpn_indicator, render_modal: render_openvpn_modal, collector: Some(openvpn_collector) }
}

fn render_openvpn_indicator(ctx: IndicatorRenderContext) -> String { let _ = ctx.session; r##"<button type="button" class="indicator loading openvpn-indicator" data-indicator="openvpn" data-modal-kind="openvpn" data-modal-title="VPN &amp; Transmission" aria-label="VPN &amp; Transmission" title="VPN &amp; Transmission"><svg class="indicator-icon" data-packed-icon="lock" viewBox="0 0 24 24" aria-hidden="true"><path d="M7 10V8a5 5 0 0 1 10 0v2h2v11H5V10h2zm2 0h6V8a3 3 0 0 0-6 0v2zm2 4v3h2v-3h-2z"/></svg></button>"##.to_string() }
fn render_openvpn_modal(ctx: IndicatorRenderContext) -> String {
    let _ = ctx.session;
    r##"<div class="vpn-status-modal" data-modal-kind-body="openvpn">
        <section data-vpn-view="overview" aria-label="Overview">
          <div class="status-section">
            <div class="service-statuses">
              <div class="status-item loading"><span>VPN Status:</span> <span data-modal-status data-route-read="/api/status/vpn/pia">Loading…</span></div>
              <div class="status-item loading"><span>Transmission Status:</span> <span data-modal-secondary-status>Loading…</span></div>
            </div>
          </div>
          ${indicatorAdminSection(`
            <div class="status-item"><span>Service:</span> <span data-vpn-summary="service">Loading…</span></div>
            <label>VPN Provider<select class="ui-select" data-vpn-provider>
              <option value="pia" selected>PIA (OpenVPN)</option>
              <option value="" disabled>More providers coming soon</option>
            </select></label>
            <ul class="ui-setting-rows" aria-label="VPN &amp; Transmission controls">
              <li class="ui-setting-rows__item">
                <button type="button" class="ui-button ui-button--plain ui-button--full-width ui-setting-row ui-setting-row--inline" data-vpn-open-view="credentials">
                  <span class="ui-setting-row__text"><span class="ui-setting-row__label">Credentials</span><br><span class="ui-setting-row__status" data-vpn-summary="credentials">Loading…</span></span>
                  <span class="ui-button__icon" aria-hidden="true">›</span>
                </button>
              </li>
            </ul>
            <div class="button-row">
              <button type="button" data-modal-fetch="/api/service/control" data-method="POST" data-service-action="start">Start</button>
              <button type="button" data-modal-fetch="/api/service/control" data-method="POST" data-service-action="stop">Stop</button>
              <button type="button" data-modal-fetch="/api/service/control" data-method="POST" data-service-action="enable">Enable at boot</button>
              <button type="button" data-modal-fetch="/api/service/control" data-method="POST" data-service-action="disable">Disable at boot</button>
            </div>`)}
        </section>
        ${headerState.isAdmin ? `
        <section data-vpn-view="credentials" aria-labelledby="vpn-credentials-heading" hidden>
          <div class="ui-detail-sheet__head">
            <button type="button" class="ui-button ui-button--secondary ui-button--small" data-vpn-back>← Back</button>
            <h3 class="ui-detail-sheet__name" id="vpn-credentials-heading">Credentials</h3>
          </div>
          <div data-transmission-key-presence="pia">PIA key: Loading…</div>
          <div data-transmission-key-presence="transmission">Transmission RPC key: Loading…</div>
          <form class="credential-group" data-vpn-login method="post">
            <label>Username <input class="ui-input" data-transmission-username autocomplete="username"></label>
            <label>Password <input class="ui-input" data-transmission-password type="password" autocomplete="new-password"></label>
            <button type="submit" data-modal-fetch="/api/transmission/keys/replace" data-method="POST">Update PIA Key</button>
          </form>
          <button type="button" data-modal-fetch="/api/transmission/keys/rotate" data-method="POST">Rotate Transmission RPC Key</button>
        </section>` : ''}
        <pre class="readout action-output" data-modal-output hidden></pre>
      </div>"##.to_string()
}
fn openvpn_collector(session: Session) -> Result<serde_json::Value, String> { collect_indicator_topic("vpn.status", session) }
