fn shell_dhcp_client() -> &'static str {
    r####"    // One active binding owns this bounded last-good projection; reads stay independent.
    const identityState = { roster: [], boundary: {}, dhcpBoundary: {}, dhcpBoundaryCommitted: null, dhcpBoundaryChoice: null, leases: [], reservations: [], dns: {}, notes: {}, modalMac: null, anonymized: false, reservation: null, binding: null, ready: { roster: false, boundary: false, leases: false, reservations: false, dns: false }, dhcpReady: { statistics: false, pool: false }, statistics: null, writeBusy: false };
    const identityWakeInFlight = new Set();
    const identityPerspective = Object.freeze({
      address: Object.freeze({ lead: ['MAC', 'Observed lease', 'Declared reservation'], emphasis: 'address', writable: true }),
      name: Object.freeze({ lead: ['MAC', 'Names', 'Claim state'], emphasis: 'name', writable: true }),
      liveness: Object.freeze({ lead: ['MAC', 'Last activity', 'Observed IP'], emphasis: 'liveness', writable: false, notes: true }),
    });
    const identityText = value => String(value ?? '—');
    const identityRows = payload => { let value = payload; for (let depth = 0; depth < 5; depth += 1) { if (Array.isArray(value)) return value; if (!value || typeof value !== 'object') return []; for (const key of ['devices', 'roster', 'leases', 'reservations', 'items']) if (Array.isArray(value[key])) return value[key]; value = value.payload?.result || value.payload || value.result || value.data?.result || value.data || value.receipt; } return []; };
    function identityReadRefusal(value, depth = 0) { if (!value || typeof value !== 'object' || depth > 5) return null; const signal = value.firstMissingSignal && value.firstMissingSignal !== 'none' ? value.firstMissingSignal : null; if (value.ok === false || value.success === false || signal) return signal || value.first_failing_boundary || value.error || value.first_missing_signal || 'network-identity-read-refused'; for (const key of ['payload', 'result', 'data', 'receipt', 'readback']) { const refusal = identityReadRefusal(value[key], depth + 1); if (refusal) return refusal; } return null; }
    function identityResult(body) { const refusal = identityReadRefusal(body); if (refusal) throw new Error(refusal); if (!body || typeof body !== 'object') throw new Error('Network identity response is incomplete'); return body; }
    function identityArray(body) { const result = identityResult(body); if (!Array.isArray(result)) throw new Error('Network identity array is unavailable'); return result; }
    function identityJson(route, options = {}) { return fetch(route, { cache: 'no-store', headers: options.body ? {'content-type':'application/json'} : {}, ...options }).then(async response => { const body = await response.json().catch(() => ({})); if (!response.ok) throw new Error(body.first_failing_boundary || body.firstMissingSignal || body.error || `Request failed (${response.status})`); return body; }); }
    function identityCurrent(binding = identityState.binding) { return Boolean(binding && identityState.binding === binding && headerState.isAdmin && ['dhcp', 'unbound', 'devices'].includes(binding.guest) && window.scaffoldRegistry?.current(binding)); }
    function identityHas(binding, keys) { return identityCurrent(binding) && keys.every(key => identityState.ready[key] === true); }
    function identityMutationSlot(binding) { return binding?.root?.querySelector('[data-scaffold-slot="identity-mutation"]') || binding?.root?.querySelector('[data-scaffold-slot="identity-roster"]') || null; }
    function identitySetControls(binding = identityState.binding, preserveReadySlots = false) {
      const root = binding?.root; if (!(root instanceof Element) || !root.isConnected) return;
      const current = identityCurrent(binding); const addressReady = identityHas(binding, ['roster', 'boundary', 'leases', 'reservations']); const reservationReady = identityHas(binding, ['roster', 'reservations']);
      root.querySelectorAll('[data-dhcp-pin], [data-identity-claim]').forEach(node => { if (scaffoldReadProjectionAllowed(node, preserveReadySlots)) node.disabled = !current || !addressReady || identityState.writeBusy; });
      root.querySelectorAll('[data-dhcp-edit], [data-dhcp-remove]').forEach(node => { if (scaffoldReadProjectionAllowed(node, preserveReadySlots)) node.disabled = !current || !reservationReady || identityState.writeBusy; });
      root.querySelectorAll('[data-edit-note-button]').forEach(node => { if (scaffoldReadProjectionAllowed(node, preserveReadySlots)) node.disabled = !current || !identityState.ready.roster || identityState.writeBusy; });
      root.querySelectorAll('[data-identity-claim-save], [data-identity-reservation-save]').forEach(node => { if (scaffoldReadProjectionAllowed(node, preserveReadySlots)) node.disabled = !current || !addressReady || identityState.writeBusy; });
      root.querySelectorAll('[data-dhcp-boundary]').forEach(node => { if (scaffoldReadProjectionAllowed(node, preserveReadySlots)) node.disabled = !current || !identityState.dhcpReady.statistics || !identityState.dhcpReady.pool || identityState.writeBusy; });
      root.querySelectorAll('[data-dhcp-boundary-save]').forEach(node => { node.disabled = !current || !identityState.dhcpReady.statistics || !identityState.dhcpReady.pool || identityState.writeBusy || identityState.dhcpBoundaryChoice === null; });
    }
    function identityMarkRetired(binding) {
      if (identityState.binding !== binding) return;
      Object.keys(identityState.ready).forEach(key => { identityState.ready[key] = false; });
      identityState.dhcpReady.statistics = false; identityState.dhcpReady.pool = false; identityState.dhcpBoundaryChoice = null;
      const root = binding.root; if (!(root instanceof Element) || !root.isConnected) return;
      identitySetControls(binding);
    }
    function identityAdopt(binding) {
      if (!binding || !headerState.isAdmin || !['dhcp', 'unbound', 'devices'].includes(binding.guest)) return false;
      if (identityState.binding === binding) return identityCurrent(binding);
      const previous=identityState.binding; if(previous&&previous!==binding)window.scaffoldRegistry?.retire(previous,'Identity binding replaced');
      identityState.binding = binding;
      Object.keys(identityState.ready).forEach(key => { identityState.ready[key] = false; });
      identityState.dhcpReady.statistics = false; identityState.dhcpReady.pool = false; identityState.dhcpBoundaryChoice = null;
      identityState.writeBusy = false; identityState.modalMac = null; identityState.reservation = null;
      window.scaffoldRegistry.onRetire(binding, () => identityMarkRetired(binding));
      return identityCurrent(binding);
    }
    window.addEventListener('coronatio:native-pane-reset', event => {
      const detail = event.detail || {}, pane = detail.pane, binding = identityState.binding;
      if (!['dhcp', 'unbound', 'devices'].includes(detail.id) || !(pane instanceof Element) || !pane.isConnected || document.querySelector(`[data-pane-panel="${detail.id}"]`) !== pane) return;
      if (!binding || binding.guest !== detail.id || window.scaffoldRegistry?.current(binding)) return;
      identityState.roster = []; identityState.boundary = {}; identityState.dhcpBoundary = {}; identityState.dhcpBoundaryCommitted = null;
      identityState.leases = []; identityState.reservations = []; identityState.dns = {}; identityState.notes = {};
      identityState.modalMac = null; identityState.anonymized = false; identityState.reservation = null; identityState.writeBusy = false;
      Object.keys(identityState.ready).forEach(key => { identityState.ready[key] = false; });
      identityState.dhcpReady.statistics = false; identityState.dhcpReady.pool = false; identityState.dhcpBoundaryChoice = null; identityState.statistics = null; identityState.binding = null;
    });
    function identityRead(binding, key, route, slotName, validate, apply, options = {}) {
      const slot = binding.root.querySelector(`[data-scaffold-slot="${slotName}"]`); if (!slot) return Promise.resolve(false);
      return scaffoldRegistry.run(binding, `identity-${key}`, async ctx => {
        if (!ctx.current() || !identityCurrent(binding)) return false;
        identityState.ready[key] = false;
        identitySetControls(binding, true); if (key === 'boundary' || key === 'leases' || key === 'reservations' || key === 'roster') renderIdentityRoster('address', binding, true);
        document.dispatchEvent(new CustomEvent('coronatio:network-identity-started', { detail: { binding, key } }));
        const body = await ctx.fetchJson(route);
        if (!ctx.current() || !identityCurrent(binding)) return false;
        const value = validate(body);
        if (!ctx.current() || !identityCurrent(binding)) return false;
        apply(value);
        if (!ctx.current() || !identityCurrent(binding)) return false;
        identityState.ready[key] = true;
        identityRender(binding);
        identitySetControls(binding);
        document.dispatchEvent(new CustomEvent('coronatio:network-identity-updated', { detail: { binding, key } }));
        ctx.ready(slot);
        const error = binding.root.querySelector('[data-dhcp-error]'); if (error && key !== 'dns') error.hidden = true;
        return true;
      }, { slots: [slot], supersede: options.supersede === true, onFailure: ({ current, reason }) => { if (!current() || !identityCurrent(binding)) return; identityState.ready[key] = false; identitySetControls(binding, true); if (key === 'boundary' || key === 'leases' || key === 'reservations') renderIdentityRoster('address', binding, true); const error = binding.root.querySelector('[data-dhcp-error]'); if (error) { error.hidden = false; error.textContent = `Network identity unavailable: ${reason || 'Read failed'}`; } document.dispatchEvent(new CustomEvent('coronatio:network-identity-failed', { detail: { binding, key, reason } })); } });
    }
    function identityRender(binding) {
      if (!identityCurrent(binding)) return;
      if (binding.guest === 'dhcp') { const loading=binding.root.querySelector('[data-dhcp-loading]'),slot=binding.root.querySelector('[data-scaffold-slot="identity-roster"]'); if(loading)loading.hidden=identityState.ready.roster||Boolean(slot?.dataset.scaffoldUpdatedAt); renderIdentityRoster('address', binding); }
      if (binding.guest === 'devices') renderDeviceTiles(binding);
      identitySetControls(binding);
    }
    function startIdentityReads(binding, options = {}) {
      if (!identityAdopt(binding)) return Promise.resolve(false);
      const reads = [
        identityRead(binding, 'roster', '/api/network/device', 'identity-roster', identityArray, value => { identityState.roster = value; }, options),
        identityRead(binding, 'boundary', '/api/network/dhcp/boundary', 'identity-boundary', body => { const value = identityResult(body); if (!value || typeof value !== 'object' || Array.isArray(value) || typeof value.start !== 'string' || typeof value.end !== 'string' || !value.start || !value.end) throw new Error('DHCP boundary data is unavailable'); return {start:value.start,end:value.end}; }, value => { identityState.boundary = value; }, options),
        identityRead(binding, 'leases', '/api/network/dhcp/leases', 'identity-leases', identityArray, value => { identityState.leases = value; }, options),
        identityRead(binding, 'reservations', '/api/network/dhcp/reservations', 'identity-reservations', identityArray, value => { identityState.reservations = value; }, options),
        identityRead(binding, 'dns', '/api/network/dns/read', 'identity-dns', body => { const value = identityResult(body); if (!value || typeof value !== 'object' || Array.isArray(value) || !Array.isArray(value.devices) || !Array.isArray(value.aliases)) throw new Error('DNS record data is unavailable'); return {devices:value.devices,aliases:value.aliases}; }, value => { identityState.dns = value; }, options),
      ];
      return Promise.all(reads);
    }
    function identityIp(row, key) { return row?.[key]?.ip || '—'; }
    function dhcpMasked(value, kind) { const raw = String(value || '—'); if (!identityState.anonymized) return escapeHtml(raw); if (kind === 'mac') return raw.split(':').map((part, index) => index < 3 ? part : '••').join(':'); if (kind === 'ip') return raw.replace(/\.\d+$/, '.•••'); return raw ? 'Private device' : '—'; }
    function identityReservation(row) { const reservation = row?.declared_reservation; if (!reservation || typeof reservation !== 'object') return null; const id = reservation.id || reservation.reservationId || reservation.reservation_id || row.reservation_id || row.reservationId || row.mac; return id ? { id: String(id), ip: reservation.ip || reservation['ip-address'] || reservation.ipAddress || '' } : null; }
    function identityLastActivityView(row, now) {
      const value = row?.observed_lease?.last_activity;
      if ((typeof value !== 'string' && typeof value !== 'number') || (typeof value === 'string' && !value.trim())) return { text: 'Never', title: '' };
      const seconds = Number(value);
      const instant = new Date(seconds * 1000);
      if (!Number.isFinite(seconds) || !Number.isFinite(instant.getTime())) return { text: 'Never', title: '' };
      const elapsed = Math.max(0, (now - instant.getTime()) / 1000);
      const days = Math.floor(elapsed / 86400);
      const text = elapsed < 60 ? 'just now' : elapsed < 3600 ? `${Math.floor(elapsed / 60)} min ago` : elapsed < 86400 ? `${Math.floor(elapsed / 3600)} h ago` : elapsed < 2592000 ? `${days} ${days === 1 ? 'day' : 'days'} ago` : instant.toLocaleDateString('en-US', { month: 'short', day: 'numeric', year: 'numeric' });
      return { text, title: instant.toLocaleString() };
    }
        function identityRosterMarkup(row, perspective) { const cfg = identityPerspective[perspective]; const names = (row.dns_names || []).join(', ') || '—'; const marks = (row.mismatches || []).map(identityText).join(', ') || 'None'; const observed = identityIp(row, 'observed_lease'); const declared = identityIp(row, 'declared_reservation'); if (!cfg.writable) { const wakeIp = row?.observed_lease?.ip || row?.declared_reservation?.ip || ''; const wake = wakeIp ? `<button type="button" class="ui-button ui-button--secondary ui-button--small" data-admin-only="true" ${headerState.isAdmin ? '' : 'hidden aria-hidden="true"'} data-identity-wake data-mac="${escapeHtml(row.mac)}" data-ip="${escapeHtml(wakeIp)}" ${identityWakeInFlight.has(String(row.mac)) ? 'disabled' : ''}>Wake</button><span data-identity-wake-result aria-live="polite"></span>` : ''; const activity = identityLastActivityView(row, Date.now()); const canonicalMac = canonicalNetworkNoteMac(row.mac), note = canonicalMac ? identityState.notes[canonicalMac] ?? '' : '', pencil = headerState.isAdmin ? `<button type="button" class="edit-note-button" data-edit-note-button data-mac="${escapeHtml(row.mac)}" data-note="${escapeHtml(note)}" title="Edit device note" aria-label="Edit note for ${escapeHtml(row.mac)}"><i class="fas fa-pencil-alt" aria-hidden="true"></i></button>` : ''; return `<tr data-device-mac="${escapeHtml(row.mac)}" data-scaffold-key="identity-row:${escapeHtml(row.mac)}" data-roster-emphasis="${cfg.emphasis}"><td><code>${dhcpMasked(row.mac, 'mac')}</code></td><td title="${identityState.anonymized ? '' : escapeHtml(activity.title)}">${dhcpMasked(activity.text, 'hostname')}</td><td>${dhcpMasked(observed, 'ip')}</td><td>${dhcpMasked(names, 'hostname')}</td><td class="device-note-cell" data-label="Note:"><span class="note-text" data-note-text data-mac="${escapeHtml(row.mac)}">${dhcpMasked(note, 'hostname')}</span>${pencil}</td><td>${escapeHtml(row.claim_state || 'unclaimed')}</td><td>${escapeHtml(marks)}</td><td>${wake}</td></tr>`; } const reservation = identityReservation(row); if (perspective === 'address') { const state = reservation ? `<span class="ui-badge ui-badge--pill ui-badge--outline ui-badge--success dhcp-pin-badge" aria-label="Pinned address">Pinned</span>` : '<span class="ui-badge ui-badge--pill ui-badge--outline ui-badge--info dhcp-unpinned-state">Available to pin</span>'; const action = reservation ? `<button type="button" class="ui-button ui-button--secondary ui-button--small" data-dhcp-edit="${escapeHtml(reservation.id)}" data-dhcp-ip="${escapeHtml(reservation.ip)}">Edit</button><button type="button" class="ui-button ui-button--danger ui-button--small" data-dhcp-remove="${escapeHtml(reservation.id)}">Unreserve</button>` : `<button type="button" class="ui-button ui-button--primary ui-button--small" data-dhcp-pin="${escapeHtml(row.mac)}">Pin</button>`; return `<tr class="dhcp-device-row ${reservation ? 'dhcp-device-row--pinned' : 'dhcp-device-row--lease'}" data-device-mac="${escapeHtml(row.mac)}" data-scaffold-key="identity-row:${escapeHtml(row.mac)}"><td><code>${dhcpMasked(row.mac, 'mac')}</code></td><td>${dhcpMasked(observed, 'ip')}</td><td>${dhcpMasked(declared, 'ip')}</td><td>${dhcpMasked(names, 'hostname')}</td><td>${state}</td><td class="dhcp-device-actions">${action}</td></tr>`; } const lead = names; const action = reservation ? `<button type="button" class="ui-button ui-button--secondary ui-button--small" data-dhcp-edit="${escapeHtml(reservation.id)}" data-dhcp-ip="${escapeHtml(reservation.ip)}">Edit</button><button type="button" class="ui-button ui-button--danger ui-button--small" data-dhcp-remove="${escapeHtml(reservation.id)}">Remove</button>` : `<button type="button" class="ui-button ui-button--primary ui-button--small" data-identity-claim="${escapeHtml(row.mac)}">Claim</button>`; return `<tr data-device-mac="${escapeHtml(row.mac)}" data-scaffold-key="identity-row:${escapeHtml(row.mac)}" data-roster-emphasis="${cfg.emphasis}"><td><code>${dhcpMasked(row.mac, 'mac')}</code></td><td>${dhcpMasked(lead, 'hostname')}</td><td>${dhcpMasked(observed, 'ip')}</td><td>${dhcpMasked(declared, 'ip')}</td><td>${dhcpMasked(names, 'hostname')}</td><td>${escapeHtml(row.claim_state || 'unclaimed')}</td><td>${escapeHtml(marks)}</td><td>${action}</td></tr>`; }
    function dhcpDeviceRow(row) {
      const reservation = identityReservation(row), observed = identityIp(row, 'observed_lease');
      const names = Array.isArray(row.dns_names) ? row.dns_names : [];
      const hostname = row.hostname || row.observed_lease?.hostname || names[0] || 'Unknown device';
      const state = !row.observed_lease ? 'offline' : reservation ? (names[0] || '—') : 'lease only';
      const ip = reservation?.ip || observed;
      const stateHint = state === 'offline' ? 'Not holding a ticket right now.' : state === '—' ? 'Here, but has no nickname.' : state === 'lease only' ? "Has a ticket for now, but it isn't pinned, so the number can change." : 'Other devices can reach it by this name.';
      const unknownHint = hostname === 'Unknown device' ? ' tabindex="0" data-explain-hint="This device hasn\'t told us its name."' : '';
      return `<div class="dhcp-row ${reservation ? 'dhcp-row--reserved' : ''}" data-scaffold-key="dhcp:${escapeHtml(row.mac)}"><span class="dhcp-row-name">${reservation ? '<span class="dhcp-pin" tabindex="0" aria-label="Reserved" data-explain-hint="Pinned: this device always gets the same number.">📌</span>' : ''}<span${unknownHint}>${dhcpMasked(hostname, 'hostname')}</span></span><span tabindex="0" data-explain-hint="This device's ticket number on your network.">${escapeHtml(ip)}</span><span tabindex="0" data-explain-hint="${escapeHtml(stateHint)}">${state === names[0] ? dhcpMasked(state, 'hostname') : escapeHtml(state)}</span>${!reservation && row.observed_lease ? `<button type="button" class="ui-button ui-button--secondary ui-button--small" data-dhcp-pin="${escapeHtml(row.mac)}" data-explain-hint="Pin this device so its number never changes.">Claim</button>` : ''}<button type="button" class="ui-icon-button ui-icon-button--large ui-icon-button--square ui-icon-button--ghost dhcp-chevron" data-dhcp-device="${escapeHtml(row.mac)}" aria-label="Device details" data-explain-hint="Details, change its number, or unpin it." data-explain-hint-align="end">›</button></div>`;
    }
    function openDhcpDevice(mac) {
      const binding = identityState.binding, row = identityState.roster.find(item => item.mac === mac);
      const modal = binding?.root.querySelector('[data-dhcp-device-modal]'), body = binding?.root.querySelector('[data-dhcp-device-body]');
      if (!identityCurrent(binding) || !row || !modal || !body) return;
      const reservation = identityReservation(row), hostname = row.hostname || row.observed_lease?.hostname || (row.dns_names || [])[0] || 'Unknown device';
      body.innerHTML = `<h2>${dhcpMasked(hostname, 'hostname')}</h2><p>MAC ${dhcpMasked(row.mac, 'mac')}<br><span class="dhcp-sheet-explanation">Its ID tag on your network. This is how your HomeServer recognizes it when it comes back.</span></p><p>Using now ${escapeHtml(identityIp(row, 'observed_lease'))}<br><span class="dhcp-sheet-explanation">The ticket it holds right now.</span></p><p>Saved for it ${reservation ? escapeHtml(reservation.ip) : '—'}<br><span class="dhcp-sheet-explanation">${reservation ? 'The number kept for this device. It gets this one every time.' : 'Not pinned. Use Claim in the list to keep its number.'}</span></p>${reservation ? `<button type="button" class="ui-button ui-button--secondary ui-button--small" data-dhcp-edit="${escapeHtml(reservation.id)}" data-dhcp-ip="${escapeHtml(reservation.ip)}">Edit</button><button type="button" class="ui-button ui-button--danger ui-button--small" data-dhcp-remove="${escapeHtml(reservation.id)}">Unpin</button><p class="dhcp-sheet-explanation">Edit changes its saved number. Unpin gives the number back, and it takes any free one next time.</p>` : ''}`;
      modal.dataset.mac = mac; modal.classList.add('open'); modal.setAttribute('aria-hidden', 'false'); identitySetControls(binding);
    }
    function closeDhcpDevice() { const modal = identityState.binding?.root?.querySelector('[data-dhcp-device-modal]'); if (modal) { modal.classList.remove('open'); modal.setAttribute('aria-hidden', 'true'); delete modal.dataset.mac; } }
    function renderIdentityRoster(perspective, suppliedBinding = null, preserveReadySlots = false) {
      const binding = suppliedBinding || (identityCurrent() ? identityState.binding : scaffoldRegistry.capture('stats'));
      if (!binding || !scaffoldRegistry.current(binding)) return;
      const targets = binding.root.querySelectorAll(`[data-identity-roster-host][data-identity-perspective="${perspective}"] [data-identity-roster]`);
      targets.forEach(target => {
        if (!scaffoldReadProjectionAllowed(target, preserveReadySlots)) return;
        const cfg = identityPerspective[perspective]; if (!cfg) return;
        if (perspective === 'address') { const ordered=dhcpOrderedRoster(); const pinnedRows=ordered.pinned.map(dhcpDeviceRow).join(''), unpinnedRows=ordered.unpinned.map(dhcpDeviceRow).join(''); const tail=!identityState.ready.roster || !identityState.roster.length ? '' : unpinnedRows ? `<p class="dhcp-group-label">Not pinned yet</p>${unpinnedRows}` : '<p class="dhcp-all-pinned">Every device on your network right now is pinned.</p>'; morphLivePane(target, `<div class="dhcp-rows">${pinnedRows}${tail}${identityState.roster.length ? '' : (identityState.ready.roster ? 'No devices reported.' : 'Reading device identities…')}</div>`); dhcpPaintRangeNote(binding); return; }
        const isDhcpAddress = perspective === 'address';
        const headings = isDhcpAddress ? '<th>MAC</th><th>Observed lease</th><th>Declared reservation</th><th>DNS names</th><th>Status</th><th>Action</th>' : cfg.writable ? `<th>${cfg.lead[0]}</th><th>${cfg.lead[1]}</th><th>Observed lease</th><th>Declared reservation</th><th>DNS names</th><th>${cfg.lead[2]}</th><th>Mismatches</th><th>Action</th>` : `<th>${cfg.lead[0]}</th><th>${cfg.lead[1]}</th><th>${cfg.lead[2]}</th><th>Names</th><th>Note</th><th>Claim state</th><th>Mismatches</th><th></th>`;
        const columns = isDhcpAddress ? 6 : cfg.writable ? 8 : 8; const tableClass = isDhcpAddress ? 'identity-roster dhcp-device-table' : 'identity-roster';
        const html = `<table class="${tableClass}"><thead><tr>${headings}</tr></thead><tbody>${identityState.roster.map(row => identityRosterMarkup(row, perspective)).join('') || `<tr data-scaffold-key="identity-empty-${perspective}"><td colspan="${columns}">${identityState.ready.roster ? 'No devices reported.' : 'Reading device identities…'}</td></tr>`}</tbody></table>`;
        morphLivePane(target, html);
      });
      if (identityCurrent(binding)) identitySetControls(binding, preserveReadySlots);
    }
    function identityWrite(binding, key, route, options, dependencies, accept = () => true) {
      const slot = identityMutationSlot(binding); if (!slot) return Promise.resolve(false);
      let failure = null;
      return scaffoldRegistry.run(binding, `identity-write-${key}`, async ctx => {
        try {
        if (!ctx.current() || !identityCurrent(binding) || !headerState.isAdmin || !dependencies.every(dep => dep === 'dhcp.statistics' ? identityState.dhcpReady.statistics : dep === 'dhcp.pool' ? identityState.dhcpReady.pool : identityState.ready[dep] === true)) return false;
        const response = await fetch(route, { cache: 'no-store', credentials: 'same-origin', signal: ctx.signal, headers: options.body ? {'content-type':'application/json'} : {}, ...options });
        const receipt = await response.json().catch(() => ({}));
        const refusal = identityReadRefusal(receipt);
        if (!response.ok || refusal) throw new Error(refusal || receipt.first_failing_boundary || receipt.firstMissingSignal || receipt.error || `Request failed (${response.status})`);
        if (!ctx.current() || !identityCurrent(binding) || !headerState.isAdmin || !accept(receipt)) return false;
        ctx.ready(slot); return receipt;
        } catch (error) { failure = error; throw error; }
      }, { slots: [slot], retry: false, timeoutMs: 15000, onFailure: ({ current, reason }) => { if (!current() || !identityCurrent(binding)) return; const error = binding.root.querySelector('[data-dhcp-error]'); if (error) { error.hidden = false; error.textContent = failure?.message || reason || 'Network identity write failed'; } } }).then(result => { if (!result && failure) throw failure; return result; });
    }
    function identityAddressAvailable(binding) { return identityHas(binding, ['roster', 'boundary', 'leases', 'reservations']); }
    function nextFreeIp() {
      if (!identityAddressAvailable() || !identityState.ready.dns) return '';
      const used = new Set([...identityState.leases, ...identityState.reservations].map(row => String(row.ip || row['ip-address'] || row.ipAddress || '')));
      const dnsRoot = identityState.dns || {};
      (dnsRoot.devices || []).forEach(device => (device.a_records || device.a || []).forEach(record => used.add(String(typeof record === 'string' ? record : record.address || record.ip || record.target || ''))));
      const boundary = identityState.boundary?.boundary || identityState.boundary || {}; const start = String(boundary.start || boundary.first || boundary.pool_start || ''); const end = String(boundary.end || boundary.last || boundary.pool_end || '');
      const n = ip => ip.split('.').reduce((acc, part) => acc * 256 + Number(part), 0); const dotted = value => [24,16,8,0].map(shift => (value >>> shift) & 255).join('.');
      if (!/^\d+(\.\d+){3}$/.test(start) || !/^\d+(\.\d+){3}$/.test(end)) return '';
      for (let value=n(start); value<=n(end); value++) { const ip=dotted(value); if ((value & 255) > 1 && !used.has(ip)) return ip; } return '';
    }
    function openIdentityClaim(mac) {
      const binding = identityState.binding; if (!identityCurrent(binding) || !identityAddressAvailable(binding)) return;
      const row = identityState.roster.find(item => item.mac === mac); if (!row) return;
      identityState.modalMac = row.mac; const modal = binding.root.querySelector('[data-identity-claim-modal]'); const body = binding.root.querySelector('[data-identity-claim-body]'); if (!modal || !body) return;
      const suggested = nextFreeIp(); const taken = [...new Set([...identityState.leases, ...identityState.reservations].map(item => item.ip || item['ip-address'] || item.ipAddress).filter(Boolean))];
      body.innerHTML = `<p>MAC <code>${escapeHtml(row.mac)}</code> is fixed from this roster row.</p><label>Hostname<input class="ui-input ui-input--medium" data-identity-hostname value="${escapeHtml((row.dns_names || [])[0]?.split('.')[0] || '')}"></label><label>Reserved IP <input class="ui-input ui-input--medium" data-identity-ip value="${escapeHtml(suggested)}" placeholder="${escapeHtml(suggested || 'Staff selects automatically')}"></label><p>Suggested next free: <strong>${escapeHtml(suggested || 'staff decides')}</strong></p><p>Taken: ${escapeHtml(taken.join(', ') || 'none')}</p><p data-identity-claim-result aria-live="polite"></p>`;
      modal.classList.add('open'); modal.setAttribute('aria-hidden','false'); identitySetControls(binding);
    }
    function closeIdentityClaim() { const modal=identityState.binding?.root?.querySelector('[data-identity-claim-modal]'); modal?.classList.remove('open'); modal?.setAttribute('aria-hidden','true'); identityState.modalMac=null; }
    function closeIdentityReservation() { const modal=identityState.binding?.root?.querySelector('[data-identity-reservation-modal]'); modal?.classList.remove('open'); modal?.setAttribute('aria-hidden','true'); identityState.reservation=null; }
    function openIdentityReservation(mode, id, ip) {
      const binding=identityState.binding; if (!identityCurrent(binding) || !identityHas(binding, ['roster','reservations'])) return;
      if (!identityState.reservations.some(row => String(row.id || row.reservation_id || row.reservationId || row.mac) === String(id))) return;
      identityState.reservation={mode,id}; const modal=binding.root.querySelector('[data-identity-reservation-modal]'); const title=binding.root.querySelector('[data-identity-reservation-title]'); const body=binding.root.querySelector('[data-identity-reservation-body]'); const save=binding.root.querySelector('[data-identity-reservation-save]'); if (!modal || !title || !body || !save) return;
      const summary = binding.root.querySelector('[data-dhcp-range-summary]')?.textContent || '';
      const range = identityState.dhcpReady.statistics && identityState.dhcpReady.pool ? summary.match(/^reserved (\.\d+) – (\.\d+)/) : null;
      const rangeText = range ? ` (${range[1]}–${range[2]})` : '';
      title.textContent=mode === 'edit' ? 'Change saved number' : 'Unpin device'; body.innerHTML=mode === 'edit' ? `<p>Pick the number this device always gets. Use one from the reserved range${rangeText}. It switches the next time the device reconnects.</p><label>Saved number <input class="ui-input ui-input--medium" data-identity-reservation-ip value="${escapeHtml(ip || '')}"></label>` : '<p>Unpin this device? It gives its number back, and next time it connects it takes any free number.</p>'; save.textContent=mode === 'edit' ? 'Save' : 'Unpin'; modal.classList.add('open'); modal.setAttribute('aria-hidden','false'); identitySetControls(binding);
    }
    async function saveIdentityReservation() {
      const binding=identityState.binding, reservation=identityState.reservation; if (!reservation || !identityCurrent(binding) || !identityHas(binding,['roster','reservations']) || identityState.writeBusy) return;
      const route='/api/dhcp/reservations/' + encodeURIComponent(reservation.id); const body=reservation.mode === 'edit' ? {ip: binding.root.querySelector('[data-identity-reservation-ip]')?.value.trim()} : undefined; if (reservation.mode === 'edit' && !body.ip) return;
      identityState.writeBusy=true; identitySetControls(binding);
      try { const receipt=await identityWrite(binding,'reservation',route,{method:reservation.mode === 'edit' ? 'PUT' : 'DELETE',body:body === undefined ? undefined : JSON.stringify(body)},['roster','reservations']); if (receipt && identityCurrent(binding)) { showCoronatioToast(reservation.mode === 'edit' ? 'Saved number updated.' : 'Device unpinned.','success'); closeIdentityReservation(); await startIdentityReads(binding,{supersede:true}); } }
      catch (failure) { if (identityCurrent(binding)) showCoronatioToast(failure?.message || 'DHCP request failed','error'); }
      finally { if (identityState.binding === binding) { identityState.writeBusy=false; identitySetControls(binding); } }
    }
    async function saveIdentityClaim() {
      const binding=identityState.binding, mac=identityState.modalMac; if (!identityCurrent(binding) || !identityAddressAvailable(binding) || identityState.writeBusy) return;
      const hostname=binding.root.querySelector('[data-identity-hostname]')?.value.trim(); const ip=binding.root.querySelector('[data-identity-ip]')?.value.trim(); if (!mac || !hostname || !identityState.roster.some(row => row.mac === mac)) return;
      const payload=ip ? {mac,ip,hostname} : {mac,autoIp:true,hostname}; const result=binding.root.querySelector('[data-identity-claim-result]'); if (result) result.textContent='Saving…';
      identityState.writeBusy=true; identitySetControls(binding);
      try { const receipt=await identityWrite(binding,'claim','/api/network/device/claim',{method:'POST',body:JSON.stringify(payload)},['roster','boundary','leases','reservations'],value => ['applied','noop','blocked'].includes(value?.state || value?.data?.state)); if (!receipt || !identityCurrent(binding)) return;
        const state=receipt.state || receipt.data?.state; const boundary=receipt.first_failing_boundary || receipt.data?.first_failing_boundary; const message=(state === 'applied' || state === 'noop') ? (state === 'noop' ? 'Already current.' : 'Applied.') : `${state || 'blocked'}${boundary ? `: ${boundary}` : ''}`; if (result) result.textContent=message;
        if (state === 'applied' || state === 'noop') { showCoronatioToast(state === 'noop' ? 'Device already current.' : 'Device claim applied.','success'); await startIdentityReads(binding,{supersede:true}); } else showCoronatioToast(message,'error');
      } catch (failure) { if (identityCurrent(binding)) { if (result) result.textContent=`blocked: ${failure.message}`; showCoronatioToast(result?.textContent || 'DHCP request failed','error'); } }
      finally { if (identityState.binding === binding) { identityState.writeBusy=false; identitySetControls(binding); } }
    }
    async function pinDhcpLease(mac) {
      const binding=identityState.binding; if (!identityCurrent(binding) || !identityAddressAvailable(binding) || !identityState.roster.some(row => row.mac === mac) || identityState.writeBusy) return;
      identityState.writeBusy=true; identitySetControls(binding);
      try { const receipt=await identityWrite(binding,'pin','/api/dhcp/reservations',{method:'POST',body:JSON.stringify({mac})},['roster','boundary','leases','reservations']); if (receipt && identityCurrent(binding)) { showCoronatioToast('Pinned to the next available reserved address.','success'); await startIdentityReads(binding,{supersede:true}); } }
      catch (failure) { if (identityCurrent(binding)) showCoronatioToast(failure?.message || 'DHCP pin request failed','error'); }
      finally { if (identityState.binding === binding) { identityState.writeBusy=false; identitySetControls(binding); } }
    }
    const dhcpNumber = value => Number.isSafeInteger(value) && value >= 0 ? value : null;
    function dhcpText(root, selector, value) { root.querySelectorAll(selector).forEach(target => { target.textContent=String(value); }); }
    function paintDhcpStatistics(statistics, binding) {
      if (!identityCurrent(binding)) return;
      const reservations=dhcpNumber(statistics.reservations_count), leases=dhcpNumber(statistics.leases_count), hosts=dhcpNumber(statistics.host_count);
      dhcpText(binding.root,'[data-dhcp-homeserver]',typeof statistics.homeserver_ip === 'string' && statistics.homeserver_ip ? statistics.homeserver_ip : '—');
      dhcpText(binding.root,'[data-dhcp-reservations-count]',reservations === null ? '—' : reservations);
      dhcpText(binding.root,'[data-dhcp-leases-count]',leases === null ? '—' : leases);
      dhcpText(binding.root,'[data-dhcp-hosts-count]',hosts === null ? '—' : hosts);
      identityState.dhcpReady.statistics=reservations !== null && leases !== null;
      const error=binding.root.querySelector('[data-dhcp-error]'); if (error && !identityState.dhcpReady.statistics) { error.hidden=false; error.textContent='DHCP counts are unavailable; controls remain disabled.'; }
      if (identityState.dhcpReady.statistics) { if (error) error.hidden=true; if (identityState.dhcpBoundary && identityState.dhcpReady.pool) paintDhcpBoundary(identityState.dhcpBoundary,binding); }
      identitySetControls(binding);
    }
    function dhcpIpNumber(ip) { const m=/^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/.exec(String(ip || '').trim()); return m ? m.slice(1).reduce((a,p)=>a*256+Number(p),0) : null; }
    function dhcpPaintRangeNote(binding) {
      const note=binding?.root?.querySelector('[data-dhcp-range-warning]'); if (!note) return;
      const pool=Array.isArray(identityState.dhcpBoundary) ? identityState.dhcpBoundary[0] : null; const start=dhcpIpNumber(pool?.start), end=dhcpIpNumber(pool?.end);
      if (start === null || end === null || !identityState.ready.roster) { note.hidden=true; note.textContent=''; return; }
      const outside=identityState.roster.map(row => dhcpIpNumber(identityReservation(row)?.ip)).filter(ip => ip !== null && (ip < start || ip > end)).length;
      note.hidden=outside === 0;
      note.textContent=outside === 0 ? '' : outside === 1 ? "1 pinned device uses a number outside the reserved block. That's fine: it still keeps its number." : `${outside} pinned devices use numbers outside the reserved block. That's fine: they still keep their numbers.`;
    }
    function dhcpOrderedRoster() {
      const keyed=identityState.roster.map(row => { const reservation=identityReservation(row); return { row, pinned: !!reservation, ip: dhcpIpNumber(reservation?.ip || identityIp(row, 'observed_lease')) }; });
      const byIp=(a,b)=>(a.ip ?? Infinity)-(b.ip ?? Infinity);
      return { pinned: keyed.filter(item => item.pinned).sort(byIp).map(item => item.row), unpinned: keyed.filter(item => !item.pinned).sort(byIp).map(item => item.row) };
    }
    function paintDhcpBoundary(boundary, binding) {
      if (!identityCurrent(binding)) return;
      const statistics=identityState.statistics || {}; const reservations=dhcpNumber(statistics.reservations_count), leases=dhcpNumber(statistics.leases_count), configured=dhcpNumber(statistics.reservations_total), leasesTotal=dhcpNumber(statistics.leases_total);
      if (reservations === null || leases === null || configured === null) { identityState.dhcpReady.pool=false; identitySetControls(binding); return; }
      const minValue=reservations; const maxValue=Math.max(reservations, configured, 249-leases);
      const value=Math.max(reservations,configured); identityState.dhcpBoundary=boundary; identityState.dhcpBoundaryCommitted=value; identityState.dhcpBoundaryChoice=null;
      dhcpText(binding.root,'[data-dhcp-range-configured]',`Configured range: ${configured}`);
      dhcpPaintRangeNote(binding);
      const pool=Array.isArray(boundary) ? boundary[0] : null;
      const n=ip => String(ip || '').split('.').reduce((a,p)=>a*256+Number(p),0);
      if (pool && /^\d+(\.\d+){3}$/.test(pool.start || '') && /^\d+(\.\d+){3}$/.test(pool.end || '')) {
        const end=n(pool.end), start=n(pool.start), short=x=>'.'+(x%256);
        const poolText=leasesTotal === null ? '' : leasesTotal === 0 ? ' · lease pool empty' : ` · lease pool ${short(end+1)} – ${short(end+leasesTotal)}`;
        dhcpText(binding.root,'[data-dhcp-range-summary]',`reserved ${short(start)} – ${short(end)}${poolText}`);
      }
      dhcpText(binding.root,'[data-dhcp-boundary-min]',minValue); dhcpText(binding.root,'[data-dhcp-boundary-max]',maxValue); dhcpText(binding.root,'[data-dhcp-boundary-value]',value);
      binding.root.querySelectorAll('[data-dhcp-boundary]').forEach(slider => { slider.min=String(minValue); slider.max=String(maxValue); slider.value=String(value); });
      identitySetControls(binding);
    }
    function dhcpRead(binding, key, route, slotName, validate, apply, options = {}) {
      const slot=binding.root.querySelector(`[data-scaffold-slot="${slotName}"]`); if (!slot) return Promise.resolve(false);
      return scaffoldRegistry.run(binding,key,async ctx => {
        if (!ctx.current() || !identityCurrent(binding)) return false;
        if (key === 'dhcp-statistics') identityState.dhcpReady.statistics=false; else identityState.dhcpReady.pool=false;
        identitySetControls(binding, true);
        const body=await ctx.fetchJson(route); if (!ctx.current() || !identityCurrent(binding)) return false;
        const value=validate(body); if (!ctx.current() || !identityCurrent(binding)) return false;
        apply(value); if (!ctx.current() || !identityCurrent(binding)) return false;
        ctx.ready(slot); return true;
      },{slots:[slot],supersede:options.supersede === true,onFailure:({current,reason})=>{if(!current()||!identityCurrent(binding))return;if(key==='dhcp-statistics')identityState.dhcpReady.statistics=false;else identityState.dhcpReady.pool=false;identitySetControls(binding,true);const error=binding.root.querySelector('[data-dhcp-error]');if(error){error.hidden=false;error.textContent=`DHCP settings unavailable: ${reason || 'Read failed'}`;}}});
    }
    function hydrateDhcpBoundary(options = {}) {
      const binding=options.binding || scaffoldRegistry.capture('dhcp'); if (!binding || !identityAdopt(binding)) return Promise.resolve(false);
      identityState.dhcpBoundaryChoice=null; identitySetControls(binding);
      const stats=dhcpRead(binding,'dhcp-statistics','/api/dhcp/statistics','dhcp-statistics',body=>{if(!body||typeof body!=='object'||Array.isArray(body))throw new Error('DHCP statistics are unavailable');if(!['homeserver_ip','reservations_count','leases_count','host_count'].some(key=>Object.prototype.hasOwnProperty.call(body,key)))throw new Error('DHCP statistics fields are unavailable');return {homeserver_ip:typeof body.homeserver_ip==='string'?body.homeserver_ip:null,reservations_count:dhcpNumber(body.reservations_count),reservations_total:dhcpNumber(body.reservations_total),leases_count:dhcpNumber(body.leases_count),leases_total:dhcpNumber(body.leases_total),host_count:dhcpNumber(body.host_count)};},value=>{identityState.statistics=value;paintDhcpStatistics(value,binding);},{supersede:options.supersede});
      const pool=dhcpRead(binding,'dhcp-pool-boundary','/api/dhcp/pool-boundary','dhcp-pool-boundary',body=>{
        // The Coronatio proxy maps this local URL to the Caduceus boundary door.
        const shared = body?.schema === caduceusStaffReceiptSchema;
        if (shared && !caduceusReceiptMatchesPath(body, '/api/v1/network/dhcp/boundary')) throw new Error('DHCP pool boundary is unavailable');
        const rows = shared ? body.result : body;
        if(!Array.isArray(rows)||!rows.length||!rows[0]?.start||!rows[0]?.end||!rows[0]?.subnet)throw new Error(body?.error || body?.firstMissingSignal || 'DHCP pool boundary is unavailable');
        return rows;
      },value=>{identityState.dhcpBoundary=value;identityState.dhcpReady.pool=true;if(identityState.dhcpReady.statistics)paintDhcpBoundary(value,binding);else identitySetControls(binding);},{supersede:options.supersede});
      return Promise.all([stats,pool]);
    }
    function hydrateDhcp(options = {}) { const binding=scaffoldRegistry.capture('dhcp'); if (!binding || !identityAdopt(binding)) return Promise.resolve(false); return Promise.all([startIdentityReads(binding,options),hydrateDhcpBoundary(options)]); }
    function hydrateIdentity(options = {}) { const guest=viewportFamilyAdmitted('dhcp')?'dhcp':viewportFamilyAdmitted('unbound')?'unbound':viewportFamilyAdmitted('devices')?'devices':null;const binding=guest && scaffoldRegistry.capture(guest);if(!binding||!identityAdopt(binding))return Promise.resolve(false);return startIdentityReads(binding,options); }
    document.addEventListener('change', event => { const anonymize=event.target.closest?.('[data-dhcp-anonymize]'); if(anonymize&&identityCurrent()&&identityState.binding.root.contains(anonymize)){identityState.anonymized=anonymize.checked;renderIdentityRoster('address',identityState.binding);const mac=identityState.binding.root.querySelector('[data-dhcp-device-modal].open')?.dataset.mac;if(mac)openDhcpDevice(mac);} },true);
    document.addEventListener('input', event => { const binding=identityState.binding;const slider=event.target.closest?.('[data-dhcp-boundary]');if(slider&&!slider.disabled&&identityCurrent(binding)&&binding.root.contains(slider)&&identityState.dhcpReady.statistics&&identityState.dhcpReady.pool&&!identityState.writeBusy){identityState.dhcpBoundaryChoice=dhcpNumber(Number(slider.value));dhcpText(binding.root,'[data-dhcp-boundary-value]',slider.value);identitySetControls(binding);} },true);
    document.addEventListener('click', async event => {
      const binding=identityState.binding; const target=event.target instanceof Element?event.target:null; if(!target)return;
      const wake=target.closest('[data-identity-wake]');
      if (wake) {
        const statsBinding = scaffoldRegistry.capture('stats');
        const mac = wake.dataset.mac || '', ip = wake.dataset.ip || '';
        if (!statsAuthorizedBinding(statsBinding) || !statsBinding.root.contains(wake) || wake.disabled || identityWakeInFlight.has(mac)) return;
        const result = wake.parentElement?.querySelector('[data-identity-wake-result]');
        identityWakeInFlight.add(mac); wake.disabled = true;
        if (result) { result.textContent = ''; delete result.dataset.wakeSignal; }
        try {
          const response = await fetch('/api/wakeonlan/wake', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ mac, ip }) });
          const body = await response.json().catch(() => ({}));
          if (result && wake.isConnected && statsAuthorizedBinding(statsBinding)) { result.textContent = response.ok ? 'Sent' : 'Not sent'; if (!response.ok) result.dataset.wakeSignal = body.firstMissingSignal || ''; }
        } catch (_) {
          if (result && wake.isConnected && statsAuthorizedBinding(statsBinding)) { result.textContent = 'Not sent'; result.dataset.wakeSignal = ''; }
        } finally {
          identityWakeInFlight.delete(mac);
          if (statsAuthorizedBinding(statsBinding)) statsBinding.root.querySelectorAll('[data-identity-wake]').forEach(button => { if (button.dataset.mac === mac) button.disabled = false; });
        }
        return;
      }
      const saveBoundary=target.closest('[data-dhcp-boundary-save]');
      if(saveBoundary){if(!binding?.root.contains(saveBoundary)||!identityCurrent(binding)||saveBoundary.disabled||!identityState.dhcpReady.statistics||!identityState.dhcpReady.pool||identityState.writeBusy)return;const slider=binding.root.querySelector('[data-dhcp-boundary]');if(!slider||identityState.dhcpBoundaryChoice===null||Number(slider.value)!==identityState.dhcpBoundaryChoice)return;const chosen=identityState.dhcpBoundaryChoice;identityState.dhcpBoundaryChoice=null;identityState.writeBusy=true;identitySetControls(binding);try{const receipt=await identityWrite(binding,'pool-boundary-save','/api/dhcp/pool-boundary',{method:'POST',body:JSON.stringify({max_reservations:chosen})},['dhcp.statistics','dhcp.pool'],value=>value?.success!==false&&value?.ok!==false);if(receipt&&identityCurrent(binding)){await hydrateDhcpBoundary({supersede:true,binding});showCoronatioToast('Reserved-address boundary applied.','success');}}catch(failure){if(identityCurrent(binding)){slider.value=String(identityState.dhcpBoundaryCommitted ?? '');dhcpText(binding.root,'[data-dhcp-boundary-value]',identityState.dhcpBoundaryCommitted ?? '—');showCoronatioToast(failure?.message||'DHCP boundary request failed','error');}}finally{if(identityState.binding===binding){identityState.writeBusy=false;identitySetControls(binding);}}return;}
      const pin=target.closest('[data-dhcp-pin]');if(pin){if(binding?.root.contains(pin)&&!pin.disabled)return pinDhcpLease(pin.dataset.dhcpPin);return;}
      const claim=target.closest('[data-identity-claim]');if(claim){if(binding?.root.contains(claim)&&!claim.disabled)return openIdentityClaim(claim.dataset.identityClaim);return;}
      const device=target.closest('[data-dhcp-device]'); if(device){if(binding?.root.contains(device))openDhcpDevice(device.dataset.dhcpDevice);return;}
      if(target.closest('[data-dhcp-device-close]'))return closeDhcpDevice();
      const edit=target.closest('[data-dhcp-edit]');if(edit){if(binding?.root.contains(edit)&&!edit.disabled){closeDhcpDevice();return openIdentityReservation('edit',edit.dataset.dhcpEdit,edit.dataset.dhcpIp);}return;}
      const remove=target.closest('[data-dhcp-remove]');if(remove){if(binding?.root.contains(remove)&&!remove.disabled){closeDhcpDevice();return openIdentityReservation('remove',remove.dataset.dhcpRemove);}return;}
      if(target.closest('[data-identity-claim-cancel]'))return closeIdentityClaim();if(target.closest('[data-identity-reservation-cancel]'))return closeIdentityReservation();
      if(target.closest('[data-identity-claim-save]'))return saveIdentityClaim();if(target.closest('[data-identity-reservation-save]'))return saveIdentityReservation();
      const refresh=target.closest('[data-dhcp-refresh]');if(refresh){if(binding?.root.contains(refresh)&&identityCurrent(binding)&&!refresh.disabled)return hydrateDhcp({supersede:true});}
    },true);
    window.addEventListener('coronatio:privileged-state-retired', () => {
      window.scaffoldRegistry?.retire('dhcp','Admin role retired');
      identityState.roster=[];identityState.boundary={};identityState.dhcpBoundary={};identityState.dhcpBoundaryCommitted=null;identityState.dhcpBoundaryChoice=null;identityState.leases=[];identityState.reservations=[];identityState.dns={};identityState.notes={};identityState.statistics=null;identityState.ready={roster:false,boundary:false,leases:false,reservations:false,dns:false};identityState.dhcpReady={statistics:false,pool:false};identityState.binding=null;identityState.modalMac=null;identityState.reservation=null;identityState.writeBusy=false;
      document.querySelectorAll('[data-pane-panel="dhcp"] [data-identity-roster]').forEach(node=>node.replaceChildren());
      document.querySelectorAll('[data-pane-panel="dhcp"] [data-dhcp-homeserver], [data-pane-panel="dhcp"] [data-dhcp-reservations-count], [data-pane-panel="dhcp"] [data-dhcp-hosts-count], [data-pane-panel="dhcp"] [data-dhcp-leases-count], [data-pane-panel="dhcp"] [data-dhcp-boundary-min], [data-pane-panel="dhcp"] [data-dhcp-boundary-max], [data-pane-panel="dhcp"] [data-dhcp-boundary-value]').forEach(node=>node.textContent='—');
      document.querySelectorAll('[data-pane-panel="dhcp"] [data-dhcp-boundary]').forEach(node=>{node.disabled=true;});
      document.querySelectorAll('[data-pane-panel="dhcp"] [data-dhcp-loading]').forEach(node=>{node.hidden=true;});
      document.querySelectorAll('[data-pane-panel="dhcp"] [data-dhcp-device-modal], [data-pane-panel="dhcp"] [data-identity-claim-modal], [data-pane-panel="dhcp"] [data-identity-reservation-modal]').forEach(node=>{node.classList.remove('open');node.setAttribute('aria-hidden','true');});
      document.querySelectorAll('[data-pane-panel="dhcp"] [data-dhcp-device-body]').forEach(node=>node.replaceChildren());
    });
"####
}