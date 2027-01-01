document.currentScript.coronatioFactories.unbound = function ({ identityState }, { receiptSignal }) {
    const dnsArray = value => Array.isArray(value) ? value : [];
    function dnsIpKey(value) { const match = /^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/.exec(String(value ?? '').trim()); return match ? match.slice(1).reduce((sum, octet) => sum * 256 + Number(octet), 0) : null; }
    function dnsCompareAddress(a, b) { const left = dnsIpKey(a), right = dnsIpKey(b); if (left !== null && right !== null) return left - right; if (left !== null) return -1; if (right !== null) return 1; const blankA = a === '—' || !a, blankB = b === '—' || !b; if (blankA !== blankB) return blankA ? 1 : -1; return String(a ?? '').localeCompare(String(b ?? '')); }
    function dnsRefusal(value) {
      if (!value || value.ok !== false) return null;
      return receiptSignal(value) || value.first_failing_boundary || value.error || 'dns-caduceus-refused';
    }
    function dnsRequireAccepted(value) {
      const refusal = dnsRefusal(value);
      if (refusal) throw new Error(refusal);
      if (value?.ok !== true) throw new Error('dns-mutation-receipt-missing-success');
      return value;
    }
    function dnsProvenanceHas(value, wanted) { const values = Array.isArray(value) ? value : [value]; return values.some(item => String(item || '').toLowerCase() === wanted); }
    function dnsReversePtr(address) { const parts = String(address || '').split('.'); return parts.length === 4 && parts.every(part => /^\d{1,3}$/.test(part)) ? `${parts.reverse().join('.')}.in-addr.arpa` : ''; }
    function dnsNameRows() {
      const rows = new Map();
      const add = (row, source) => {
        const name = String(row?.name ?? '').trim();
        if (!name) return;
        const address = String(row?.address || '—');
        const key = `${name.toLowerCase()}\u0000${address.toLowerCase()}`;
        const existing = rows.get(key);
        if (existing) { if (!existing.mac && row.mac) existing.mac = row.mac; if (!existing.ptr && row.ptr) existing.ptr = row.ptr; if (!existing.where && row.where) existing.where = row.where; existing.owned ||= row.owned === true; existing.adoptable ||= row.adoptable === true; if (source === 'dns-owned-pair' && row.removable === true) { existing.provenance = row.provenance; existing.removable = true; if (row.ptr) existing.ptr = row.ptr; if (row.mac) existing.mac = row.mac; } return; }
        const provenance = row?.provenance ?? (source === 'alias' ? 'alias (read-only)' : source === 'roster' ? 'device projection' : 'observed');
        rows.set(key, { name, address, ptr: row?.ptr || '', mac: row?.mac || '', where: row?.where || '', owned: row?.owned === true || dnsProvenanceHas(provenance, 'owned'), adoptable: row?.adoptable === true, provenance, removable: source === 'dns-owned-pair' && row?.removable === true });
      };
      const root = identityState.dns;
      dnsArray(root?.devices).forEach(device => {
        const name = device?.name;
        dnsArray(device?.a_records).forEach(record => {
          const address = record?.address;
          if (!address) return;
          const expectedPtr = dnsReversePtr(address).toLowerCase();
          const ptrRecord = dnsArray(device?.ptr_records).find(item => String(item?.name || '').toLowerCase().replace(/\.$/, '') === expectedPtr);
          const aOwned = dnsProvenanceHas(record?.provenance, 'owned');
          const ptrOwned = Boolean(ptrRecord) && dnsProvenanceHas(ptrRecord?.provenance, 'owned');
          const provenance = record?.provenance ?? 'observed';
          add({ name, address, ptr: ptrRecord?.name || '', where: record?.where, owned: aOwned, adoptable: device?.adoptable === true, provenance: aOwned && ptrOwned ? 'owned A/PTR pair' : provenance, removable: aOwned && ptrOwned && Boolean(dnsNormalizeBareLabel(name).label) }, aOwned && ptrOwned ? 'dns-owned-pair' : 'dns-device');
        });
      });
      dnsArray(root?.aliases).forEach(row => add({ ...row, address: row?.target }, 'alias'));
      const dnsNameKey = value => String(value ?? '').trim().replace(/\.$/, '').toLowerCase();
      const dnsNames = new Set([...rows.values()].map(row => dnsNameKey(row.name)).filter(Boolean));
      dnsArray(identityState?.roster).forEach(device => dnsArray(device?.dns_names).forEach(name => {
        const address = device?.declared_reservation?.ip || device?.observed_lease?.ip || '—';
        if (address === '—' && dnsNames.has(dnsNameKey(name))) return;
        add({ name, address, mac: device?.mac || '' }, 'roster');
      }));
      return [...rows.values()].sort((a, b) => dnsCompareAddress(a.address, b.address) || a.name.localeCompare(b.name));
    }
    function dnsNormalizeBareLabel(value) { const label = String(value ?? '').trim().toLowerCase().replace(/\.$/, '').replace(/\.home\.arpa$/, '');
        if (!label) return { label: '', error: 'Enter a hostname.' };
        if (label.includes('.')) return { label: '', error: 'Use a single hostname label; additional dots are not allowed.' };
        if (label.length > 63) return { label: '', error: 'Hostname must be 63 characters or fewer.' };
        if (label.match(/^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/)?.[0] !== label) return { label: '', error: /^[a-z0-9]/.test(label) && /[a-z0-9]$/.test(label) ? 'Hostname may contain only letters, numbers, and hyphens.' : 'Hostname must start and end with a letter or number; hyphens are allowed only inside the label.' };
        return { label, error: '' };
        }
    return {
      dnsArray, dnsCompareAddress, dnsNameRows, dnsNormalizeBareLabel, dnsRefusal, dnsRequireAccepted,
    };
};
