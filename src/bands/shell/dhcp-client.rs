fn shell_dhcp_client() -> &'static str {
    r####"    // One active binding owns this bounded last-good projection; reads stay independent.
    const identityState = { roster: [], boundary: {}, dhcpBoundary: {}, dhcpBoundaryCommitted: null, dhcpBoundaryChoice: null, leases: [], reservations: [], dns: {}, notes: {}, anonymized: false, binding: null, ready: { roster: false, boundary: false, leases: false, reservations: false, dns: false }, dhcpReady: { statistics: false, pool: false }, statistics: null, writeBusy: false };
    const identityWakeInFlight = new Set();
    const identityPerspective = Object.freeze({
      liveness: Object.freeze({ lead: ['MAC', 'Last activity', 'Observed IP'], emphasis: 'liveness' }),
    });
    const identityText = value => String(value ?? '—');
    const identityRows = payload => { let value = payload; for (let depth = 0; depth < 5; depth += 1) { if (Array.isArray(value)) return value; if (!value || typeof value !== 'object') return []; for (const key of ['devices', 'roster', 'leases', 'reservations', 'items']) if (Array.isArray(value[key])) return value[key]; value = value.payload?.result || value.payload || value.result || value.data?.result || value.data || value.receipt; } return []; };
    function identityReadRefusal(value, depth = 0) { if (!value || typeof value !== 'object' || depth > 5) return null; const signal = value.firstMissingSignal && value.firstMissingSignal !== 'none' ? value.firstMissingSignal : null; if (value.ok === false || value.success === false || signal) return signal || value.first_failing_boundary || value.error || value.first_missing_signal || 'network-identity-read-refused'; for (const key of ['payload', 'result', 'data', 'receipt', 'readback']) { const refusal = identityReadRefusal(value[key], depth + 1); if (refusal) return refusal; } return null; }
    function identityResult(body) { const refusal = identityReadRefusal(body); if (refusal) throw new Error(refusal); if (!body || typeof body !== 'object') throw new Error('Network identity response is incomplete'); return body; }
    function identityArray(body) { const result = identityResult(body); if (!Array.isArray(result)) throw new Error('Network identity array is unavailable'); return result; }
    function identityJson(route, options = {}) { return fetch(route, { cache: 'no-store', headers: options.body ? {'content-type':'application/json'} : {}, ...options }).then(async response => { const body = await response.json().catch(() => ({})); if (!response.ok) throw new Error(body.first_failing_boundary || body.firstMissingSignal || body.error || `Request failed (${response.status})`); return body; }); }
    function identityCurrent(binding = identityState.binding) { return Boolean(binding && identityState.binding === binding && headerState.isAdmin && binding.guest === 'devices' && window.scaffoldRegistry?.current(binding)); }
    function identityHas(binding, keys) { return identityCurrent(binding) && keys.every(key => identityState.ready[key] === true); }
    function identityMutationSlot(binding) { return binding?.root?.querySelector('[data-scaffold-slot="identity-mutation"]') || binding?.root?.querySelector('[data-scaffold-slot="identity-roster"]') || null; }
    function identitySetControls(binding = identityState.binding, preserveReadySlots = false) {
      const root = binding?.root; if (!(root instanceof Element) || !root.isConnected) return;
      const current = identityCurrent(binding); const addressReady = identityHas(binding, ['roster', 'boundary', 'leases', 'reservations']);
      root.querySelectorAll('[data-dhcp-pin]').forEach(node => { if (scaffoldReadProjectionAllowed(node, preserveReadySlots)) node.disabled = !current || !addressReady || identityState.writeBusy; });
      root.querySelectorAll('[data-edit-note-button]').forEach(node => { if (scaffoldReadProjectionAllowed(node, preserveReadySlots)) node.disabled = !current || !identityState.ready.roster || identityState.writeBusy; });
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
      if (!binding || !headerState.isAdmin || binding.guest !== 'devices') return false;
      if (identityState.binding === binding) return identityCurrent(binding);
      const previous=identityState.binding; if(previous&&previous!==binding)window.scaffoldRegistry?.retire(previous,'Identity binding replaced');
      identityState.binding = binding;
      Object.keys(identityState.ready).forEach(key => { identityState.ready[key] = false; });
      identityState.dhcpReady.statistics = false; identityState.dhcpReady.pool = false; identityState.dhcpBoundaryChoice = null;
      identityState.writeBusy = false;
      window.scaffoldRegistry.onRetire(binding, () => identityMarkRetired(binding));
      return identityCurrent(binding);
    }
    window.addEventListener('coronatio:native-pane-reset', event => {
      const detail = event.detail || {}, pane = detail.pane, binding = identityState.binding;
      if (detail.id !== 'devices' || !(pane instanceof Element) || !pane.isConnected || document.querySelector(`[data-pane-panel="${detail.id}"]`) !== pane) return;
      if (!binding || binding.guest !== detail.id || window.scaffoldRegistry?.current(binding)) return;
      identityState.roster = []; identityState.boundary = {}; identityState.dhcpBoundary = {}; identityState.dhcpBoundaryCommitted = null;
      identityState.leases = []; identityState.reservations = []; identityState.dns = {}; identityState.notes = {};
      identityState.anonymized = false; identityState.writeBusy = false;
      Object.keys(identityState.ready).forEach(key => { identityState.ready[key] = false; });
      identityState.dhcpReady.statistics = false; identityState.dhcpReady.pool = false; identityState.dhcpBoundaryChoice = null; identityState.statistics = null; identityState.binding = null;
    });
    function identityRead(binding, key, route, slotName, validate, apply, options = {}) {
      const slot = binding.root.querySelector(`[data-scaffold-slot="${slotName}"]`); if (!slot) return Promise.resolve(false);
      return scaffoldRegistry.run(binding, `identity-${key}`, async ctx => {
        if (!ctx.current() || !identityCurrent(binding)) return false;
        identityState.ready[key] = false;
        identitySetControls(binding, true);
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
      }, { slots: [slot], supersede: options.supersede === true, onFailure: ({ current, reason }) => { if (!current() || !identityCurrent(binding)) return; identityState.ready[key] = false; identitySetControls(binding, true); const error = binding.root.querySelector('[data-dhcp-error]'); if (error) { error.hidden = false; error.textContent = `Network identity unavailable: ${reason || 'Read failed'}`; } document.dispatchEvent(new CustomEvent('coronatio:network-identity-failed', { detail: { binding, key, reason } })); } });
    }
    function identityRender(binding) {
      if (!identityCurrent(binding)) return;
      if (binding.guest === 'devices') renderDeviceTiles(binding);
      dhcpPaintNetwork(binding);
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
        function identityRosterMarkup(row, perspective) { const cfg = identityPerspective[perspective]; const names = (row.dns_names || []).join(', ') || '—'; const marks = (row.mismatches || []).map(identityText).join(', ') || 'None'; const observed = identityIp(row, 'observed_lease'); const wakeIp = row?.observed_lease?.ip || row?.declared_reservation?.ip || ''; const wake = wakeIp ? `<button type="button" class="ui-button ui-button--secondary ui-button--small" data-admin-only="true" ${headerState.isAdmin ? '' : 'hidden aria-hidden="true"'} data-identity-wake data-mac="${escapeHtml(row.mac)}" data-ip="${escapeHtml(wakeIp)}" ${identityWakeInFlight.has(String(row.mac)) ? 'disabled' : ''}>Wake</button><span data-identity-wake-result aria-live="polite"></span>` : ''; const activity = identityLastActivityView(row, Date.now()); const canonicalMac = canonicalNetworkNoteMac(row.mac), note = canonicalMac ? identityState.notes[canonicalMac] ?? '' : '', pencil = headerState.isAdmin ? `<button type="button" class="edit-note-button" data-edit-note-button data-mac="${escapeHtml(row.mac)}" data-note="${escapeHtml(note)}" title="Edit device note" aria-label="Edit note for ${escapeHtml(row.mac)}"><i class="fas fa-pencil-alt" aria-hidden="true"></i></button>` : ''; return `<tr data-device-mac="${escapeHtml(row.mac)}" data-scaffold-key="identity-row:${escapeHtml(row.mac)}" data-roster-emphasis="${cfg.emphasis}"><td><code>${dhcpMasked(row.mac, 'mac')}</code></td><td title="${identityState.anonymized ? '' : escapeHtml(activity.title)}">${dhcpMasked(activity.text, 'hostname')}</td><td>${dhcpMasked(observed, 'ip')}</td><td>${dhcpMasked(names, 'hostname')}</td><td class="device-note-cell" data-label="Note:"><span class="note-text" data-note-text data-mac="${escapeHtml(row.mac)}">${dhcpMasked(note, 'hostname')}</span>${pencil}</td><td>${escapeHtml(row.claim_state || 'unclaimed')}</td><td>${escapeHtml(marks)}</td><td>${wake}</td></tr>`; }
    function renderIdentityRoster(perspective, suppliedBinding = null, preserveReadySlots = false) {
      const binding = suppliedBinding || (identityCurrent() ? identityState.binding : scaffoldRegistry.capture('stats'));
      if (!binding || !scaffoldRegistry.current(binding)) return;
      const targets = binding.root.querySelectorAll(`[data-identity-roster-host][data-identity-perspective="${perspective}"] [data-identity-roster]`);
      targets.forEach(target => {
        if (!scaffoldReadProjectionAllowed(target, preserveReadySlots)) return;
        const cfg = identityPerspective[perspective]; if (!cfg) return;
        const headings = `<th>${cfg.lead[0]}</th><th>${cfg.lead[1]}</th><th>${cfg.lead[2]}</th><th>Names</th><th>Note</th><th>Claim state</th><th>Mismatches</th><th></th>`;
        const columns = 8; const tableClass = 'identity-roster';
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
      const reservations=dhcpNumber(statistics.reservations_count), leases=dhcpNumber(statistics.leases_count);
      identityState.dhcpReady.statistics=reservations !== null && leases !== null;
      const error=binding.root.querySelector('[data-dhcp-error]'); if (error && !identityState.dhcpReady.statistics) { error.hidden=false; error.textContent='DHCP counts are unavailable; controls remain disabled.'; }
      if (identityState.dhcpReady.statistics) { if (error) error.hidden=true; if (identityState.dhcpBoundary && identityState.dhcpReady.pool) paintDhcpBoundary(identityState.dhcpBoundary,binding); }
      identitySetControls(binding);
    }
    function dhcpIpNumber(ip) { const m=/^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/.exec(String(ip || '').trim()); return m ? m.slice(1).reduce((a,p)=>a*256+Number(p),0) : null; }
    function dhcpPaintNetwork(binding) {
      if (!identityCurrent(binding)) return;
      const root=binding.root, overview=root.querySelector('[data-network-overview]'); if (!overview) return;
      const pool=Array.isArray(identityState.dhcpBoundary) ? identityState.dhcpBoundary[0] : null;
      const match=/^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.0\/24$/.exec(String(pool?.subnet || ''));
      const prefix=match && match.slice(1).every(part => Number(part) <= 255) ? match.slice(1).join('.') : null;
      const unit=ip => { const parts=String(ip || '').split('.'); return prefix && parts.length===4 && parts.slice(0,3).join('.')===prefix && /^\d{1,3}$/.test(parts[3]) && Number(parts[3])<=255 ? Number(parts[3]) : null; };
      const home=unit(identityState.statistics?.homeserver_ip), start=unit(pool?.start), end=unit(pool?.end), leaseCount=dhcpNumber(identityState.statistics?.leases_total);
      if (!prefix || home!==1 || start===null || end===null || leaseCount===null || start<2 || end<start || end+leaseCount>254) { overview.hidden=true; return; }
      const changed=identityState.dhcpBoundaryChoice !== null && identityState.dhcpBoundaryChoice !== identityState.dhcpBoundaryCommitted;
      const reservedEnd=changed ? start+identityState.dhcpBoundaryChoice-1 : end, leaseEnd=end+leaseCount;
      if (reservedEnd<start-1 || reservedEnd>leaseEnd) { overview.hidden=true; return; }
      overview.hidden=false;
      dhcpText(root,'[data-network-summary]',`Your home network: ${pool.subnet}, 254 numbers to hand out.`);
      dhcpText(root,'[data-network-home]',`${identityState.statistics.homeserver_ip} is your HomeServer. Every device asks it for a number and for names, and goes through it to reach the internet.`);
      for (const [id, first, last] of [['home',1,1],['reserved',start,reservedEnd],['lease',reservedEnd+1,leaseEnd],['spare',leaseEnd+1,254]]) {
        const band=root.querySelector(`[data-network-band="${id}"]`), range=root.querySelector(`[data-network-range="${id}"]`), caption=root.querySelector(`[data-network-caption="${id}"]`), inside=root.querySelector(`[data-network-inside="${id}"]`);
        if (!band || !range || !caption || !inside) continue;
        const count=Math.max(0,last-first+1), legend=range.closest('.ui-scale-strip__legend');
        band.hidden=count===0; band.style.display=count===0 ? 'none' : ''; if (legend) legend.hidden=count===0;
        band.style.setProperty('--scale-first',first); band.style.setProperty('--scale-last',last);
        range.textContent=first===last ? `.${first}` : `.${first} – .${last}`;
        caption.textContent=`${count} ${count===1 ? 'number' : 'numbers'}`;
        inside.textContent=id==='reserved'||id==='lease' ? `${Math.round(count*100/254)}%` : '';
      }
      const layer=root.querySelector('[data-network-marks]'), example=root.querySelector('template[data-network-mark-template]')?.content.querySelector('.ui-scale-strip__mark');
      if (!layer || !example) return;
      layer.replaceChildren();
      for (const row of identityState.roster) {
        const ip=identityReservation(row)?.ip, value=unit(ip); if (value===null || value<1 || value>254) continue;
        const mark=example.cloneNode(true), label=`${deviceMasked(deviceFields(row).name,'hostname')}, ${deviceMasked(ip,'ip')}`;
        mark.style.setProperty('--scale-unit',value); mark.setAttribute('aria-label',label); mark.title=label; layer.appendChild(mark);
      }
    }
    function dhcpPaintRangeNote(binding) {
      const note=binding?.root?.querySelector('[data-dhcp-range-warning]'); if (!note) return;
      const pool=Array.isArray(identityState.dhcpBoundary) ? identityState.dhcpBoundary[0] : null; const start=dhcpIpNumber(pool?.start), end=dhcpIpNumber(pool?.end);
      if (start === null || end === null || !identityState.ready.roster) { note.hidden=true; note.textContent=''; return; }
      const outside=identityState.roster.map(row => dhcpIpNumber(identityReservation(row)?.ip)).filter(ip => ip !== null && (ip < start || ip > end)).length;
      note.hidden=outside === 0;
      note.textContent=outside === 0 ? '' : outside === 1 ? "1 pinned device uses a number outside the reserved block. That's fine: it still keeps its number." : `${outside} pinned devices use numbers outside the reserved block. That's fine: they still keep their numbers.`;
    }
    function paintDhcpBoundary(boundary, binding) {
      if (!identityCurrent(binding)) return;
      const statistics=identityState.statistics || {}; const reservations=dhcpNumber(statistics.reservations_count), leases=dhcpNumber(statistics.leases_count), configured=dhcpNumber(statistics.reservations_total), leasesTotal=dhcpNumber(statistics.leases_total);
      if (reservations === null || leases === null || configured === null) { identityState.dhcpReady.pool=false; identitySetControls(binding); return; }
      const minValue=reservations; const maxValue=Math.max(reservations, configured, 249-leases);
      const value=Math.max(reservations,configured); identityState.dhcpBoundary=boundary; identityState.dhcpBoundaryCommitted=value; identityState.dhcpBoundaryChoice=null;
      dhcpText(binding.root,'[data-dhcp-reserved-detail]',`${configured} numbers`);
      dhcpText(binding.root,'[data-dhcp-lease-detail]',leasesTotal === null ? '' : `${leasesTotal} numbers`);
      dhcpPaintRangeNote(binding);
      const pool=Array.isArray(boundary) ? boundary[0] : null;
      const n=ip => String(ip || '').split('.').reduce((a,p)=>a*256+Number(p),0);
      if (pool && /^\d+(\.\d+){3}$/.test(pool.start || '') && /^\d+(\.\d+){3}$/.test(pool.end || '')) {
        const end=n(pool.end), start=n(pool.start), short=x=>'.'+(x%256);
        dhcpText(binding.root,'[data-dhcp-reserved-reading]',`${short(start)} – ${short(end)}`);
        dhcpText(binding.root,'[data-dhcp-lease-reading]',leasesTotal === null ? '—' : leasesTotal === 0 ? 'empty' : `${short(end+1)} – ${short(end+leasesTotal)}`);
      }
      dhcpText(binding.root,'[data-dhcp-boundary-min]',minValue); dhcpText(binding.root,'[data-dhcp-boundary-max]',maxValue); dhcpText(binding.root,'[data-dhcp-boundary-value]',value);
      binding.root.querySelectorAll('[data-dhcp-boundary]').forEach(slider => { slider.min=String(minValue); slider.max=String(maxValue); slider.value=String(value); });
      dhcpPaintNetwork(binding);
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
      const binding=options.binding; if (!binding || !identityAdopt(binding)) return Promise.resolve(false);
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
    function hydrateIdentity(options = {}) { const guest=viewportFamilyAdmitted('devices')?'devices':null;const binding=guest && scaffoldRegistry.capture(guest);if(!binding||!identityAdopt(binding))return Promise.resolve(false);return startIdentityReads(binding,options); }
    document.addEventListener('input', event => { const binding=identityState.binding;const slider=event.target.closest?.('[data-dhcp-boundary]');if(slider&&!slider.disabled&&identityCurrent(binding)&&binding.root.contains(slider)&&identityState.dhcpReady.statistics&&identityState.dhcpReady.pool&&!identityState.writeBusy){identityState.dhcpBoundaryChoice=dhcpNumber(Number(slider.value));dhcpText(binding.root,'[data-dhcp-boundary-value]',slider.value);dhcpPaintNetwork(binding);identitySetControls(binding);} },true);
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
      if(saveBoundary){if(!binding?.root.contains(saveBoundary)||!identityCurrent(binding)||saveBoundary.disabled||!identityState.dhcpReady.statistics||!identityState.dhcpReady.pool||identityState.writeBusy)return;const slider=binding.root.querySelector('[data-dhcp-boundary]');if(!slider||identityState.dhcpBoundaryChoice===null||Number(slider.value)!==identityState.dhcpBoundaryChoice)return;const chosen=identityState.dhcpBoundaryChoice;identityState.dhcpBoundaryChoice=null;identityState.writeBusy=true;identitySetControls(binding);try{const receipt=await identityWrite(binding,'pool-boundary-save','/api/dhcp/pool-boundary',{method:'POST',body:JSON.stringify({max_reservations:chosen})},['dhcp.statistics','dhcp.pool'],value=>value?.success!==false&&value?.ok!==false);if(receipt&&identityCurrent(binding)){await hydrateDhcpBoundary({supersede:true,binding});showCoronatioToast('Reserved-address boundary applied.','success');}}catch(failure){if(identityCurrent(binding)){slider.value=String(identityState.dhcpBoundaryCommitted ?? '');dhcpText(binding.root,'[data-dhcp-boundary-value]',identityState.dhcpBoundaryCommitted ?? '—');dhcpPaintNetwork(binding);showCoronatioToast(failure?.message||'DHCP boundary request failed','error');}}finally{if(identityState.binding===binding){identityState.writeBusy=false;identitySetControls(binding);}}return;}
      const pin=target.closest('[data-dhcp-pin]');if(pin){if(binding?.root.contains(pin)&&!pin.disabled)return pinDhcpLease(pin.dataset.dhcpPin);return;}
    },true);
    window.addEventListener('coronatio:privileged-state-retired', () => {
      identityState.roster=[];identityState.boundary={};identityState.dhcpBoundary={};identityState.dhcpBoundaryCommitted=null;identityState.dhcpBoundaryChoice=null;identityState.leases=[];identityState.reservations=[];identityState.dns={};identityState.notes={};identityState.statistics=null;identityState.ready={roster:false,boundary:false,leases:false,reservations:false,dns:false};identityState.dhcpReady={statistics:false,pool:false};identityState.binding=null;identityState.writeBusy=false;
    });
"####
}
