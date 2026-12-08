pub(crate) fn openvpn_manifest() -> IndicatorManifest {
    IndicatorManifest { id: "openvpn", topic_id: "vpn.status", order: 30, title: "VPN & Transmission", icon_id: "lock", initial_state: "loading", admin_interactive: true, render_indicator: render_openvpn_indicator, render_modal: render_openvpn_modal, collector: Some(openvpn_collector) }
}

fn render_openvpn_indicator(ctx: IndicatorRenderContext) -> String { let _ = ctx.session; r##"<button type="button" class="indicator loading openvpn-indicator" data-indicator="openvpn" data-modal-kind="openvpn" data-modal-title="VPN &amp; Transmission" aria-label="VPN &amp; Transmission" title="VPN &amp; Transmission"><svg class="indicator-icon" data-packed-icon="lock" viewBox="0 0 24 24" aria-hidden="true"><path d="M7 10V8a5 5 0 0 1 10 0v2h2v11H5V10h2zm2 0h6V8a3 3 0 0 0-6 0v2zm2 4v3h2v-3h-2z"/></svg></button>"##.to_string() }
fn render_openvpn_modal(ctx: IndicatorRenderContext) -> String {
    let _ = ctx.session;
    r##"<div class="vpn-status-modal" data-modal-kind-body="openvpn">
        <section data-vpn-view="overview" aria-label="Overview">
          <div class="status-section">
            <div>VPN: <span data-modal-status data-route-read="/api/status/vpn/pia">Loading…</span></div>
            <div>Transmission: <span data-modal-secondary-status>Loading…</span></div>
          </div>
          ${indicatorAdminSection(`<ul class="ui-setting-rows" aria-label="VPN &amp; Transmission controls">
            <li class="ui-setting-rows__item">
              <button type="button" class="ui-button ui-button--plain ui-button--full-width ui-setting-row ui-setting-row--inline" data-vpn-open-view="service">
                <span class="ui-setting-row__text"><span class="ui-setting-row__label">Service</span><br><span class="ui-setting-row__status" data-vpn-summary="service">Loading…</span></span>
                <span class="ui-button__icon" aria-hidden="true">›</span>
              </button>
            </li>
            <li class="ui-setting-rows__item">
              <button type="button" class="ui-button ui-button--plain ui-button--full-width ui-setting-row ui-setting-row--inline" data-vpn-open-view="connection">
                <span class="ui-setting-row__text"><span class="ui-setting-row__label">Connection</span><br><span class="ui-setting-row__status" data-vpn-summary="connection">Loading…</span></span>
                <span class="ui-button__icon" aria-hidden="true">›</span>
              </button>
            </li>
            <li class="ui-setting-rows__item">
              <button type="button" class="ui-button ui-button--plain ui-button--full-width ui-setting-row ui-setting-row--inline" data-vpn-open-view="credentials">
                <span class="ui-setting-row__text"><span class="ui-setting-row__label">Credentials</span><br><span class="ui-setting-row__status" data-vpn-summary="credentials">Loading…</span></span>
                <span class="ui-button__icon" aria-hidden="true">›</span>
              </button>
            </li>
          </ul>`)}
        </section>
        ${headerState.isAdmin ? `
        <section data-vpn-view="service" aria-labelledby="vpn-service-heading" hidden>
          <div class="ui-detail-sheet__head">
            <button type="button" class="ui-button ui-button--secondary ui-button--small" data-vpn-back>← Back</button>
            <h3 class="ui-detail-sheet__name" id="vpn-service-heading">Service</h3>
          </div>
          <p>transmissionVPN.service</p>
          <div>Active: <span data-transmission-service-active>Loading…</span></div>
          <div>Enabled at boot: <span data-transmission-service-enabled>Loading…</span></div>
          <div class="button-row">
            <button type="button" data-modal-fetch="/api/service/control" data-method="POST" data-service-action="start">Start</button>
            <button type="button" data-modal-fetch="/api/service/control" data-method="POST" data-service-action="stop">Stop</button>
            <button type="button" data-modal-fetch="/api/service/control" data-method="POST" data-service-action="enable">Enable at boot</button>
            <button type="button" data-modal-fetch="/api/service/control" data-method="POST" data-service-action="disable">Disable at boot</button>
          </div>
        </section>
        <section data-vpn-view="connection" aria-labelledby="vpn-connection-heading" hidden>
          <div class="ui-detail-sheet__head">
            <button type="button" class="ui-button ui-button--secondary ui-button--small" data-vpn-back>← Back</button>
            <h3 class="ui-detail-sheet__name" id="vpn-connection-heading">Connection</h3>
          </div>
          <p>Provider: PIA</p>
          <div class="modal-grid">
            <label>Protocol<select class="ui-select" data-transmission-vpn-control data-transmission-vpn-protocol disabled>
              <option value="" selected disabled>Loading…</option>
              <option value="openvpn">OpenVPN</option>
              <option value="wireguard">WireGuard</option>
            </select></label>
            <label>DNS<select class="ui-select" data-transmission-vpn-control data-transmission-vpn-dns disabled>
              <option value="" selected disabled>Loading…</option>
              <option value="1.1.1.1">1.1.1.1</option>
              <option value="provider">Provider</option>
            </select></label>
          </div>
          <div role="status" data-transmission-vpn-settings-status>Loading VPN settings…</div>
        </section>
        <section data-vpn-view="credentials" aria-labelledby="vpn-credentials-heading" hidden>
          <div class="ui-detail-sheet__head">
            <button type="button" class="ui-button ui-button--secondary ui-button--small" data-vpn-back>← Back</button>
            <h3 class="ui-detail-sheet__name" id="vpn-credentials-heading">Credentials</h3>
          </div>
          <div data-transmission-key-presence="pia">VPN key: Loading…</div>
          <div data-transmission-key-presence="transmission">Transmission RPC key: Loading…</div>
          <form class="credential-group" data-vpn-login method="post">
            <label>Username <input class="ui-input" data-transmission-username autocomplete="username"></label>
            <label>Password <input class="ui-input" data-transmission-password type="password" autocomplete="new-password"></label>
            <button type="submit" data-modal-fetch="/api/transmission/keys/replace" data-method="POST">Replace VPN Key</button>
          </form>
          <button type="button" data-modal-fetch="/api/transmission/keys/rotate" data-method="POST">Rotate Transmission RPC Key</button>
        </section>` : ''}
        <pre class="readout action-output" data-modal-output hidden></pre>
      </div>"##.to_string()
}
fn openvpn_collector(session: Session) -> Result<serde_json::Value, String> { collect_indicator_topic("vpn.status", session) }
