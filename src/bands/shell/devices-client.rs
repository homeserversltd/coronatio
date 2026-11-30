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
      const open = binding.root.querySelector('[data-devices-window][open]');
      if (open?.dataset.mac) refreshDevicesWindow(open.dataset.mac);
      identitySetControls(binding);
    }
    function hydrateDevices(options = {}) {
      const binding = scaffoldRegistry.capture('devices');
      if (!binding || !identityAdopt(binding)) return Promise.resolve(false);
      return startIdentityReads(binding, options);
    }
    function clearDeviceConfirm(dialog) {
      const input = dialog?.querySelector('input[name="ip"]'); if (input) input.value = '';
      if (dialog) { delete dialog.dataset.mac; delete dialog.dataset.saved; delete dialog.dataset.mode; }
    }
    document.addEventListener('close', event => {
      if (event.target.matches?.('[data-devices-confirm]') && !event.target.open) clearDeviceConfirm(event.target);
    }, true);
    function closeDevicesWindow(pane = document.querySelector('[data-pane-panel="devices"]')) {
      const confirm = pane?.querySelector('[data-devices-confirm]'); if (confirm) { closeCrownDialog(confirm); clearDeviceConfirm(confirm); }
      const dialog = pane?.querySelector('[data-devices-window]'); if (dialog) closeCrownDialog(dialog);
    }
    function numberFields(row) {
      const reservation = identityReservation(row), lease = row.observed_lease;
      if (reservation) return { address: reservation.ip, suffix: ' · pinned' + (lease ? '' : ' · not here'), sub: 'Always gets this number.', actions: [['Change number…', 'secondary', 'deviceChange'], ['Unpin', 'danger', 'deviceUnpin']] };
      if (lease) return { address: lease.ip, suffix: ' · on a lease', sub: 'Takes any free number each time it connects.', actions: [['Pin it', 'primary', 'dhcpPin']] };
      return { actions: [] };
    }
    function renderDeviceManage(row, sheet) {
      const group = sheet.querySelector('[data-device-manage]'), template = identityState.binding.root.querySelector('template[data-device-rows]');
      if (!group || !template) return;
      const fields = numberFields(row); group.hidden = !fields.actions.length;
      if (group.hidden) return;
      const section = template.content.querySelector('.ui-utility-rows').cloneNode(true);
      const label = section.querySelector('[data-device-row-label]'); label.textContent = 'Number';
      const dot = document.createElement('button'); dot.type = 'button'; dot.dataset.explainDot = '';
      dot.setAttribute('aria-label', 'About Number'); dot.setAttribute('aria-expanded', 'false');
      dot.dataset.explainHint = 'Think of it like a deli counter. A pinned device always gets the same ticket number. Unpinning gives the number back.'; dot.textContent = 'ⓘ'; label.appendChild(dot);
      section.querySelector('[data-device-row-state]').textContent = deviceMasked(fields.address, 'ip') + fields.suffix;
      section.querySelector('[data-device-row-sub]').textContent = fields.sub;
      const note = section.querySelector('[data-device-row-note]'); note.textContent = ''; note.hidden = true;
      const actions = section.querySelector('[data-device-row-actions]');
      fields.actions.forEach(([text, tone, key]) => { const button = document.createElement('button'); button.type = 'button'; button.className = `ui-button ui-button--${tone} ui-button--small`; button.dataset[key] = row.mac; button.textContent = text; actions.appendChild(button); });
      group.appendChild(section);
    }
    function fillDevicesWindow(row, dialog) {
      const template = identityState.binding.root.querySelector('template[data-device-sheet]'); if (!template) return;
      const f = deviceFields(row), sheet = template.content.cloneNode(true);
      sheet.querySelector('[data-device-sheet-name]').textContent = deviceMasked(f.name, 'hostname');
      sheet.querySelector('[data-device-sheet-subtitle]').textContent = deviceMasked(row.mac, 'mac');
      const role = sheet.querySelector('[data-device-sheet-role]');
      role.dataset.tone = f.tone; role.querySelector('.ui-status-mark__word').textContent = f.pinned ? (row.observed_lease ? 'Pinned · here now' : 'Pinned · not here') : (row.observed_lease ? 'On a lease' : 'Not here');
      const values = { using: row.observed_lease?.ip ? deviceMasked(row.observed_lease.ip, 'ip') : '—', saved: f.pinned && f.address ? deviceMasked(f.address, 'ip') : 'Not pinned', last: identityLastActivityView(row, Date.now()).text, names: f.names.length ? f.names.map(name => deviceMasked(name, 'hostname')).join(', ') : 'None yet' };
      sheet.querySelectorAll('[data-device-fact]').forEach(node => { node.textContent = values[node.dataset.deviceFact] ?? ''; });
      renderDeviceManage(row, sheet); dialog.dataset.mac = row.mac; dialog.replaceChildren(sheet);
    }
    function refreshDevicesWindow(mac) {
      const binding = identityState.binding, dialog = binding?.root.querySelector('[data-devices-window]');
      const row = identityState.roster.find(item => item.mac === mac);
      if (identityCurrent(binding) && dialog?.open && row) fillDevicesWindow(row, dialog);
    }
    function openDevicesWindow(mac, opener) {
      const binding = identityState.binding, row = identityState.roster.find(item => item.mac === mac);
      if (!identityCurrent(binding) || binding.guest !== 'devices' || !row) return;
      const dialog = binding.root.querySelector('[data-devices-window]'); if (!dialog) return;
      fillDevicesWindow(row, dialog); openCrownDialog(dialog, opener); identitySetControls(binding);
    }
    function openDeviceConfirm(mac, mode, opener) {
      const binding = identityState.binding, row = identityState.roster.find(item => item.mac === mac), reservation = identityReservation(row);
      if (!identityCurrent(binding) || !identityHas(binding, ['roster','reservations']) || identityState.writeBusy || !reservation) return;
      const dialog = binding.root.querySelector('[data-devices-confirm]'); if (!dialog) return;
      dialog.dataset.mac = mac; dialog.dataset.mode = mode; dialog.dataset.saved = reservation.ip;
      dialog.querySelector('#devices-confirm-title').textContent = mode === 'edit' ? 'Change saved number' : 'Unpin device';
      dialog.querySelector('[data-devices-confirm-words]').textContent = mode === 'edit' ? '' : 'Unpin this device? It takes any free number each time it connects.';
      const input = dialog.querySelector('input[name="ip"]'); input.value = reservation.ip; input.closest('label').hidden = mode !== 'edit';
      dialog.querySelector('[data-devices-confirm-save]').hidden = mode !== 'edit';
      dialog.querySelector('[data-devices-confirm-save]').disabled = true;
      dialog.querySelector('[data-devices-confirm-unpin]').hidden = mode === 'edit';
      openCrownDialog(dialog, opener);
    }
    async function saveDeviceNumber(mode) {
      const binding = identityState.binding, dialog = binding?.root.querySelector('[data-devices-confirm]');
      if (!dialog?.open || dialog.dataset.mode !== mode || !identityCurrent(binding) || !identityHas(binding, ['roster','reservations']) || identityState.writeBusy) return;
      const row = identityState.roster.find(item => item.mac === dialog.dataset.mac), reservation = identityReservation(row);
      if (!reservation || reservation.ip !== dialog.dataset.saved) return;
      const ip = dialog.querySelector('input[name="ip"]').value.trim(); if (mode === 'edit' && (!ip || ip === reservation.ip)) return;
      identityState.writeBusy = true; identitySetControls(binding);
      try {
        const receipt = await identityWrite(binding, 'reservation', '/api/dhcp/reservations/' + encodeURIComponent(reservation.id), {method: mode === 'edit' ? 'PUT' : 'DELETE', body: mode === 'edit' ? JSON.stringify({ip}) : undefined}, ['roster','reservations']);
        if (receipt && identityCurrent(binding)) { closeCrownDialog(dialog); showCoronatioToast(mode === 'edit' ? 'Saved number updated.' : 'Device unpinned.', 'success'); await startIdentityReads(binding, {supersede:true}); }
      } catch (failure) {
        if (identityCurrent(binding)) {
          if (failure?.message === 'dhcp-reservation-held-by-firewall') {
            closeCrownDialog(dialog); const note = binding.root.querySelector('[data-devices-window] [data-device-row-note]');
            if (note) { note.textContent = 'Held by Internet access. Set it to Open first, then unpin it or change its number.'; note.hidden = false; }
            const error = binding.root.querySelector('[data-dhcp-error]'); if (error) { error.hidden = true; error.textContent = ''; }
          } else showCoronatioToast(failure?.message || 'DHCP request failed', 'error');
        }
      } finally { if (identityState.binding === binding) { identityState.writeBusy = false; identitySetControls(binding); } }
    }
    document.addEventListener('input', event => {
      const input = event.target.closest?.('[data-devices-confirm] input[name="ip"]'); if (!input) return;
      const dialog = input.closest('[data-devices-confirm]'); dialog.querySelector('[data-devices-confirm-save]').disabled = !input.value.trim() || input.value.trim() === dialog.dataset.saved;
    }, true);
    document.addEventListener('click', event => {
      const target = event.target instanceof Element ? event.target : null; if (!target) return;
      const binding = identityState.binding;
      const change = target.closest('[data-device-change]'), unpin = target.closest('[data-device-unpin]');
      if ((change || unpin) && binding?.root.contains(change || unpin)) { const button = change || unpin; openDeviceConfirm(change ? button.dataset.deviceChange : button.dataset.deviceUnpin, change ? 'edit' : 'remove', button); return; }
      const confirm = target.closest('[data-devices-confirm]');
      if (confirm && binding?.root.contains(confirm)) {
        if (target.closest('[data-devices-confirm-cancel]')) { closeCrownDialog(confirm); return; }
        if (target.closest('[data-devices-confirm-save]') && !target.closest('[data-devices-confirm-save]').disabled) { saveDeviceNumber('edit'); return; }
        if (target.closest('[data-devices-confirm-unpin]')) { saveDeviceNumber('remove'); return; }
      }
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
