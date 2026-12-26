document.currentScript.coronatioFactories.dhcp = function ({
  headerState, networkRosterPrivacy, networkRosterValue, scaffoldReadProjectionAllowed,
  scaffoldRegistry, showCoronatioToast, viewportFamilyAdmitted,
}, renderDeviceTiles) {
    // One active binding owns this bounded last-good projection; reads stay independent.
    const identityState = { roster: [], boundary: {}, leases: [], reservations: [], dns: {}, notes: {}, binding: null, ready: { roster: false, boundary: false, leases: false, reservations: false, dns: false }, writeBusy: false,
      get anonymized() { return networkRosterPrivacy.anonymized; },
      set anonymized(value) { networkRosterPrivacy.anonymized = value; },
    };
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
    }
    function identityMarkRetired(binding) {
      if (identityState.binding !== binding) return;
      Object.keys(identityState.ready).forEach(key => { identityState.ready[key] = false; });
      const root = binding.root; if (!(root instanceof Element) || !root.isConnected) return;
      identitySetControls(binding);
    }
    function identityAdopt(binding) {
      if (!binding || !headerState.isAdmin || binding.guest !== 'devices') return false;
      if (identityState.binding === binding) return identityCurrent(binding);
      const previous=identityState.binding; if(previous&&previous!==binding)window.scaffoldRegistry?.retire(previous,'Identity binding replaced');
      identityState.binding = binding;
      Object.keys(identityState.ready).forEach(key => { identityState.ready[key] = false; });
      identityState.writeBusy = false;
      window.scaffoldRegistry.onRetire(binding, () => identityMarkRetired(binding));
      return identityCurrent(binding);
    }
    window.addEventListener('coronatio:native-pane-reset', event => {
      const detail = event.detail || {}, pane = detail.pane, binding = identityState.binding;
      if (detail.id !== 'devices' || !(pane instanceof Element) || !pane.isConnected || document.querySelector(`[data-pane-panel="${detail.id}"]`) !== pane) return;
      if (!binding || binding.guest !== detail.id || window.scaffoldRegistry?.current(binding)) return;
      identityState.roster = []; identityState.boundary = {};
      identityState.leases = []; identityState.reservations = []; identityState.dns = {}; identityState.notes = {};
      identityState.anonymized = false; identityState.writeBusy = false;
      pane.querySelector('[data-devices-anonymize]')?.setAttribute('aria-pressed', 'false');
      Object.keys(identityState.ready).forEach(key => { identityState.ready[key] = false; });
      identityState.binding = null;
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
    function dhcpMasked(value, kind) { return networkRosterValue(value, kind, identityState.anonymized); }
    function identityReservation(row) { const reservation = row?.declared_reservation; if (!reservation || typeof reservation !== 'object') return null; const id = reservation.id || reservation.reservationId || reservation.reservation_id || row.reservation_id || row.reservationId || row.mac; return id ? { id: String(id), ip: reservation.ip || reservation['ip-address'] || reservation.ipAddress || '' } : null; }
    function identityWrite(binding, key, route, options, dependencies, accept = () => true) {
      const slot = identityMutationSlot(binding); if (!slot) return Promise.resolve(false);
      let failure = null;
      return scaffoldRegistry.run(binding, `identity-write-${key}`, async ctx => {
        try {
        if (!ctx.current() || !identityCurrent(binding) || !headerState.isAdmin || !dependencies.every(dep => identityState.ready[dep] === true)) return false;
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
    function dhcpIpNumber(ip) { const m=/^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/.exec(String(ip || '').trim()); return m ? m.slice(1).reduce((a,p)=>a*256+Number(p),0) : null; }
    function hydrateIdentity(options = {}) { const guest=viewportFamilyAdmitted('devices')?'devices':null;const binding=guest && scaffoldRegistry.capture(guest);if(!binding||!identityAdopt(binding))return Promise.resolve(false);return startIdentityReads(binding,options); }
    document.addEventListener('input', event => {
      const slider = event.target.closest?.('#devices-numbers [data-dhcp-boundary]'), form = slider?.form;
      if (!form || slider.disabled) return;
      // Kit Slider has no name; mirror only the draft into the named form field.
      form.elements.max_reservations.value = slider.value;
      form.querySelector('[data-dhcp-boundary-value]').textContent = slider.value;
      const changed = slider.value !== slider.defaultValue;
      form.querySelector('[data-dhcp-boundary-save]').disabled = !changed;
      const overview = form.parentElement.querySelector('[data-network-overview]'); if (!overview) return;
      const first = Number(overview.dataset.reservedStart);
      const reservedEnd = changed ? first + slider.valueAsNumber - 1 : Number(overview.dataset.reservedEnd);
      const leaseEnd = Math.max(reservedEnd, Number(overview.dataset.leaseEnd));
      for (const [id, start, end] of [['reserved', first, reservedEnd], ['lease', reservedEnd + 1, leaseEnd], ['spare', leaseEnd + 1, 254]]) {
        const band = overview.querySelector(`[data-scale-band="${id}"]`), range = overview.querySelector(`[data-network-range="${id}"]`);
        if (!band || !range) continue;
        const count = Math.max(0, end - start + 1);
        band.style.display = count ? '' : 'none';
        range.parentElement.hidden = count === 0;
        band.style.setProperty('--scale-first', start); band.style.setProperty('--scale-last', end);
        const inside = band.querySelector('.ui-scale-strip__inside');
        if (inside) inside.textContent = `${Math.round(count * 100 / 254)}%`;
        range.textContent = count === 1 ? `.${start}` : `.${start} – .${end}`;
        overview.querySelector(`[data-network-caption="${id}"]`).textContent = `${count} ${count === 1 ? 'number' : 'numbers'}`;
      }
    });
    document.addEventListener('click', async event => {
      const binding=identityState.binding; const target=event.target instanceof Element?event.target:null; if(!target)return;
      const pin=target.closest('[data-dhcp-pin]');if(pin){if(binding?.root.contains(pin)&&!pin.disabled)return pinDhcpLease(pin.dataset.dhcpPin);return;}
    },true);
    window.addEventListener('coronatio:privileged-state-retired', () => {
      identityState.roster=[];identityState.boundary={};identityState.leases=[];identityState.reservations=[];identityState.dns={};identityState.notes={};identityState.ready={roster:false,boundary:false,leases:false,reservations:false,dns:false};identityState.binding=null;identityState.writeBusy=false;
    });
    return {
      dhcpIpNumber, dhcpMasked, identityAddressAvailable, identityAdopt, identityCurrent,
      identityHas, identityMutationSlot, identityReservation, identitySetControls,
      identityState, identityWrite, startIdentityReads,
    };
};
