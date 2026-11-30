fn shell_devices_client() -> &'static str {
    r####"    // The roster is the only source of the device window's facts.
    function deviceFields(row) {
      const names = Array.isArray(row.dns_names) ? row.dns_names.filter(Boolean) : [];
      const reservation = identityReservation(row), lease = row.observed_lease;
      const name = row.hostname || lease?.hostname || (names[0] || '').split('.')[0] || 'Unknown device';
      const address = reservation?.ip || lease?.ip || '';
      const pinned = Boolean(reservation), present = Boolean(lease);
      return { name, names, address, number: address ? '.' + address.split('.').pop() : '—', pinned,
        tone: present ? (pinned ? 'good' : 'moving') : 'idle',
        state: present ? (pinned ? 'here now' : 'on a lease') : 'not here', claimable: present && !pinned };
    }
    // dhcpMasked returns HTML-escaped text for the older string renderer; decode
    // its fixed escapes before writing through textContent or an attribute.
    function deviceMasked(value, kind) {
      return dhcpMasked(value, kind).replace(/&(?:amp|lt|gt|quot|#39);/g, entity => ({'&amp;':'&','&lt;':'<','&gt;':'>','&quot;':'"','&#39;':"'"}[entity]));
    }
    function renderDeviceTiles(binding) {
      if (!identityCurrent(binding)) return;
      const host = binding.root.querySelector('[data-devices-tiles]');
      const template = binding.root.querySelector('template[data-device-tile]');
      if (!host || !template) return;
      const list = template.content.querySelector('.ui-device-tiles')?.cloneNode(false);
      const example = template.content.querySelector('li[data-device-tile]');
      if (!list || !example) return;
      const rows = identityState.roster.map(row => ({row, fields: deviceFields(row)}));
      rows.sort((a,b) => (dhcpIpNumber(a.fields.address) ?? Infinity) - (dhcpIpNumber(b.fields.address) ?? Infinity) || a.fields.name.localeCompare(b.fields.name));
      rows.forEach(({row, fields:f}) => {
        const tile = example.cloneNode(true), face = tile.querySelector('[data-device-open]');
        const name = deviceMasked(f.name, 'hostname'), address = f.address ? deviceMasked(f.address, 'ip') : 'no number';
        tile.dataset.scaffoldKey = `device:${row.mac}`; tile.dataset.tone = f.tone; tile.dataset.pinned = String(f.pinned);
        face.dataset.deviceOpen = row.mac; face.setAttribute('aria-label', `${name}, ${address}, ${f.state}, ${f.pinned ? 'pinned' : 'not pinned yet'}`);
        tile.querySelector('[data-device-name]').textContent = name;
        tile.querySelector('[data-device-number]').textContent = f.address ? deviceMasked(f.number, 'ip') : '—';
        tile.querySelector('[data-device-line]').textContent = f.names.length ? deviceMasked(f.names[0], 'hostname') : 'no name yet';
        tile.querySelector('[data-device-pin]').toggleAttribute('hidden', !f.pinned);
        const claim = tile.querySelector('[data-dhcp-pin]'); claim.dataset.dhcpPin = row.mac;
        claim.setAttribute('aria-label', `Claim ${name}`); claim.parentElement.hidden = !f.claimable;
        list.appendChild(tile);
      });
      morphLivePane(host, list.outerHTML);
      identitySetControls(binding);
    }
    function hydrateDevices(options = {}) {
      const binding = scaffoldRegistry.capture('devices');
      if (!binding || !identityAdopt(binding)) return Promise.resolve(false);
      return startIdentityReads(binding, options);
    }
    function closeDevicesWindow(pane = document.querySelector('[data-pane-panel="devices"]')) {
      const dialog = pane?.querySelector('[data-devices-window]'); if (dialog) closeCrownDialog(dialog);
    }
    function openDevicesWindow(mac, opener) {
      const binding = identityState.binding, row = identityState.roster.find(item => item.mac === mac);
      if (!identityCurrent(binding) || binding.guest !== 'devices' || !row) return;
      const dialog = binding.root.querySelector('[data-devices-window]'), template = binding.root.querySelector('template[data-device-sheet]');
      if (!dialog || !template) return;
      const f = deviceFields(row), sheet = template.content.cloneNode(true);
      sheet.querySelector('[data-device-sheet-name]').textContent = deviceMasked(f.name, 'hostname');
      sheet.querySelector('[data-device-sheet-subtitle]').textContent = deviceMasked(row.mac, 'mac');
      const role = sheet.querySelector('[data-device-sheet-role]');
      role.dataset.tone = f.tone; role.querySelector('.ui-status-mark__word').textContent = f.pinned ? (row.observed_lease ? 'Pinned · here now' : 'Pinned · not here') : (row.observed_lease ? 'On a lease' : 'Not here');
      const values = { using: row.observed_lease?.ip ? deviceMasked(row.observed_lease.ip, 'ip') : '—', saved: f.pinned && f.address ? deviceMasked(f.address, 'ip') : 'Not pinned', last: identityLastActivityView(row, Date.now()).text, names: f.names.length ? f.names.map(name => deviceMasked(name, 'hostname')).join(', ') : 'None yet' };
      sheet.querySelectorAll('[data-device-fact]').forEach(node => { node.textContent = values[node.dataset.deviceFact] ?? ''; });
      dialog.replaceChildren(sheet); openCrownDialog(dialog, opener);
    }
    document.addEventListener('click', event => {
      const target = event.target instanceof Element ? event.target : null; if (!target) return;
      const face = target.closest('[data-device-open]');
      if (face && identityState.binding?.root.contains(face)) { openDevicesWindow(face.dataset.deviceOpen, face); return; }
      const close = target.closest('[data-devices-close]'); if (close) closeDevicesWindow(close.closest('[data-pane-panel="devices"]'));
    }, true);
    window.addEventListener('coronatio:native-pane-reset', event => {
      if (event.detail?.id === 'devices') closeDevicesWindow(event.detail.pane);
    });
    window.addEventListener('coronatio:privileged-state-retired', () => {
      window.scaffoldRegistry?.retire('devices', 'Admin role retired');
      document.querySelectorAll('[data-pane-panel="devices"]').forEach(pane => { closeDevicesWindow(pane); pane.querySelector('[data-devices-tiles]')?.replaceChildren(); pane.querySelector('[data-devices-window]')?.replaceChildren(); });
    });
"####
}
