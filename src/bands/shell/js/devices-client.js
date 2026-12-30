document.currentScript.coronatioFactories.devices = function ({
  canonicalNetworkNoteMac, closeCrownDialog, identityLastActivityView, morphLivePane,
  openCrownDialog, scaffoldRegistry, showCoronatioToast,
}, {
  dhcpIpNumber, dhcpMasked, identityAddressAvailable, identityAdopt, identityCurrent,
  identityHas, identityMutationSlot, identityReservation, identitySetControls,
  identityState, identityWrite, startIdentityReads,
}, {
  dnsArray, dnsCompareAddress, dnsEnvelopeNodes, dnsNameRows, dnsNormalizeBareLabel,
  dnsReadRoot, dnsRefusal, dnsRequireAccepted,
}) {
    function firewallRows(payload, key) {
      for (const item of [payload, payload?.payload?.result, payload?.payload, payload?.result, payload?.data, payload?.receipt]) if (Array.isArray(item?.[key])) return item[key];
      if (key === 'hostnames') return payload?.device?.whitelist || payload?.payload?.device?.whitelist || payload?.receipt?.device?.whitelist || null;
      return null;
    }
    function firewallMac(row) { return String(typeof row === 'string' ? row : row?.mac || row?.macAddress || row?.['hw-address'] || row?.hwAddress || '').trim().toUpperCase(); }
    function firewallMessage(payload) {
      const p = payload?.payload?.firstMissingSignal ? payload.payload : payload;
      const words = { 'firewall-allowlist-empty': 'Add at least one website.', 'firewall-hostname-global-zone-conflict': 'Home names are always allowed; remove it from the list.', 'firewall-revision-conflict': 'This list changed elsewhere; it was reloaded.', 'firewall-mac-not-observed': 'This device is not on the network right now.' };
      return words[p?.firstMissingSignal] || p?.message || p?.error || 'Firewall controls are unavailable.';
    }
    function firewallRefusal(body) { return !body || body.ok === false || body.success === false || body.payload?.ok === false || body.payload?.success === false; }
    function firewallAcceptArray(body, key) {
      if (firewallRefusal(body)) throw new Error(firewallMessage(body));
      const devices = key === 'observed'
        ? [body.observed?.devices, body.payload?.result?.observed?.devices, body.payload?.observed?.devices].find(Array.isArray)
        : undefined;
      const rows = devices ?? firewallRows(body, key);
      if (!rows || rows.some(row => !firewallMac(row))) throw new Error(`Invalid ${key} data`);
      return rows.map(row => typeof row === 'string' ? { mac: firewallMac(row) } : { mac: firewallMac(row), hostname: typeof row.hostname === 'string' ? row.hostname : '', ip: typeof row.ip === 'string' ? row.ip : '', registered: row.registered === true, hostnames: Array.isArray(row.hostnames) ? row.hostnames : null, enforcement: row.enforcement, way: row.way, revision: row.revision });
    }
    function firewallLanIp(row) { const ip = String(row?.ip || '').trim(); const parts = ip.split('.'); return parts.length === 4 && parts.every(part => /^\d{1,3}$/.test(part) && Number(part) <= 255) ? ip : ''; }
    function firewallWay(row) { return row?.way === 'blocked' ? 'blocked' : row?.way === 'allowlist' || row?.way === 'only' ? 'only' : 'open'; }
    // The roster owns known devices; both firewall lists must answer before adding heard devices.
    // Actions use current observations; tiles may show the last good lists while reads restart.
    let deviceRosterBinding = null;
    function deviceRows(binding = identityState.binding, displayOnly = false) {
      const rows = identityState.roster.slice();
      const lists = deviceRosterBinding === binding && deviceInternetReady(binding) ? deviceInternet
        : displayOnly ? deviceInternetLastGood : null;
      if (!lists) return rows;
      const seen = new Set(rows.map(firewallMac));
      for (const source of [...lists.observed, ...lists.children]) {
        const mac = firewallMac(source);
        if (!mac || seen.has(mac)) continue;
        const observed = lists.observed.find(row => firewallMac(row) === mac);
        const child = lists.children.find(row => firewallMac(row) === mac);
        rows.push({ mac, hostname: observed?.hostname || child?.hostname || '', heard_address: observed?.ip || child?.ip || '', heard: true });
        seen.add(mac);
      }
      return rows;
    }
    function deviceRow(mac) { return identityState.ready.roster ? deviceRows().find(row => firewallMac(row) === firewallMac(mac)) : undefined; }
    function deviceWakeIp(row) { return row?.heard ? firewallLanIp({ip: row.heard_address}) : row?.observed_lease?.ip || identityReservation(row)?.ip || ''; }
    function deviceFields(row) {
      if (row.heard) {
        const address = firewallLanIp({ip: row.heard_address});
        return { name: row.hostname || 'Unknown device', names: [], address, number: address ? '.' + address.split('.').pop() : '—', pinned: false, tone: 'moving', state: 'here now', claimable: false };
      }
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
      if (kind === 'ip' && identityState.anonymized && String(value || '').includes(':')) return 'Private address';
      return dhcpMasked(value, kind).replace(/&(?:amp|lt|gt|quot|#39);/g, entity => ({'&amp;':'&','&lt;':'<','&gt;':'>','&quot;':'"','&#39;':"'"}[entity]));
    }
    function renderDeviceTiles(binding) {
      if (!identityCurrent(binding)) return;
      renderDeviceBuiltInNames(binding);
      if (identityState.ready.roster === true) deviceRosterBinding = binding;
      const host = binding.root.querySelector('[data-devices-tiles]');
      const template = binding.root.querySelector('template[data-device-tile]');
      if (!host || !template || (!identityState.ready.roster && !host.querySelector('.ui-device-tiles'))) return;
      const list = template.content.querySelector('.ui-device-tiles')?.cloneNode(false);
      const example = template.content.querySelector('li[data-device-tile]');
      if (!list || !example) return;
      const rows = deviceRows(binding, true).map(row => ({row, fields: deviceFields(row)}));
      rows.sort((a,b) => (dhcpIpNumber(a.fields.address) ?? Infinity) - (dhcpIpNumber(b.fields.address) ?? Infinity) || a.fields.name.localeCompare(b.fields.name));
      rows.forEach(({row, fields:f}) => {
        const tile = example.cloneNode(true), face = tile.querySelector('[data-device-open]');
        const name = deviceMasked(f.name, 'hostname'), address = f.address ? deviceMasked(f.address, 'ip') : 'no number';
        tile.dataset.scaffoldKey = `device:${row.mac}`; tile.dataset.tone = f.tone; tile.dataset.pinned = String(f.pinned);
        const reading = deviceHealth.bodies[firewallMac(row.mac).toLowerCase()]?.reading;
        const gauge = tile.querySelector('[data-device-gauge]'), root = reading ? deviceRootGauge(reading) : null;
        gauge.hidden = !reading;
        gauge.querySelector('[data-device-gauge-label]').textContent = '/';
        if (root) {
          gauge.dataset.level = String(root.level);
          if (root.band === null) gauge.removeAttribute('data-band'); else gauge.dataset.band = root.band;
        }
        face.dataset.deviceOpen = row.mac; face.setAttribute('aria-label', `${name}, ${address}, ${f.state}, ${f.pinned ? 'pinned' : 'not pinned yet'}${root?.percent != null ? `, root drive ${root.percent}% full` : ''}`);
        tile.querySelector('[data-device-name]').textContent = name;
        tile.querySelector('[data-device-number]').textContent = f.address ? deviceMasked(f.number, 'ip') : '—';
        tile.querySelector('[data-device-line]').textContent = f.names.length ? deviceMasked(f.names[0], 'hostname') : '';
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
    let deviceNotesBinding = null;
    const deviceWakeInFlight = new Set();
    const deviceInternet = { binding: null, observed: [], children: [], observedReady: false, childrenReady: false, busy: new Set(), errors: new Map(), numberHeld: new Map(), sheet: null, confirm: null };
    let deviceInternetLastGood = null;
    const deviceHealth = { bodies: {}, askedAt: null, busy: false, failed: false };
    function pauseDeviceReads() {
      Object.assign(deviceInternet, { binding: null, observed: [], children: [], observedReady: false, childrenReady: false, sheet: null, confirm: null });
      deviceInternet.busy.clear(); deviceInternet.errors.clear(); deviceInternet.numberHeld.clear();
      deviceHealth.busy = false;
    }
    function clearDeviceInternet() {
      pauseDeviceReads();
      deviceRosterBinding = null;
      deviceInternetLastGood = null;
      Object.assign(deviceHealth, { bodies: {}, askedAt: null, busy: false, failed: false });
    }
    function deviceInternetCurrent(binding) {
      return identityCurrent(binding) && binding.guest === 'devices' && deviceInternet.binding === binding;
    }
    function deviceInternetReady(binding) { return deviceInternetCurrent(binding) && deviceInternet.observedReady && deviceInternet.childrenReady; }
    function deviceInternetRow(mac) {
      mac = firewallMac(mac);
      if (!mac) return null;
      const observed = deviceInternet.observed.find(row => firewallMac(row) === mac);
      const child = deviceInternet.children.find(row => firewallMac(row) === mac);
      if (child) return { ...observed, ...child, registered: true };
      if (observed) return { ...observed, registered: false };
      const rosterRow = identityState.roster.find(row => firewallMac(row) === mac);
      const reservation = rosterRow ? identityReservation(rosterRow) : null;
      return reservation ? { mac, hostname: rosterRow.hostname || '', ip: reservation.ip || '', registered: false } : null;
    }
    function redrawInternet(binding) {
      if (!deviceInternetCurrent(binding)) return;
      renderDeviceTiles(binding);
    }
    function readDeviceInternet(binding, options = {}) {
      if (!deviceInternetCurrent(binding)) return Promise.resolve([false, false]);
      return Promise.all(['observed', 'children'].map(field => scaffoldRegistry.run(binding, 'devices-internet-' + field, async ctx => {
        const body = await ctx.fetchJson('/api/firewall/' + field);
        if (!ctx.current() || !deviceInternetCurrent(binding)) return false;
        deviceInternet[field] = firewallAcceptArray(body, field); deviceInternet[field + 'Ready'] = true;
        if (deviceInternetReady(binding)) deviceInternetLastGood = { observed: deviceInternet.observed, children: deviceInternet.children };
        redrawInternet(binding); return true;
      }, { slots: [], supersede: options.supersede === true, onFailure: ({current}) => {
        if (!current() || !deviceInternetCurrent(binding)) return;
        deviceInternet[field + 'Ready'] = false; redrawInternet(binding);
      } })));
    }
    function redrawDeviceHealth(binding) {
      if (!deviceInternetCurrent(binding)) return;
      renderDeviceTiles(binding);
    }
    function readDeviceHealth(binding) {
      if (!deviceInternetCurrent(binding)) return Promise.resolve(false);
      deviceHealth.busy = true; if (deviceHealth.askedAt !== null) deviceHealth.failed = false; redrawDeviceHealth(binding);
      return scaffoldRegistry.run(binding, 'devices-health', async ctx => {
        const body = await ctx.fetchJson('/api/network/health');
        if (!ctx.current() || !deviceInternetCurrent(binding)) return false;
        if (!body || body.ok !== true || !body.bodies || typeof body.bodies !== 'object' || Array.isArray(body.bodies) || !Number.isFinite(body.askedAt)) throw new Error('Health unavailable');
        const bodies = Object.fromEntries(Object.entries(body.bodies).map(([mac, entry]) => [firewallMac(mac).toLowerCase(), entry]));
        Object.assign(deviceHealth, { bodies, askedAt: body.askedAt, busy: false, failed: false });
        redrawDeviceHealth(binding); return true;
      }, { slots: [], supersede: true, retry: false, onFailure: ({current}) => {
        if (!current() || !deviceInternetCurrent(binding)) return;
        deviceHealth.busy = false; deviceHealth.failed = true; redrawDeviceHealth(binding);
      } });
    }
    function healthNumber(value) { return typeof value === 'number' && Number.isFinite(value) ? value : null; }
    function healthShare(used, total) {
      return healthNumber(used) === null || healthNumber(total) === null || total <= 0 ? null : Math.round(used * 100 / total);
    }
    function deviceRootGauge(reading) {
      const percent = healthShare(reading.rootUsedBytes, reading.rootTotalBytes);
      const level = percent === null || percent === 0 ? 0 : Math.min(8, Math.max(1, Math.ceil(percent * 8 / 100)));
      const band = percent === null ? null : percent >= 90 ? 'hot' : percent >= 70 ? 'busy' : 'calm';
      return { level, band, percent };
    }
    function healthTime(seconds) {
      return healthNumber(seconds) === null ? '' : new Date(seconds * 1000).toISOString().slice(11, 16) + ' UTC';
    }
    function healthSpan(seconds) {
      let minutes = Math.max(0, Math.floor(seconds / 60));
      const units = [[1440, 'd'], [60, 'h'], [1, 'm']], parts = [];
      for (const [size, unit] of units) {
        const count = Math.floor(minutes / size); minutes %= size;
        if (count) parts.push(count + unit);
        if (parts.length === 2) break;
      }
      return parts.join(' ') || '0m';
    }
    function healthBoot(reading) {
      const ts = healthNumber(reading?.ts), uptime = healthNumber(reading?.uptimeSeconds);
      return ts === null || uptime === null ? null : ts - uptime;
    }
    function healthPresence(entry) {
      const reading = entry.reading, uptime = healthNumber(reading.uptimeSeconds);
      let text;
      if (uptime === null) text = 'on the LAN · uptime not reported';
      else if (entry.seat === true) text = 'the homeserver · up ' + healthSpan(uptime);
      else {
        text = 'on the LAN ' + healthSpan(uptime);
        const seat = Object.values(deviceHealth.bodies).find(body => body?.seat === true);
        const boot = healthBoot(reading), homeBoot = healthBoot(seat?.reading);
        if (boot !== null && homeBoot !== null) text += boot > homeBoot ? ' · joined ' + healthSpan(boot - homeBoot) + ' after the homeserver' : ' · here before the homeserver';
      }
      const kind = [entry.profile, entry.face].filter(part => typeof part === 'string' && part.trim() && part.trim().toLowerCase() !== 'not reported').map(part => part.trim());
      return [...kind, text].join(' · ');
    }
    function healthUpdate(update) {
      const checked = update && typeof update === 'object' && Object.values(update).some(value => value != null);
      let text = 'Harmonia · ' + (!checked ? 'not checked yet' : update.modulesPending > 0 ? `${update.modulesPending} ${update.modulesPending === 1 ? 'module' : 'modules'} behind` : update.pending === true ? 'update available' : healthNumber(update.modulesPending) !== null || update.pending === false ? 'current' : 'unknown');
      if (checked && update.proposals > 0) text += ` · ${update.proposals} to review`;
      if (checked && update.unobserved > 0) text += ` · ${update.unobserved} unread`;
      if (checked && update.converged === false) text += ' · last run failed';
      const at = healthTime(update?.checkedAt); if (at) text += ' · as of ' + at;
      return text;
    }
    function fillDeviceHealth(item, reading) {
      const memory = healthShare(reading.memoryUsedBytes, reading.memoryTotalBytes), root = deviceRootGauge(reading).percent;
      const rx = healthNumber(reading.rxBytesPerSecond), tx = healthNumber(reading.txBytesPerSecond), rate = (rx ?? 0) + (tx ?? 0);
      // Step up a unit while the one-decimal number would pass five characters.
      const speed = (() => { let value = rate / 1024, step = 0; while (step < 2 && value.toFixed(1).length > 5) { value /= 1024; step++; } return [value.toFixed(1), ['KiB/s', 'MiB/s', 'GiB/s'][step]]; })();
      const values = {
        load: [healthNumber(reading.loadOne) === null ? '—' : reading.loadOne.toFixed(1), healthNumber(reading.cpuPercent), null],
        memory: [memory === null ? '—' : String(memory), memory, memory], root: [root === null ? '—' : String(root), root, root],
        network: [rx === null && tx === null ? 'not reported' : speed[0], null, null],
        cpu: [healthNumber(reading.cpuCelsius) === null ? '—' : reading.cpuCelsius.toFixed(1), null, null],
      };
      item.querySelectorAll('[data-device-health-tile]').forEach(tile => {
        const [value, percent, bar] = values[tile.dataset.deviceHealthTile];
        tile.querySelector('[data-device-health-reading]').textContent = value;
        const unit = tile.querySelector('[data-device-health-unit]');
        if (unit) unit.textContent = rx === null && tx === null ? '' : speed[1];
        if (percent === null) tile.removeAttribute('data-band'); else tile.dataset.band = percent >= 90 ? 'hot' : percent >= 70 ? 'busy' : 'calm';
        const meter = tile.querySelector('[data-device-health-meter]');
        if (meter) { if (bar === null) meter.removeAttribute('value'); else meter.value = bar; }
      });
    }
    function deviceNote(row) {
      const mac = canonicalNetworkNoteMac(row.mac);
      return mac ? identityState.notes[mac] ?? '' : '';
    }
    function hydrateDevices(options = {}) {
      const binding = scaffoldRegistry.capture('devices');
      if (!binding || !identityAdopt(binding)) return Promise.resolve(false);
      rememberDeviceViews(binding.root);
      if (deviceInternet.binding !== binding) {
        deviceInternet.binding = binding;
        readDeviceHealth(binding);
        const activeView = binding.root.querySelector('[data-tab-scope="devices-views"] [data-tab-panel].active');
        refreshDeviceView(binding, activeView);
        scaffoldRegistry.onRetire(binding, () => {
          if (deviceInternet.binding !== binding) return;
          deviceNotesBinding = null; identityState.notes = {};
          closeDevicesWindow(binding.root);
          pauseDeviceReads();
        });
      }
      const notes = scaffoldRegistry.run(binding, 'devices-notes', async ctx => {
        const body = await ctx.fetchJson('/api/network/notes');
        if (!ctx.current() || !identityCurrent(binding) || binding.guest !== 'devices') return false;
        if (!body || body.ok === false || !body.notes || typeof body.notes !== 'object' || Array.isArray(body.notes)) throw new Error('Notes unavailable');
        identityState.notes = body.notes; deviceNotesBinding = binding;
        const open = binding.root.querySelector('[data-devices-window][open]');
        if (open?.dataset.mac) refreshDevicesWindow(open.dataset.mac);
        return true;
      }, { slots: [], supersede: options.supersede === true, onFailure: ({current}) => {
        if (!current() || !identityCurrent(binding)) return;
        deviceNotesBinding = null;
        const open = binding.root.querySelector('[data-devices-window][open]');
        if (open?.dataset.mac) refreshDevicesWindow(open.dataset.mac);
      } });
      return Promise.all([startIdentityReads(binding, options), notes, readDeviceInternet(binding, options)]);
    }
    function clearDeviceConfirm(dialog) {
      dialog?.querySelectorAll('input[name="ip"], input[name="name"]').forEach(input => { input.value = ''; });
      if (dialog) { delete dialog.dataset.mac; delete dialog.dataset.saved; delete dialog.dataset.mode; }
    }
    document.addEventListener('close', event => {
      if (event.target.matches?.('[data-devices-confirm]') && !event.target.open) {
        clearDeviceConfirm(event.target);
        if (deviceInternet.binding?.root.contains(event.target)) { deviceInternet.confirm = null; redrawInternet(deviceInternet.binding); }
      }
      if (event.target.matches?.('[data-devices-sites]') && !event.target.open && deviceInternet.binding?.root.contains(event.target)) closeDeviceSites(deviceInternet.binding);
    }, true);
    function closeDevicesWindow(pane = document.querySelector('[data-pane-panel="devices"]')) {

      const sites = pane?.querySelector('[data-devices-sites]'); if (sites) { closeCrownDialog(sites); if (deviceInternet.binding?.root === pane) deviceInternet.sheet = null; }
      const confirm = pane?.querySelector('[data-devices-confirm]'); if (confirm) { closeCrownDialog(confirm); clearDeviceConfirm(confirm); }
      const dialog = pane?.querySelector('[data-devices-window]');
      if (dialog) {
        closeCrownDialog(dialog);
        dialog.querySelector('[data-devices-window-body]')?.replaceChildren();
        dialog.setAttribute('aria-labelledby', 'devices-window-title');
        delete dialog.dataset.mac;
      }
    }
    let deviceViewRead = 0, deviceBuiltInAnswer = null, deviceBuiltInReady = null;
    const deviceViewInitial = new WeakMap();
    function rememberDeviceViews(pane) {
      const scope = pane?.querySelector('[data-tab-scope="devices-views"]');
      if (scope && !deviceViewInitial.has(scope)) deviceViewInitial.set(scope, [...scope.querySelectorAll('[data-tab-panel]')].filter(panel => panel.dataset.tabPanel !== 'devices').map(panel => [panel.dataset.tabPanel, panel.innerHTML]));
    }
    function renderDeviceBuiltInNames(binding, force = false) {
      const panel = binding.root.querySelector('[data-tab-scope="devices-views"] [data-tab-panel="names"]');
      const list = panel?.querySelector('[data-devices-built-in-names]');
      if (!list || !panel.classList.contains('active')) return;
      const ready = identityState.ready.dns === true || deviceBuiltInReady === true, answer = identityState.dns;
      if (!force && deviceBuiltInAnswer === answer && deviceBuiltInReady === ready) return;
      deviceBuiltInAnswer = answer; deviceBuiltInReady = ready;
      list.replaceChildren();
      if (!ready) { const empty = binding.root.querySelector('template[data-device-names-empty]'); if (empty) list.appendChild(empty.content.cloneNode(true)); return; }
      const rows = [];
      dnsArray(dnsReadRoot(answer).devices).forEach(device => {
        dnsArray(device.a_records).forEach(record => {
          if (record.where !== 'owned') rows.push({name: device.name, address: record.address, kind: record.where});
        });
      });
      dnsEnvelopeNodes(answer).forEach(node => dnsArray(node.aliases).forEach(alias => {
        rows.push({name: alias.name || alias.alias, address: alias.target || alias.cname || alias.address, kind: 'nickname'});
      }));
      rows.sort((a, b) => String(a.name).localeCompare(String(b.name)) || dnsCompareAddress(a.address, b.address));
      // The serve answers one record per config line; a name, address and kind are listed once.
      const listed = new Set(), once = rows.filter(row => { const key = [row.name, row.address, row.kind].join('\u0000'); return listed.has(key) ? false : (listed.add(key), true); });
      const kinds = {'known-good': 'built in', 'nickname': 'nickname', 'hand-written': 'written by hand', 'old-staff-file': 'older name'};
      const template = binding.root.querySelector('template[data-device-names-table]'); if (!template) return;
      const table = template.content.cloneNode(true), body = table.querySelector('tbody');
      const examples = [...body.querySelectorAll('tr')]; body.replaceChildren();
      once.forEach(row => {
        const word = Object.prototype.hasOwnProperty.call(kinds, row.kind) ? kinds[row.kind] : 'other';
        const example = examples.find(item => item.cells[2]?.textContent === word); if (!example) return;
        const item = example.cloneNode(true);
        item.cells[0].textContent = deviceMasked(row.name, 'hostname');
        item.cells[1].textContent = deviceMasked(row.address, 'ip');
        if (word === 'other') item.cells[2].querySelector('.ui-badge').textContent = row.kind;
        body.appendChild(item);
      });
      list.appendChild(table);
    }
    function resetDeviceViews(pane) {
      const scope = pane?.querySelector('[data-tab-scope="devices-views"]');
      if (!scope) return;
      ++deviceViewRead;
      scope.querySelectorAll('[data-tab-id]').forEach(tab => { const selected = tab.dataset.tabId === 'devices'; tab.classList.toggle('active', selected); tab.classList.toggle('ui-tab--active', selected); tab.setAttribute('aria-selected', String(selected)); });
      scope.querySelectorAll('[data-tab-panel]').forEach(panel => panel.classList.toggle('active', panel.dataset.tabPanel === 'devices'));
      for (const [id, html] of deviceViewInitial.get(scope) || []) { const panel = scope.querySelector(`[data-tab-panel="${id}"]`); if (panel) panel.innerHTML = html; }
      const names = scope.querySelector('[data-devices-built-in-names]'); if (names) names.replaceChildren();
      deviceBuiltInAnswer = null; deviceBuiltInReady = null;
    }
    function openDeviceView(binding, tab) {
      if (!identityCurrent(binding) || !binding.root.contains(tab) || tab.classList.contains('active')) return;
      const scope = tab.closest('[data-tab-scope="devices-views"]'); if (!scope) return;
      const id = tab.dataset.tabId, panel = scope.querySelector(`[data-tab-panel="${id}"]`), read = ++deviceViewRead;
      // A timer, not a microtask: on a real press a microtask runs before the shell's switcher has shown the panel.
      if (id === 'names') { setTimeout(() => { if (identityCurrent(binding) && read === deviceViewRead) renderDeviceBuiltInNames(binding, true); }, 0); return; }
      setTimeout(() => {
        if (read === deviceViewRead) refreshDeviceView(binding, panel);
      }, 0);
    }
    function refreshDeviceView(binding, panel) {
      if (!identityCurrent(binding) || !panel?.classList.contains('active')) return;
      const fragment = panel.querySelector('[data-devices-fragment]');
      if (!fragment) return;
      // Admin patches are installed lazily. Process the actual host before its on-demand trigger.
      window.htmx?.process(fragment);
      window.htmx?.trigger(fragment, 'devices-view');
    }
    const deviceNumberLabels = new WeakMap();
    function maskDeviceNumberMarks(root) {
      root.querySelectorAll('[data-network-marks] [role="img"]').forEach(mark => {
        if (!deviceNumberLabels.has(mark)) deviceNumberLabels.set(mark, mark.title);
        const original = deviceNumberLabels.get(mark), ip = original.slice(original.lastIndexOf(', ') + 2);
        const label = identityState.anonymized ? `${deviceMasked('Device', 'hostname')}, ${deviceMasked(ip, 'ip')}` : original;
        mark.title = label;
        mark.setAttribute('aria-label', label);
      });
    }
    const deviceViewOwners = new WeakMap();
    document.body.addEventListener('htmx:beforeRequest', event => {
      const { elt, target, xhr } = event.detail || {}, binding = identityState.binding;
      if (!target?.matches?.('[data-devices-fragment]')) return;
      if (!identityCurrent(binding) || !binding.root.contains(target) || !target.contains(elt)
          || !target.closest('[data-tab-panel].active') || !xhr) { event.preventDefault(); return; }
      const release = scaffoldRegistry.onRetire(binding, () => xhr.abort());
      xhr.addEventListener('loadend', release, { once: true });
      deviceViewOwners.set(xhr, binding);
    });
    document.body.addEventListener('htmx:beforeSwap', event => {
      const { target, xhr } = event.detail || {}, binding = deviceViewOwners.get(xhr);
      if (target?.matches?.('[data-devices-fragment]') && (!identityCurrent(binding) || !binding.root.contains(target))) event.detail.shouldSwap = false;
    });
    document.body.addEventListener('htmx:afterSwap', event => {
      const target = event.detail?.target;
      if (target?.id !== 'devices-numbers') return;
      // Kit prints generic units; this view reads them as IPv4 host suffixes.
      target.querySelectorAll('[data-network-range]').forEach(range => {
        range.textContent = range.textContent.replace(/^(\d+)–(\d+)$/, (_, first, last) => first === last ? `.${first}` : `.${first} – .${last}`);
      });
      maskDeviceNumberMarks(target);
    });
    document.body.addEventListener('htmx:afterRequest', event => {
      const {elt, target, successful, xhr} = event.detail || {}, binding = deviceViewOwners.get(xhr);
      if (successful !== false || !target?.matches?.('[data-devices-fragment]') || !target.contains(elt)
          || !identityCurrent(binding) || !binding.root.contains(target)) return;
      const status = target.querySelector('[data-devices-fragment-status], [data-devices-dns-status]');
      if (status) {
        status.textContent = target.id === 'devices-numbers' ? 'Could not confirm the current DHCP numbers. Reopen Numbers to check again.' : 'Could not confirm the current DNS settings. Reopen this view to check again.';
        status.hidden = false;
      }
      const toggle = target.querySelector('[data-dns-adblock]');
      if (toggle) toggle.checked = toggle.defaultChecked;
    });
    document.addEventListener('coronatio:network-identity-failed', event => {
      const {binding, key} = event.detail || {};
      if (key === 'dns' && identityCurrent(binding) && binding.guest === 'devices') renderDeviceBuiltInNames(binding);
    });
    document.addEventListener('click', event => {
      const button = event.target.closest?.('[data-devices-anonymize]'), binding = identityState.binding;
      if (!button || !identityCurrent(binding) || binding.guest !== 'devices' || !binding.root.contains(button)) return;
      identityState.anonymized = !identityState.anonymized;
      button.setAttribute('aria-pressed', String(identityState.anonymized));
      maskDeviceNumberMarks(binding.root);
      renderDeviceBuiltInNames(binding, true);
      renderDeviceTiles(binding);
    }, true);
    function numberFields(row) {
      const reservation = identityReservation(row), lease = row.observed_lease;
      if (reservation) return { address: reservation.ip, suffix: ' · pinned' + (lease ? '' : ' · not here'), sub: lease ? 'Always gets this number.' : deviceFields(row).names.length ? 'Kept here because its number and name are saved. Remove its name and unpin to clear it.' : 'Kept here because its number is saved. Unpin to remove it from this list.', actions: [['Change number…', 'secondary', 'deviceChange'], ['Unpin', 'danger', 'deviceUnpin']] };
      if (lease) return { address: lease.ip, suffix: ' · on a lease', sub: 'Takes any free number each time it connects.', actions: [['Claim', 'primary', 'dhcpPin']] };
      return { actions: [] };
    }
    function deviceRemovableNames(row) {
      if (!row || row.heard || !identityState.ready.dns) return [];
      const fields = deviceFields(row), labels = new Set(fields.names.map(name => dnsNormalizeBareLabel(name).label).filter(Boolean));
      return dnsNameRows().filter(name => name.removable && name.address === fields.address && labels.has(dnsNormalizeBareLabel(name.name).label));
    }
    function deviceAdoptableNames(row) {
      if (!row || row.heard || !identityState.ready.dns) return [];
      const fields = deviceFields(row), labels = new Set(fields.names.map(name => dnsNormalizeBareLabel(name).label).filter(Boolean));
      return dnsNameRows().filter(name => name.adoptable && name.address === fields.address && labels.has(dnsNormalizeBareLabel(name.name).label));
    }
    function renderDeviceManage(row, sheet) {
      const group = sheet.querySelector('[data-device-manage]'), template = identityState.binding.root.querySelector('template[data-device-rows]');
      if (!group || !template) return;
      const section = template.content.querySelector('.ui-utility-rows').cloneNode(false);
      const example = template.content.querySelector('[data-device-row]');
      const add = (name, state, sub, hint, buttons) => {
        const item = example.cloneNode(true), label = item.querySelector('[data-device-row-label]');
        label.textContent = name;
        const dot = identityState.binding.root.querySelector('template[data-device-row-dot-template]').content.firstElementChild.cloneNode(true);
        dot.setAttribute('aria-label', `About ${name}`); dot.setAttribute('aria-expanded', 'false');
        dot.dataset.explainHint = hint; label.appendChild(dot);
        item.querySelector('[data-device-row-state]').textContent = state;
        const subSeat = item.querySelector('[data-device-row-sub]'); subSeat.textContent = sub; subSeat.hidden = !sub;
        const note = item.querySelector('[data-device-row-note]'); note.textContent = ''; note.hidden = true;
        const actions = item.querySelector('[data-device-row-actions]');
        buttons.forEach(([text, tone, key]) => { const button = identityState.binding.root.querySelector(`template[data-device-row-action-template="${tone}"]`).content.firstElementChild.cloneNode(true); button.dataset[key] = row.mac; button.textContent = text; if (key === 'deviceWake') button.disabled = deviceWakeInFlight.has(firewallMac(row.mac)); actions.appendChild(button); });
        const body = item.querySelector('[data-device-row-body]'); body.hidden = name !== 'Internet';
        item.dataset.deviceUtility = name;
        section.appendChild(item);
        return item;
      };
      if (!row.heard && (row.observed_lease || identityReservation(row))) {
        const names = deviceFields(row).names, removable = deviceRemovableNames(row), adoptable = deviceAdoptableNames(row);
        const actions = [[names.length ? 'Add another…' : 'Add a name…', names.length ? 'secondary' : 'primary', 'deviceNameAdd']];
        if (removable.length) actions.push(['Remove…', 'danger', 'deviceNameRemove']);
        if (adoptable.length) actions.push(['Adopt…', 'secondary', 'deviceNameAdopt']);
        add('Name', names.length ? names.map(name => deviceMasked(name, 'hostname')).join(', ') : 'No name yet', names.length ? `Other devices reach it by ${names.length === 1 ? 'this name' : 'these names'}.` : "Other devices can't call it by name yet.", 'A name is easier to remember than a number. Other devices at home can reach this one by its name.', actions);
      }
      const fields = numberFields(row);
      if (fields.actions.length) {
        const number = add('Number', deviceMasked(fields.address, 'ip') + fields.suffix, fields.sub, 'Think of it like a deli counter. A pinned device always gets the same ticket number. Unpinning gives the number back.', fields.actions);
        const held = deviceInternet.numberHeld.get(firewallMac(row.mac)), note = number.querySelector('[data-device-row-note]');
        if (held) { note.textContent = held; note.hidden = false; }
      }
      const internet = deviceInternetReady(identityState.binding) ? deviceInternetRow(row.mac) : null;
      if (internet) {
        const mac = firewallMac(row.mac), way = firewallWay(internet), count = internet.hostnames?.length || 0;
        const state = (way === 'blocked' ? 'Blocked · no internet' : way === 'only' ? `Only these sites · ${count} ${count === 1 ? 'site' : 'sites'}` : 'Open') + (internet.enforcement === 'pending-renewal' ? ' · takes effect when it reconnects' : '');
        const item = add('Internet', state, 'A blocked device still reaches your home network: casting, files and local names.', 'What this device may reach outside your home. Open is everything. Only these sites is a list you write. Blocked is nothing outside.', []);
        item.dataset.deviceInternet = mac;
        const ways = identityState.binding.root.querySelector('template[data-device-ways]')?.content.cloneNode(true);
        if (ways) item.querySelector('[data-device-row-body]').appendChild(ways);
        item.querySelectorAll('input.ui-segmented__input').forEach(input => { input.name = `devices-internet-way-${mac}`; input.checked = input.value === way; input.disabled = deviceInternet.busy.has(mac); });
        const error = deviceInternet.errors.get(mac), note = item.querySelector('[data-device-row-note]');
        if (error) { note.textContent = error; note.hidden = false; }
      }
      const ip = deviceWakeIp(row);
      if (ip) add('Wake', 'Asleep or switched off?', 'Sends one wake signal to this device.', 'Some devices can be switched on from across the network. It works only if the device was set up to listen for the signal, and most need a network cable.', [['Wake', 'secondary', 'deviceWake']]);
      if (deviceNotesBinding === identityState.binding) {
        const item = add('Note', '', '', 'A line for yourself about this device, such as whose it is or where it sits. Only you see it.', []);
        const field = identityState.binding.root.querySelector('template[data-device-note-field]')?.content.firstElementChild?.cloneNode(true);
        if (field) {
          field.dataset.mac = row.mac;
          field.dataset.saved = deviceNote(row);
          field.setAttribute('role', 'textbox');
          field.setAttribute('aria-multiline', 'false');
          paintDeviceNoteField(field, field.dataset.saved);
          field.addEventListener('focus', () => { if (field.dataset.placeholder === 'true') { field.textContent = ''; delete field.dataset.placeholder; } });
          field.addEventListener('keydown', event => {
            if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); field.textContent = field.dataset.saved; field.blur(); }
            else if (event.key === 'Enter') { event.preventDefault(); field.blur(); }
          });
          field.addEventListener('blur', () => { void saveDeviceWindowNote(field); });
          item.querySelector('[data-device-row-state]').appendChild(field);
        }
      }
      const health = deviceHealth.bodies[firewallMac(row.mac).toLowerCase()];
      if (health?.reading) {
        const item = add('Health', healthUpdate(health.reading.update), healthPresence(health), 'What this device reports about itself. It is asked once when you open this window.', [['Ask again', 'secondary', 'deviceHealthAgain']]);
        const body = item.querySelector('[data-device-row-body]');
        const tiles = identityState.binding.root.querySelector('template[data-device-health]')?.content.cloneNode(true);
        if (tiles) { body.hidden = false; body.appendChild(tiles); fillDeviceHealth(body, health.reading); }
        const at = healthTime(deviceHealth.askedAt), note = item.querySelector('[data-device-row-note]');
        note.textContent = deviceHealth.failed ? `Could not ask just now. Showing what was read at ${at}.` : `Asked once at ${at}. Nothing here updates on its own.`;
        note.hidden = false;
        item.querySelector('[data-device-health-again]').disabled = deviceHealth.busy;
      } else if (deviceHealth.failed && deviceHealth.askedAt === null) {
        const item = add('Health', 'Could not ask just now', '', 'What this device reports about itself. It is asked once when you open this window.', [['Ask again', 'secondary', 'deviceHealthAgain']]);
        const note = item.querySelector('[data-device-row-note]');
        note.textContent = 'No device answered. Press Ask again to try once more.'; note.hidden = false;
        item.querySelector('[data-device-health-again]').disabled = deviceHealth.busy;
      }
      group.hidden = !section.children.length;
      if (!group.hidden) group.appendChild(section);
    }
    function fillDevicesWindow(row, dialog) {
      const template = identityState.binding.root.querySelector('template[data-device-sheet]');
      const body = dialog.querySelector('[data-devices-window-body]');
      if (!template || !body) return;
      const f = deviceFields(row), sheet = template.content.cloneNode(true);
      const name = sheet.querySelector('[data-device-sheet-name]');
      name.textContent = deviceMasked(f.name, 'hostname');
      sheet.querySelector('[data-device-sheet-subtitle]').textContent = deviceMasked(row.mac, 'mac');
      const role = sheet.querySelector('[data-device-sheet-role]');
      role.dataset.tone = f.tone; role.querySelector('.ui-status-mark__word').textContent = row.heard ? 'Here now · not pinned' : f.pinned ? (row.observed_lease ? 'Pinned · here now' : 'Pinned · not here') : (row.observed_lease ? 'On a lease' : 'Not here');
      const using = row.heard ? row.heard_address : row.observed_lease?.ip;
      const values = { using: using ? deviceMasked(using, 'ip') : '—', saved: f.pinned && f.address ? deviceMasked(f.address, 'ip') : 'Not pinned', last: identityLastActivityView(row, Date.now()).text, names: f.names.length ? f.names.map(name => deviceMasked(name, 'hostname')).join(', ') : 'None yet' };
      sheet.querySelectorAll('[data-device-fact]').forEach(node => { node.textContent = values[node.dataset.deviceFact] ?? ''; });
      renderDeviceManage(row, sheet);
      dialog.dataset.mac = row.mac;
      body.replaceChildren(sheet);
      dialog.setAttribute('aria-labelledby', name.id);
    }
    function refreshDevicesWindow(mac) {
      const binding = identityState.binding, dialog = binding?.root.querySelector('[data-devices-window]');
      const row = deviceRow(mac);
      if (!identityCurrent(binding) || !dialog?.open) return;
      const noteField = dialog.querySelector('[data-device-note-inline]');
      if (noteField && (document.activeElement === noteField || noteField.dataset.saving === 'true' || (noteField.dataset.placeholder !== 'true' && noteField.textContent !== noteField.dataset.saved))) return;
      if (row) fillDevicesWindow(row, dialog); else closeDevicesWindow(binding.root);
    }
    function openDevicesWindow(mac, opener) {
      const binding = identityState.binding, row = deviceRow(mac);
      if (!identityCurrent(binding) || binding.guest !== 'devices' || !row) return;
      const dialog = binding.root.querySelector('[data-devices-window]'); if (!dialog) return;
      fillDevicesWindow(row, dialog); openCrownDialog(dialog, opener); identitySetControls(binding);
      readDeviceHealth(binding);
    }
    function openDeviceConfirm(mac, mode, opener) {
      const binding = identityState.binding, row = deviceRow(mac), reservation = identityReservation(row);
      if (!identityCurrent(binding) || binding.guest !== 'devices' || identityState.writeBusy || !row) return;
      const naming = ['name-add', 'name-remove', 'name-adopt'].includes(mode);
      if (naming ? (!identityHas(binding, ['roster','dns']) || row.heard || !(reservation || row.observed_lease) || (mode === 'name-remove' && !deviceRemovableNames(row).length) || (mode === 'name-adopt' && !deviceAdoptableNames(row).length)) : (!identityHas(binding, ['roster','reservations']) || !reservation)) return;
      const dialog = binding.root.querySelector('[data-devices-confirm]'); if (!dialog) return;
      dialog.dataset.mac = mac; dialog.dataset.mode = mode; dialog.dataset.saved = reservation?.ip || '';
      dialog.querySelector('#devices-confirm-title').textContent = mode === 'name-add' ? 'Add a name' : mode === 'name-remove' ? 'Remove a name' : mode === 'name-adopt' ? 'Adopt a name' : mode === 'edit' ? 'Change saved number' : 'Unpin device';
      dialog.querySelector('[data-devices-confirm-words]').textContent = mode === 'name-adopt' ? 'An earlier version of the HomeServer wrote this name. Adopt it so it is managed here like the names you add.' : mode === 'name-add' && !reservation && row.observed_lease ? 'This device is on a lease, so adding a name pins it to the next free number and names it, in one step.' : mode === 'remove' ? (row.observed_lease ? 'Unpin this device? It takes any free number each time it connects.' : deviceFields(row).names.length ? 'Unpin this device? Its saved number is freed. Remove its name too if you want it off this list.' : 'Unpin this device? Its saved number is freed and it leaves this list until it connects again.') : '';
      const input = dialog.querySelector('input[name="ip"]'); input.value = reservation?.ip || ''; input.closest('label').hidden = mode !== 'edit';
      const nameInput = dialog.querySelector('input[name="name"]'); nameInput.value = ''; nameInput.closest('label').hidden = mode !== 'name-add';
      nameInput.closest('label').firstChild.nodeValue = `Name for ${deviceMasked(deviceFields(row).name, 'hostname')}`;
      const error = dialog.querySelector('[data-devices-name-error]'); error.textContent = ''; error.hidden = true;
      const list = dialog.querySelector('[data-devices-names-list]'); list.replaceChildren(); list.hidden = mode !== 'name-remove' && mode !== 'name-adopt';
      if (!list.hidden) (mode === 'name-adopt' ? deviceAdoptableNames(row) : deviceRemovableNames(row)).forEach(name => {
        const li = document.createElement('li'), text = document.createElement('span'), tone = mode === 'name-adopt' ? 'secondary' : 'danger';
        const remove = binding.root.querySelector(`template[data-device-list-action-template="${tone}"]`).content.firstElementChild.cloneNode(true);
        text.textContent = deviceMasked(name.name, 'hostname');
        if (mode === 'name-adopt') remove.dataset.deviceAdoptName = name.name; else remove.dataset.deviceRemoveName = name.name;
        remove.dataset.deviceNameAddress = name.address; remove.textContent = mode === 'name-adopt' ? 'Adopt' : 'Remove'; li.append(text, remove); list.appendChild(li);
      });
      dialog.querySelector('[data-devices-confirm-save]').hidden = mode === 'remove' || mode === 'name-remove' || mode === 'name-adopt';
      dialog.querySelector('[data-devices-confirm-save]').textContent = mode === 'name-add' ? 'Add name' : 'Save';
      dialog.querySelector('[data-devices-confirm-save]').disabled = true;
      dialog.querySelector('[data-devices-confirm-unpin]').hidden = mode !== 'remove';
      dialog.querySelector('[data-devices-confirm-forget]').hidden = true;
      openCrownDialog(dialog, opener);
    }
    function deviceNameWrite(binding, route, body) {
      const slot = identityMutationSlot(binding); if (!slot) return Promise.resolve(false);
      let failure = null;
      return scaffoldRegistry.run(binding, 'identity-write-device-name', async ctx => {
        try {
          if (!ctx.current() || !identityHas(binding, ['roster','dns']) || binding.guest !== 'devices') return false;
          const response = await fetch(route, {method:'POST', cache:'no-store', credentials:'same-origin', signal:ctx.signal, headers:{'content-type':'application/json'}, body:JSON.stringify(body)});
          const receipt = await response.json().catch(() => null), refusal = dnsRefusal(receipt);
          if (!response.ok || !receipt || refusal) throw new Error(refusal || receipt?.first_failing_boundary || receipt?.firstMissingSignal || receipt?.error || `Request failed (${response.status})`);
          dnsRequireAccepted(receipt);
          if (!ctx.current() || !identityCurrent(binding)) return false;
          ctx.ready(slot); return receipt;
        } catch (error) { failure = error; throw error; }
      }, {slots:[slot], retry:false, timeoutMs:100000}).then(result => { if (!result && failure) throw failure; return result; });
    }
    async function changeDeviceName(button = null) {
      const binding = identityState.binding, dialog = binding?.root.querySelector('[data-devices-confirm]');
      if (!dialog?.open || !identityHas(binding, ['roster','dns']) || binding.guest !== 'devices' || identityState.writeBusy) return;
      const row = deviceRow(dialog.dataset.mac), adding = dialog.dataset.mode === 'name-add', adopting = dialog.dataset.mode === 'name-adopt';
      if (!row || row.heard || (!adding && !adopting && dialog.dataset.mode !== 'name-remove')) return;
      const target = adding ? null : (adopting ? deviceAdoptableNames(row) : deviceRemovableNames(row)).find(name => name.name === (adopting ? button?.dataset.deviceAdoptName : button?.dataset.deviceRemoveName) && name.address === button?.dataset.deviceNameAddress);
      if (!adding && !target) return;
      const normalized = dnsNormalizeBareLabel(adding ? dialog.querySelector('input[name="name"]').value : target.name);
      const error = dialog.querySelector('[data-devices-name-error]');
      if (normalized.error) { error.textContent = normalized.error; error.hidden = false; return; }
      error.textContent = ''; error.hidden = true;
      const route = adding ? '/api/v1/network/identity/device/add' : adopting ? '/api/v1/network/dns/device-name/create' : '/api/v1/network/dns/device-name/remove';
      const body = adding ? {mac:row.mac, hostname:normalized.label, ip:null, move:false} : adopting ? {hostname:normalized.label, adopt:true} : {hostname:normalized.label, ip:target.address};
      identityState.writeBusy = true; identitySetControls(binding);
      try {
        const receipt = await deviceNameWrite(binding, route, body);
        if (receipt && identityCurrent(binding)) { closeCrownDialog(dialog); showCoronatioToast(adding ? 'Name added.' : adopting ? 'Name adopted.' : 'Name removed.', 'success'); await startIdentityReads(binding, {supersede:true}); }
      } catch (failure) {
        if (identityCurrent(binding)) {
          const message = failure?.message || 'DNS request failed';
          if (adopting) { const messages = {'dns-adopt-not-adoptable':'This name cannot be adopted.', 'dns-adopt-not-cleanly-squared':'This name cannot be cleanly adopted.', 'dns-adopt-source-moved':'The source changed; close this and try again.'}; error.textContent = messages[message] || message; error.hidden = false; }
          else if (adding) { error.textContent = message.endsWith('name-elsewhere') ? 'That name belongs to another device. Remove it there first.' : message; error.hidden = false; }
          else showCoronatioToast(message, 'error');
        }
      } finally { if (identityState.binding === binding) { identityState.writeBusy = false; identitySetControls(binding); } }
    }
    async function saveDeviceNumber(mode) {
      const binding = identityState.binding, dialog = binding?.root.querySelector('[data-devices-confirm]');
      if (!dialog?.open || dialog.dataset.mode !== mode || !identityCurrent(binding) || !identityHas(binding, ['roster','reservations']) || identityState.writeBusy) return;
      const row = deviceRow(dialog.dataset.mac), reservation = identityReservation(row);
      if (!reservation || reservation.ip !== dialog.dataset.saved) return;
      const ip = dialog.querySelector('input[name="ip"]').value.trim(); if (mode === 'edit' && (!ip || ip === reservation.ip)) return;
      deviceInternet.numberHeld.delete(firewallMac(row.mac)); redrawInternet(binding);
      identityState.writeBusy = true; identitySetControls(binding);
      try {
        const receipt = await identityWrite(binding, 'reservation', '/api/dhcp/reservations/' + encodeURIComponent(reservation.id), {method: mode === 'edit' ? 'PUT' : 'DELETE', body: mode === 'edit' ? JSON.stringify({ip}) : undefined}, ['roster','reservations']);
        if (receipt && identityCurrent(binding)) { closeCrownDialog(dialog); showCoronatioToast(mode === 'edit' ? 'Saved number updated.' : 'Device unpinned.', 'success'); await startIdentityReads(binding, {supersede:true}); }
      } catch (failure) {
        if (identityCurrent(binding)) {
          if (failure?.message === 'dhcp-reservation-held-by-firewall') {
            closeCrownDialog(dialog);
            deviceInternet.numberHeld.set(firewallMac(row.mac), 'Held by Internet access. Set it to Open first, then unpin it or change its number.'); redrawInternet(binding);
            const error = binding.root.querySelector('[data-dhcp-error]'); if (error) { error.hidden = true; error.textContent = ''; }
          } else showCoronatioToast(failure?.message || 'DHCP request failed', 'error');
        }
      } finally { if (identityState.binding === binding) { identityState.writeBusy = false; identitySetControls(binding); } }
    }
    async function wakeDevice(button, binding) {
      const mac = button.dataset.deviceWake, row = deviceRow(mac);
      const ip = deviceWakeIp(row);
      if (!identityCurrent(binding) || binding.guest !== 'devices' || !binding.root.contains(button) || !ip || deviceWakeInFlight.has(firewallMac(mac))) return;
      deviceWakeInFlight.add(firewallMac(mac)); button.disabled = true;
      let sent = false;
      try { const response = await fetch('/api/wakeonlan/wake', {method:'POST', credentials:'same-origin', headers:{'content-type':'application/json'}, body:JSON.stringify({mac, ip})}); sent = response.ok; } catch (_) {}
      finally {
        deviceWakeInFlight.delete(firewallMac(mac));
        const active = identityState.binding;
        if (identityCurrent(active) && active.guest === 'devices') {
          active.root.querySelectorAll('[data-device-wake]').forEach(current => {
            if (firewallMac(current.dataset.deviceWake) !== firewallMac(mac)) return;
            current.disabled = false;
            if (active !== binding) return;
            const note = current.closest('[data-device-row]')?.querySelector('[data-device-row-note]');
            if (note) { note.textContent = sent ? 'Sent' : 'Not sent'; note.hidden = false; }
          });
          if (active === binding) showCoronatioToast(sent ? 'Wake signal sent.' : 'Wake signal could not be sent.', sent ? 'success' : 'error');
        }
      }
    }
    function paintDeviceNoteField(field, value) {
      const text = document.createElement('span');
      text.className = value ? 'ui-editable-field__value' : 'ui-editable-field__value ui-editable-field__placeholder';
      text.textContent = value || 'Add a note…';
      field.replaceChildren(text);
      if (value) delete field.dataset.placeholder; else field.dataset.placeholder = 'true';
    }
    async function saveDeviceWindowNote(field) {
      const binding = identityState.binding, dialog = binding?.root.querySelector('[data-devices-window]');
      if (!dialog?.open || !dialog.contains(field) || !identityHas(binding, ['roster']) || deviceNotesBinding !== binding) return;
      const row = deviceRow(field.dataset.mac), note = field.textContent;
      if (!row || note === field.dataset.saved) { paintDeviceNoteField(field, field.dataset.saved); return; }
      if (identityState.writeBusy || deviceNote(row) !== field.dataset.saved) { showCoronatioToast('Device note could not be saved. Please try again.', 'error'); return; }
      identityState.writeBusy = true; identitySetControls(binding);
      field.dataset.saving = 'true';
      field.setAttribute('contenteditable', 'false');
      try {
        const receipt = await identityWrite(binding, 'device-note', '/api/network/notes', {method:'PUT', body:JSON.stringify({mac:row.mac, note})}, ['roster']);
        if (receipt && identityCurrent(binding)) {
          if (receipt.notes && typeof receipt.notes === 'object' && !Array.isArray(receipt.notes)) identityState.notes = receipt.notes;
          else { const mac = canonicalNetworkNoteMac(row.mac); if (mac) identityState.notes[mac] = note; }
          field.dataset.saved = note; paintDeviceNoteField(field, note); showCoronatioToast('Device note saved.', 'success');
        } else if (identityCurrent(binding)) {
          showCoronatioToast('Device note could not be saved.', 'error');
        }
      } catch (failure) { if (identityCurrent(binding)) showCoronatioToast(failure?.message || 'Device note could not be saved', 'error'); }
      finally { delete field.dataset.saving; if (field.isConnected) field.setAttribute('contenteditable', 'true'); if (identityState.binding === binding) { identityState.writeBusy = false; identitySetControls(binding); } }
    }
    function deviceSitesError(binding, text) {
      const error = binding.root.querySelector('[data-devices-sites-error]');
      if (error) { error.textContent = text || ''; error.hidden = !text; }
    }
    function deviceSiteHostname(value) {
      const host = String(value || '').trim().toLowerCase().replace(/\.$/, '');
      if (!host || host.length > 253) return '';
      const labels = host.split('.');
      return labels.every(label => label.length <= 63 && /^[a-z0-9](?:[a-z0-9-]*[a-z0-9])?$/.test(label)) ? host : '';
    }
    function renderDeviceSites(binding) {
      if (!deviceInternetCurrent(binding) || !deviceInternet.sheet) return;
      const dialog = binding.root.querySelector('[data-devices-sites]'), state = deviceInternet.sheet;
      const list = dialog.querySelector('[data-devices-sites-list]'); list.replaceChildren();
      state.hosts.forEach(host => {
        const li = document.createElement('li'), text = document.createElement('span');
        const remove = binding.root.querySelector('template[data-device-list-action-template="secondary"]').content.firstElementChild.cloneNode(true);
        text.textContent = host;
        remove.dataset.deviceSiteRemove = host; remove.textContent = 'Remove'; li.append(text, remove); list.appendChild(li);
      });
      dialog.querySelector('[data-devices-sites-save]').disabled = !state.ready || deviceInternet.busy.has(state.mac);
    }
    function closeDeviceSites(binding) {
      const dialog = binding?.root.querySelector('[data-devices-sites]'); if (dialog) closeCrownDialog(dialog);
      if (deviceInternet.binding === binding) deviceInternet.sheet = null;
      if (dialog) { deviceSitesError(binding, ''); dialog.querySelector('input[name="site"]').value = ''; }
      redrawInternet(binding);
    }
    async function openDeviceSites(binding, mac, opener, force = false) {
      if (!deviceInternetReady(binding)) return;
      const row = deviceInternetRow(mac), roster = deviceRow(mac); if (!row || !roster) return;
      const state = { mac, hosts: Array.isArray(row.hostnames) ? row.hostnames.slice() : [], revision: row.revision, ready: !row.registered || (!force && Array.isArray(row.hostnames) && row.revision != null) };
      deviceInternet.sheet = state;
      const dialog = binding.root.querySelector('[data-devices-sites]');
      dialog.querySelector('#devices-sites-title').textContent = `${deviceMasked(deviceFields(roster).name, 'hostname')} can reach only these websites.`;
      deviceSitesError(binding, ''); renderDeviceSites(binding); if (!dialog.open) openCrownDialog(dialog, opener);
      if (!state.ready) {
        try {
          const response = await fetch(`/api/firewall/children/${encodeURIComponent(mac)}/whitelist`, {cache:'no-store', credentials:'same-origin'});
          const body = await response.json(); if (!response.ok || firewallRefusal(body)) throw body;
          const hosts = firewallRows(body, 'hostnames'), revision = body.revision ?? body.payload?.revision ?? body.payload?.result?.revision;
          if (!hosts || revision == null) throw new Error('Website list is unavailable.');
          if (!deviceInternetCurrent(binding) || deviceInternet.sheet !== state || !dialog.open) return;
          state.hosts = hosts.slice(); state.revision = revision; state.ready = true; renderDeviceSites(binding);
        } catch (failure) { if (deviceInternetCurrent(binding) && deviceInternet.sheet === state && dialog.open) deviceSitesError(binding, firewallMessage(failure)); }
      }
    }
    async function writeDeviceInternet(binding, mac, way, hosts = [], revision) {
      const row = deviceInternetRow(mac);
      if (!deviceInternetReady(binding) || !row || deviceInternet.busy.has(mac)) return false;
      const route = way === 'open' ? `/api/firewall/children/${encodeURIComponent(mac)}` : row.registered ? '/api/firewall/way' : '/api/firewall/children';
      const data = {mac, way: way === 'only' ? 'allowlist' : way};
      if (way === 'only') data.hostnames = hosts;
      if (row.registered && way !== 'open') data.revision = way === 'only' ? revision : row.revision;
      if (row.registered && way !== 'open' && data.revision == null) { deviceInternet.errors.set(mac, 'This device’s setting could not be loaded. Refresh and try again.'); redrawInternet(binding); return false; }
      deviceInternet.errors.delete(mac); deviceInternet.busy.add(mac); redrawInternet(binding); renderDeviceSites(binding);
      const controller = new AbortController(), timer = setTimeout(() => controller.abort(), 30000);
      let failure = null;
      try {
        const response = await fetch(route, {method: way === 'open' ? 'DELETE' : 'POST', cache:'no-store', credentials:'same-origin', signal:controller.signal, headers:way === 'open' ? {} : {'content-type':'application/json'}, ...(way === 'open' ? {} : {body:JSON.stringify(data)})});
        const body = await response.json().catch(() => null); if (!response.ok || firewallRefusal(body)) throw body || new Error(`Request failed (${response.status})`);
      } catch (error) { failure = error; } finally { clearTimeout(timer); }
      if (!deviceInternetCurrent(binding)) return false;
      startIdentityReads(binding, {supersede:true}).catch(() => {});
      const results = await readDeviceInternet(binding, {supersede:true});
      if (!deviceInternetCurrent(binding)) return false;
      let success = !failure;
      if (failure && results.every(Boolean)) {
        const held = deviceInternetRow(mac), key = host => String(host).trim().toLowerCase().replace(/\.$/, '');
        success = firewallWay(held) === way && (way !== 'only' || (Array.isArray(held?.hostnames) && held.hostnames.length === hosts.length && hosts.every(host => held.hostnames.some(other => key(other) === key(host)))));
      }
      if (failure && !success) {
        const message = results.every(Boolean) ? firewallMessage(failure) : 'The setting may have changed. Refresh to see its current state.';
        deviceInternet.errors.set(mac, message);
        const signal = failure?.firstMissingSignal || failure?.payload?.firstMissingSignal;
        if (signal === 'firewall-revision-conflict' && deviceInternet.sheet?.mac === mac) { await openDeviceSites(binding, mac, null, true); if (deviceInternetCurrent(binding)) deviceSitesError(binding, firewallMessage(failure)); }
        else if (deviceInternet.sheet?.mac === mac) deviceSitesError(binding, message);
      }
      if (!deviceInternetCurrent(binding)) return false;
      const outcome = way === 'only' ? 'Allowed sites' : 'Internet access';
      showCoronatioToast(success ? `${outcome} saved.` : `${outcome} could not be saved.`, success ? 'success' : 'error');
      if (success) deviceInternet.numberHeld.delete(mac);
      deviceInternet.busy.delete(mac); redrawInternet(binding); renderDeviceSites(binding); return success;
    }
    document.addEventListener('input', event => {
      const input = event.target.closest?.('[data-devices-confirm] input'); if (!input) return;
      const dialog = input.closest('[data-devices-confirm]');
      if (dialog.dataset.mode === 'edit' && input.name === 'ip') dialog.querySelector('[data-devices-confirm-save]').disabled = !input.value.trim() || input.value.trim() === dialog.dataset.saved;
      else if (dialog.dataset.mode === 'name-add' && input.name === 'name') dialog.querySelector('[data-devices-confirm-save]').disabled = !input.value.trim();
    }, true);
    document.addEventListener('submit', event => {
      const form = event.target.closest?.('[data-devices-sites-form]'), binding = identityState.binding;
      if (!form || !binding?.root.contains(form)) return;
      event.preventDefault();
      if (!deviceInternetReady(binding) || !deviceInternet.sheet?.ready || deviceInternet.busy.has(deviceInternet.sheet.mac)) return;
      const input = form.querySelector('input[name="site"]'), raw = input.value.trim(), host = deviceSiteHostname(raw);
      if (!raw) { deviceSitesError(binding, 'Enter a website name.'); showCoronatioToast('Enter a website name.', 'error'); return; }
      if (!host) { deviceSitesError(binding, 'Enter a valid website name, such as example.com.'); showCoronatioToast('Enter a valid website name.', 'error'); return; }
      if (deviceInternet.sheet.hosts.some(existing => deviceSiteHostname(existing) === host)) {
        deviceSitesError(binding, 'That website is already listed.'); showCoronatioToast('That website is already listed.', 'error'); return;
      }
      deviceInternet.sheet.hosts.push(host);
      input.value = ''; deviceSitesError(binding, ''); renderDeviceSites(binding);
    }, true);
    document.addEventListener('change', async event => {
      const input = event.target.closest?.('[data-device-internet] input.ui-segmented__input'), binding = identityState.binding;
      if (!input || !deviceInternetReady(binding) || !binding.root.contains(input) || input.disabled) return;
      const mac = input.closest('[data-device-internet]').dataset.deviceInternet, row = deviceInternetRow(mac), way = input.value;
      if (!row || !['open', 'only', 'blocked'].includes(way) || deviceInternet.busy.has(mac)) return;
      if (way === 'only') { redrawInternet(binding); openDeviceSites(binding, mac, input); return; }
      if (way === firewallWay(row)) return;
      if (firewallWay(row) === 'only' && !Array.isArray(row.hostnames)) {
        deviceInternet.busy.add(mac); redrawInternet(binding);
        try {
          const response = await fetch(`/api/firewall/children/${encodeURIComponent(mac)}/whitelist`, {cache:'no-store', credentials:'same-origin'});
          const body = await response.json(), hosts = firewallRows(body, 'hostnames');
          if (!response.ok || firewallRefusal(body) || !Array.isArray(hosts)) throw body;
          if (!deviceInternetReady(binding)) { if (deviceInternetCurrent(binding)) deviceInternet.busy.delete(mac); return; }
          row.hostnames = hosts;
        } catch (failure) {
          if (deviceInternetCurrent(binding)) { deviceInternet.errors.set(mac, firewallMessage(failure)); deviceInternet.busy.delete(mac); redrawInternet(binding); }
          return;
        }
        if (!deviceInternetReady(binding)) return;
        deviceInternet.busy.delete(mac);
      }
      if (firewallWay(row) === 'only' && row.hostnames.length) {
        deviceInternet.confirm = {mac, way};
        const dialog = binding.root.querySelector('[data-devices-confirm]'); dialog.dataset.mac = mac; dialog.dataset.mode = 'forget';
        dialog.querySelector('#devices-confirm-title').textContent = `Forget ${row.hostnames.length} ${row.hostnames.length === 1 ? 'site' : 'sites'}?`;
        dialog.querySelector('[data-devices-confirm-words]').textContent = '';
        dialog.querySelectorAll('input').forEach(item => { item.closest('label').hidden = true; });
        dialog.querySelector('[data-devices-names-list]').hidden = true; dialog.querySelector('[data-devices-name-error]').hidden = true;
        dialog.querySelector('[data-devices-confirm-save]').textContent = 'Save';
        dialog.querySelector('[data-devices-confirm-save]').hidden = true; dialog.querySelector('[data-devices-confirm-unpin]').hidden = true;
        dialog.querySelector('[data-devices-confirm-forget]').hidden = false;
        redrawInternet(binding); openCrownDialog(dialog, input); return;
      }
      writeDeviceInternet(binding, mac, way);
    }, true);
    window.addEventListener('click', event => {
      const pin = event.target.closest?.('[data-devices-window] [data-dhcp-pin]'), binding = identityState.binding;
      if (pin && !pin.disabled && deviceInternetCurrent(binding) && binding.root.contains(pin) && identityAddressAvailable(binding) && !identityState.writeBusy && deviceRow(pin.dataset.dhcpPin)) {
        deviceInternet.numberHeld.delete(firewallMac(pin.dataset.dhcpPin));
      }
    }, true);
    document.addEventListener('click', event => {
      const target = event.target instanceof Element ? event.target : null; if (!target) return;
      const binding = identityState.binding;
      const view = target.closest('[data-tab-scope="devices-views"] [data-tab-id]');
      if (view && binding) { openDeviceView(binding, view); return; }
      const healthAgain = target.closest('[data-device-health-again]');
      if (healthAgain && !healthAgain.disabled && binding?.root.contains(healthAgain)) { readDeviceHealth(binding); return; }
      const sites = target.closest('[data-devices-sites]');
      if (sites && binding?.root.contains(sites) && target.closest('[data-devices-sites-cancel], [data-modal-dismiss]')) {
        closeDeviceSites(binding);
        return;
      }
      if (deviceInternetReady(binding) && binding.root.contains(target)) {
        const only = target.closest('[data-device-internet] input.ui-segmented__input[value="only"]');
        if (only && !only.disabled) { event.preventDefault(); const mac = only.closest('[data-device-internet]').dataset.deviceInternet; redrawInternet(binding); openDeviceSites(binding, mac, only); return; }
        const remove = target.closest('[data-device-site-remove]');
        if (remove && deviceInternet.sheet?.ready && !deviceInternet.busy.has(deviceInternet.sheet.mac)) { deviceInternet.sheet.hosts = deviceInternet.sheet.hosts.filter(host => host !== remove.dataset.deviceSiteRemove); renderDeviceSites(binding); return; }
        if (target.closest('[data-devices-sites-save]')) {
          const state = deviceInternet.sheet; if (!state?.ready || deviceInternet.busy.has(state.mac)) return;
          if (!state.hosts.length) { deviceSitesError(binding, 'Add at least one website.'); showCoronatioToast('Add at least one website.', 'error'); return; }
          writeDeviceInternet(binding, state.mac, 'only', state.hosts.slice(), state.revision).then(ok => { if (ok && deviceInternetCurrent(binding) && deviceInternet.sheet === state) closeDeviceSites(binding); }); return;
        }
        if (target.closest('[data-devices-confirm-forget]')) {
          const pending = deviceInternet.confirm, dialog = binding.root.querySelector('[data-devices-confirm]');
          if (dialog?.open && dialog.dataset.mode === 'forget' && pending) { deviceInternet.confirm = null; closeCrownDialog(dialog); writeDeviceInternet(binding, pending.mac, pending.way); } return;
        }
      }
      const wake = target.closest('[data-device-wake]');
      if (wake && binding?.root.contains(wake)) { wakeDevice(wake, binding); return; }
      const nameAdd = target.closest('[data-device-name-add]'), nameRemove = target.closest('[data-device-name-remove]'), nameAdopt = target.closest('[data-device-name-adopt]');
      if ((nameAdd || nameRemove || nameAdopt) && binding?.root.contains(nameAdd || nameRemove || nameAdopt)) { const button = nameAdd || nameRemove || nameAdopt; openDeviceConfirm(nameAdd ? button.dataset.deviceNameAdd : nameRemove ? button.dataset.deviceNameRemove : button.dataset.deviceNameAdopt, nameAdd ? 'name-add' : nameRemove ? 'name-remove' : 'name-adopt', button); return; }
      const change = target.closest('[data-device-change]'), unpin = target.closest('[data-device-unpin]');
      if ((change || unpin) && binding?.root.contains(change || unpin)) { const button = change || unpin; openDeviceConfirm(change ? button.dataset.deviceChange : button.dataset.deviceUnpin, change ? 'edit' : 'remove', button); return; }
      const confirm = target.closest('[data-devices-confirm]');
      if (confirm && binding?.root.contains(confirm)) {
        if (target.closest('[data-devices-confirm-cancel], [data-modal-dismiss]')) { closeCrownDialog(confirm); return; }
        if (target.closest('[data-devices-confirm-save]') && !target.closest('[data-devices-confirm-save]').disabled) { if (confirm.dataset.mode === 'name-add') changeDeviceName(); else saveDeviceNumber('edit'); return; }
        const removeName = target.closest('[data-device-remove-name]'); if (removeName) { changeDeviceName(removeName); return; }
        const adoptName = target.closest('[data-device-adopt-name]'); if (adoptName) { changeDeviceName(adoptName); return; }
        if (target.closest('[data-devices-confirm-unpin]')) { saveDeviceNumber('remove'); return; }
      }
      const face = target.closest('[data-device-open]');
      if (face && identityState.binding?.root.contains(face)) { openDevicesWindow(face.dataset.deviceOpen, face); return; }
      const close = target.closest('[data-devices-close]'); if (close) closeDevicesWindow(close.closest('[data-pane-panel="devices"]'));
    }, true);
    window.addEventListener('coronatio:native-pane-reset', event => {
      if (event.detail?.id === 'devices') { deviceNotesBinding = null; identityState.notes = {}; closeDevicesWindow(event.detail.pane); resetDeviceViews(event.detail.pane); clearDeviceInternet(); }
    });
    window.addEventListener('coronatio:privileged-state-retired', () => {
      deviceNotesBinding = null; identityState.notes = {}; clearDeviceInternet();
      window.scaffoldRegistry?.retire('devices', 'Admin role retired');
      document.querySelectorAll('[data-pane-panel="devices"]').forEach(pane => { closeDevicesWindow(pane); resetDeviceViews(pane); pane.querySelector('[data-devices-tiles]')?.replaceChildren(); });
    });
    return { hydrateDevices, renderDeviceTiles };
};
