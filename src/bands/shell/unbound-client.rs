fn shell_unbound_client() -> &'static str {
    r####"    const dnsUiState = { resolver: null, resolverReady: false, mutationBusy: false, binding: null, resolverDirty: new Set() };
    function dnsCurrent(binding = dnsUiState.binding) { return Boolean(binding && dnsUiState.binding === binding && headerState.isAdmin && binding.guest === 'devices' && window.scaffoldRegistry?.current(binding)); }
    const dnsArray = value => Array.isArray(value) ? value : [];
    const dnsAddress = row => row?.address || row?.ip || row?.target || row?.value || row?.declared_reservation?.ip || row?.declared_reservation?.['ip-address'] || row?.observed_lease?.ip || '—';
    const dnsProviders = Object.freeze({ quad9: ['9.9.9.9', '149.112.112.112'], 'cloudflare-family': ['1.1.1.3', '1.0.0.3'], cloudflare: ['1.1.1.1', '1.0.0.1'], google: ['8.8.8.8', '8.8.4.4'] });
    const dnsBlocklistTimeoutMs = 300000;
    const dnsBlocklistPresets = Object.freeze([
      ['StevenBlack unified', 'https://raw.githubusercontent.com/StevenBlack/hosts/master/hosts', 'A long-running community list of ad, tracking and malware sites. Safe default; rarely breaks anything.'],
      ['HaGeZi Multi normal', 'https://raw.githubusercontent.com/hagezi/dns-blocklists/main/wildcard/multi-onlydomains.txt', 'Blocks ads, trackers, telemetry and scam sites. Balanced: broader than StevenBlack without breaking common sites.'],
      ['OISD big', 'https://big.oisd.nl/domainswild2', 'A large combined list built from many other lists. Blocks the most; may occasionally block a site you want.']
    ]);
    function dnsBlocklistLabel(url) { const preset = dnsBlocklistPresets.find(([, presetUrl]) => presetUrl === url); if (preset) return { name: preset[0], detail: preset[2] }; let host = url; try { host = new URL(url).hostname || url; } catch (_) {} return { name: `Custom list (${host})`, detail: 'A list you added by its web address.' }; }
    function dnsIpKey(value) { const match = /^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/.exec(String(value ?? '').trim()); return match ? match.slice(1).reduce((sum, octet) => sum * 256 + Number(octet), 0) : null; }
    function dnsCompareAddress(a, b) { const left = dnsIpKey(a), right = dnsIpKey(b); if (left !== null && right !== null) return left - right; if (left !== null) return -1; if (right !== null) return 1; const blankA = a === '—' || !a, blankB = b === '—' || !b; if (blankA !== blankB) return blankA ? 1 : -1; return String(a ?? '').localeCompare(String(b ?? '')); }
    function dnsEnvelopeNodes(value, depth = 0) { if (!value || typeof value !== 'object' || depth > 6) return []; if (Array.isArray(value)) return value.flatMap(item => dnsEnvelopeNodes(item, depth + 1)); const nodes = [value]; for (const key of ['payload', 'result', 'data', 'receipt', 'readback', 'caduceus']) nodes.push(...dnsEnvelopeNodes(value[key], depth + 1)); return nodes; }
    function dnsFindObject(value, predicate) { return dnsEnvelopeNodes(value).find(node => predicate(node)) || null; }
    function dnsRefusal(value) { for (const node of dnsEnvelopeNodes(value)) { if (node.ok === false || node.success === false) return node.firstMissingSignal || node.first_failing_boundary || node.first_missing_signal || node.error || 'dns-caduceus-refused'; } return null; }
    function dnsRequireAccepted(value) { const refusal = dnsRefusal(value); if (refusal) throw new Error(refusal); if (!dnsFindObject(value, node => node.ok === true || node.success === true || node.accepted === true)) throw new Error('dns-mutation-receipt-missing-success'); return value; }
    function dnsSetState(message) { const binding=dnsUiState.binding; if(!dnsCurrent(binding))return; binding.root.querySelectorAll('[data-dns-state]').forEach(node => { node.textContent=message; }); }
    function dnsSetAdblockState(message) { const binding=dnsUiState.binding; if(!dnsCurrent(binding))return; binding.root.querySelectorAll('[data-dns-adblock-state]').forEach(node => { node.textContent=message; }); }
    function dnsSetResolverControls(preserveReadySlots = false) { const status=dnsUiState.resolver,binding=dnsUiState.binding,root=binding?.root;
        if(!root)return;
        root.querySelectorAll('[data-dns-resolver-control], [data-dns-upstream-save], [data-dns-upstream-cancel]').forEach(node=>{if(!scaffoldReadProjectionAllowed(node,preserveReadySlots&&!node.matches('[data-dns-upstream-save], [data-dns-upstream-cancel]')))return;let available=dnsCurrent(binding)&&dnsUiState.resolverReady;
          if(node.matches('[data-dns-adblock]'))available=available&&typeof status?.adblockEnabled==='boolean';
          else if(node.matches('[data-dns-blocklist-source-remove], [data-dns-blocklist-preset], [data-dns-blocklist-url], [data-dns-blocklist-add]'))available=available&&Array.isArray(status?.blocklistSources);
          else if(node.matches('[data-dns-dot], [data-dns-upstream-provider], [data-dns-upstream-custom-toggle], [data-dns-upstream-custom-addresses], [data-dns-upstream-save]'))available=available&&Array.isArray(status?.upstreams)&&typeof status?.dnsOverTls==='boolean';
          if(node.matches('[data-dns-upstream-save], [data-dns-upstream-cancel]'))available=available&&dnsUiState.resolverDirty.has('upstreams');
          node.disabled=!available||dnsUiState.mutationBusy;
          });
        }
    function dnsSetMutationBusy(busy) { const binding=dnsUiState.binding;if(!dnsCurrent(binding))return;dnsUiState.mutationBusy=Boolean(busy);dnsSetResolverControls(); }
    function dnsProvenanceHas(value, wanted) { const values = Array.isArray(value) ? value : [value]; return values.some(item => String(item || '').toLowerCase() === wanted); }
    function dnsReversePtr(address) { const parts = String(address || '').split('.'); return parts.length === 4 && parts.every(part => /^\d{1,3}$/.test(part)) ? `${parts.reverse().join('.')}.in-addr.arpa` : ''; }
    function dnsReadRoot(value) { return dnsFindObject(value, node => Array.isArray(node.devices)) || {}; }
    function dnsNameRows() {
      const rows = new Map();
      const add = (row, source) => {
        const name = String(row?.name || row?.hostname || row?.alias || '').trim();
        if (!name) return;
        const address = String(row?.address || row?.ip || row?.target || row?.cname || '—');
        const key = `${name.toLowerCase()}\u0000${address.toLowerCase()}`;
        const existing = rows.get(key);
        if (existing) { if (!existing.mac && row.mac) existing.mac = row.mac; if (!existing.ptr && row.ptr) existing.ptr = row.ptr; if (!existing.where && row.where) existing.where = row.where; existing.owned ||= row.owned === true; existing.adoptable ||= row.adoptable === true; if (source === 'dns-owned-pair' && row.removable === true) { existing.provenance = row.provenance; existing.removable = true; if (row.ptr) existing.ptr = row.ptr; if (row.mac) existing.mac = row.mac; } return; }
        const provenance = row?.provenance ?? (source === 'alias' ? 'alias (read-only)' : source === 'roster' ? 'device projection' : 'observed');
        rows.set(key, { name, address, ptr: row?.ptr || '', mac: row?.mac || '', where: row?.where || '', owned: row?.owned === true || dnsProvenanceHas(provenance, 'owned'), adoptable: row?.adoptable === true, provenance, removable: source === 'dns-owned-pair' && row?.removable === true });
      };
      const root = dnsReadRoot(identityState?.dns || {});
      dnsArray(root.devices).forEach(device => {
        const name = device?.name || device?.hostname || device?.alias || dnsArray(device?.dns_names)[0];
        const rawRecords = dnsArray(device?.a_records);
        const records = rawRecords.length ? rawRecords : dnsArray(device?.a).map(address => ({ address }));
        records.forEach(record => {
          const address = record?.address || record?.ip || (typeof record === 'string' ? record : '');
          if (!address) return;
          const expectedPtr = dnsReversePtr(address).toLowerCase();
          const ptrRecord = dnsArray(device?.ptr_records).find(item => String(item?.name || '').toLowerCase().replace(/\.$/, '') === expectedPtr);
          const aOwned = dnsProvenanceHas(record?.provenance, 'owned');
          const ptrOwned = Boolean(ptrRecord) && dnsProvenanceHas(ptrRecord?.provenance, 'owned');
          const provenance = record?.provenance ?? 'observed';
          add({ name, address, ptr: ptrRecord?.name || '', where: record?.where, owned: aOwned, adoptable: device?.adoptable === true, provenance: aOwned && ptrOwned ? 'owned A/PTR pair' : provenance, removable: aOwned && ptrOwned && Boolean(dnsNormalizeBareLabel(name).label) }, aOwned && ptrOwned ? 'dns-owned-pair' : 'dns-device');
        });
      });
      dnsEnvelopeNodes(identityState?.dns || {}).forEach(node => {
        for (const key of ['records', 'names']) dnsArray(node?.[key]).forEach(row => add(row, 'dns-record'));
        for (const key of ['aliases', 'cnames']) dnsArray(node?.[key]).forEach(row => add({ ...row, address: row?.target || row?.cname || row?.address, provenance: row?.provenance || 'alias (read-only)' }, 'alias'));
      });
      const dnsNameKey = value => String(value ?? '').trim().replace(/\.$/, '').toLowerCase();
      const dnsNames = new Set([...rows.values()].map(row => dnsNameKey(row.name)).filter(Boolean));
      dnsArray(identityState?.roster).forEach(device => dnsArray(device?.dns_names).forEach(name => {
        const address = dnsAddress(device);
        if (address === '—' && dnsNames.has(dnsNameKey(name))) return;
        add({ name, address, mac: device?.mac || '' }, 'roster');
      }));
      return [...rows.values()].sort((a, b) => dnsCompareAddress(a.address, b.address) || a.name.localeCompare(b.name));
    }
    function resolverReceipt(envelope) { const known=['adblockEnabled','upstreams','dnsOverTls','blocklistDomainCount','blocklistLastUpdate','blocklistCheckedAt','blocklistSources','unboundActive'];return dnsFindObject(envelope,node=>known.some(key=>Object.prototype.hasOwnProperty.call(node,key)))||null; }
    function renderDnsBlocklistSources(status) {
      const root = dnsUiState.binding?.root;
      const list = root?.querySelector('[data-dns-blocklist-sources]');
      const presets = root?.querySelector('[data-dns-blocklist-presets]');
      const removeTemplate = root?.querySelector('template[data-dns-source-remove-template]')?.content.querySelector('button');
      const presetTemplate = root?.querySelector('template[data-dns-preset-button-template]')?.content.querySelector('button');
      if (!list || !presets || !removeTemplate || !presetTemplate || !Array.isArray(status?.blocklistSources)) return;

      const sources = status.blocklistSources.filter(row => typeof row?.url === 'string');
      const disabled = !dnsUiState.resolverReady || dnsUiState.mutationBusy;
      const rows = document.createDocumentFragment();
      for (const { url } of sources) {
        const { name, detail } = dnsBlocklistLabel(url);
        const row = document.createElement('div');
        row.className = 'dns-blocklist-source ui-setting-row ui-setting-row--ruled-top ui-setting-row--inline';
        const text = document.createElement('span');
        text.className = 'dns-blocklist-source__text';
        text.title = detail;
        const heading = document.createElement('strong');
        heading.textContent = name;
        const description = document.createElement('small');
        description.textContent = detail;
        const address = document.createElement('small');
        address.className = 'dns-blocklist-source__url';
        address.textContent = url;
        text.append(heading, description, address);

        const remove = removeTemplate.cloneNode(true);
        remove.dataset.dnsBlocklistSourceRemove = url;
        remove.disabled = disabled;
        row.append(text, remove);
        rows.append(row);
      }
      list.replaceChildren(rows);

      const availablePresets = document.createDocumentFragment();
      for (const [name, url, detail] of dnsBlocklistPresets) {
        if (sources.some(source => source.url === url)) continue;
        const preset = presetTemplate.cloneNode(true);
        preset.dataset.dnsBlocklistPreset = url;
        preset.title = `Add ${name}: ${detail}`;
        preset.textContent = `+ ${name}`;
        preset.disabled = disabled;
        availablePresets.append(preset);
      }
      presets.replaceChildren(availablePresets);
    }
    function dnsUpstreamBase(address) { return String(address ?? '').trim().split(/[@#]/, 1)[0].trim(); }
    function dnsNormalizeUpstreams(addresses) { return [...new Set(dnsArray(addresses).map(dnsUpstreamBase).filter(Boolean))]; }
    function dnsResolverChoice(addresses) {
      const normalized=dnsNormalizeUpstreams(addresses);
      const preset=Object.keys(dnsProviders).find(name=>dnsProviders[name].length===normalized.length&&dnsProviders[name].every(address=>normalized.includes(address)));
      return {preset:preset||null, custom:preset?[]:normalized};
    }
    function renderResolverStatus(status) {
      const root=dnsUiState.binding?.root;
      if(!root||!dnsCurrent())return;
      if(!status){dnsSetResolverControls();return;}
      const adblock=root.querySelector('[data-dns-adblock]'),dotInput=root.querySelector('[data-dns-dot]'),customToggle=root.querySelector('[data-dns-upstream-custom-toggle]'),customArea=root.querySelector('[data-dns-upstream-custom]'),customInputs=[...root.querySelectorAll('[data-dns-upstream-custom-addresses]')],providerInputs=[...root.querySelectorAll('[data-dns-upstream-provider]')];
      const hasUpstreams=Array.isArray(status.upstreams),hasDot=typeof status.dnsOverTls==='boolean',choice=dnsResolverChoice(status.upstreams);
      if(adblock&&typeof status.adblockEnabled==='boolean'&&!dnsUiState.resolverDirty.has('adblock'))adblock.checked=status.adblockEnabled;
      if(!dnsUiState.resolverDirty.has('upstreams')){
        if(dotInput&&hasDot)dotInput.checked=status.dnsOverTls;
        if(hasUpstreams){
          providerInputs.forEach(input=>{input.checked=input.value===choice.preset;});
          if(customToggle)customToggle.checked=!choice.preset;
          if(customArea)customArea.hidden=Boolean(choice.preset);
          customInputs.forEach((input,index)=>{input.value=index===0?(choice.custom[0]||''):choice.custom.slice(1).join(', ');});
        }
      }
      const updated=status.blocklistLastUpdate===null?'Never':Number.isFinite(status.blocklistLastUpdate)?new Date(status.blocklistLastUpdate*1000).toLocaleString():'Unavailable';
      const count=Number.isFinite(status.blocklistDomainCount)?status.blocklistDomainCount.toLocaleString():'Unavailable';
      const blocklist=root.querySelector('[data-dns-blocklist-status]');
      if(blocklist)blocklist.textContent=`${count} domains blocked · updated ${updated}`;
      renderDnsBlocklistSources(status);
      const active=typeof status.unboundActive==='boolean'?(status.unboundActive?'running':'stopped'):'unavailable';
      const name=hasUpstreams?(choice.preset?({quad9:'Quad9','cloudflare-family':'Family safe',cloudflare:'Cloudflare',google:'Google'}[choice.preset]):'Custom'):'unavailable';
      const service=root.querySelector('[data-dns-service-status]');
      if(service)service.textContent=`Unbound ${active} · ${name} · encryption ${hasDot?(status.dnsOverTls?'on':'off'):'unavailable'}`;
      dnsSetResolverControls();
    }
    function dnsNormalizeBareLabel(value) { const label = String(value ?? '').trim().toLowerCase().replace(/\.$/, '').replace(/\.home\.arpa$/, '');
        if (!label) return { label: '', error: 'Enter a hostname.' };
        if (label.includes('.')) return { label: '', error: 'Use a single hostname label; additional dots are not allowed.' };
        if (label.length > 63) return { label: '', error: 'Hostname must be 63 characters or fewer.' };
        if (label.match(/^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/)?.[0] !== label) return { label: '', error: /^[a-z0-9]/.test(label) && /[a-z0-9]$/.test(label) ? 'Hostname may contain only letters, numbers, and hyphens.' : 'Hostname must start and end with a letter or number; hyphens are allowed only inside the label.' };
        return { label, error: '' };
        }
    function dnsMutation(binding,key,route,options) {
      const slot=binding.root.querySelector('[data-scaffold-slot="dns-mutation"]')||binding.root.querySelector('[data-scaffold-slot="identity-dns"]');if(!slot)return Promise.resolve(false);
      let failure=null;
      return scaffoldRegistry.run(binding,`dns-write-${key}`,async ctx=>{try{if(!ctx.current()||!dnsCurrent(binding))return false;
          const response=await fetch(route,{cache:'no-store',credentials:'same-origin',signal:ctx.signal,headers:options.body?{'content-type':'application/json'}:{},...options});
          const receipt=await response.json().catch(()=>null);
          if(!response.ok||!receipt||dnsRefusal(receipt)){const failure=new Error(dnsRefusal(receipt)||receipt?.first_failing_boundary||receipt?.firstMissingSignal||receipt?.error||`Request failed (${response.status})`);failure.receipt=receipt;throw failure;}
          dnsRequireAccepted(receipt);
          if(!ctx.current()||!dnsCurrent(binding))return false;
          ctx.ready(slot);
          return receipt;
          }catch(error){failure=error;throw error;}},{slots:[slot],retry:false,timeoutMs:route.startsWith('/api/v1/network/dns/blocklist/')?dnsBlocklistTimeoutMs:100000,onFailure:({current,reason})=>{if(current()&&dnsCurrent(binding))dnsSetState(`DNS change unavailable: ${failure?.message||reason||'Read failed'}`);
            }}).then(result=>{if(!result&&failure)throw failure;return result;});

    }
    function dnsBlocklistOutcome(receipt) {
      const result=dnsFindObject(receipt,node=>typeof node.outcome==='string');
      if(result?.outcome==='held')dnsSetAdblockState(`Kept the last list: ${result.firstFailingSource||'source'} unreachable.`);
      else if(result?.outcome==='unchanged')dnsSetAdblockState('The list is already current.');
      else if(result?.outcome==='failed')dnsSetAdblockState(`DNS change unavailable: ${result.firstMissingSignal||'Blocklist update failed'}`);
      else if(result?.outcome==='applied')dnsSetAdblockState('Blocklist updated.');
      else dnsSetAdblockState('Blocklist change accepted.');
    }
    async function changeDnsBlocklistSource(action,url) {
      const binding=dnsUiState.binding,input=binding?.root?.querySelector('[data-dns-blocklist-url]');
      if(!dnsCurrent(binding)||!dnsUiState.resolverReady||!Array.isArray(dnsUiState.resolver?.blocklistSources)||dnsUiState.mutationBusy)return;
      if(action==='add') {
        let parsed;
        try { if(!/^https:\/\//i.test(url))throw new Error(); parsed=new URL(url); if(parsed.protocol!=='https:')throw new Error(); }
        catch(_) { dnsSetAdblockState('Enter a valid HTTPS URL.'); return; }
        if(parsed.username||parsed.password) { dnsSetAdblockState('Use a URL without a username or password.'); return; }
      }
      dnsSetMutationBusy(true);
      try {
        const body={url};
        const receipt=await dnsMutation(binding,`blocklist-source-${action}`,`/api/v1/network/dns/blocklist/source/${action}`,{method:'POST',body:JSON.stringify(body)});
        if(!receipt||!dnsCurrent(binding))return;
        const result=dnsFindObject(receipt,node=>typeof node.outcome==='string');
        if(action==='add'&&['applied','held','unchanged'].includes(result?.outcome)&&input&&input.value.trim()===url)input.value='';
        await dnsReadResolver(binding,{supersede:true});
        dnsBlocklistOutcome(receipt);
      } catch(failure) { if(dnsCurrent(binding)) { await dnsReadResolver(binding,{supersede:true}); dnsSetAdblockState(`DNS change unavailable: ${failure?.message||'Blocklist change failed'}`); } }
      finally { if(dnsCurrent(binding))dnsSetMutationBusy(false); }
    }
    async function updateDnsBlocklist() {
      const binding=dnsUiState.binding;
        if(!dnsCurrent(binding)||!dnsUiState.resolverReady||dnsUiState.mutationBusy)return;
        dnsSetMutationBusy(true);
        try{const receipt=await dnsMutation(binding,'blocklist','/api/v1/network/dns/blocklist/update',{method:'POST'});
          if(receipt&&dnsCurrent(binding)){
            await dnsReadResolver(binding,{supersede:true});
            dnsBlocklistOutcome(receipt);
            }}catch(failure){if(dnsCurrent(binding)){dnsSetAdblockState(failure?.message||'Blocklist update failed');showCoronatioToast(failure?.message||'Blocklist update failed','error');
            await dnsReadResolver(binding,{supersede:true});
            }}finally{if(dnsCurrent(binding))dnsSetMutationBusy(false);
          }
    }
    async function setDnsAdblock(enabled) {
      const binding=dnsUiState.binding;
        if(!dnsCurrent(binding)||!dnsUiState.resolverReady||typeof dnsUiState.resolver?.adblockEnabled!=='boolean'||dnsUiState.mutationBusy)return;
        dnsSetMutationBusy(true);
        try{const receipt=await dnsMutation(binding,'adblock','/api/v1/network/dns/adblock',{method:'POST',body:JSON.stringify({enabled})});
          if(receipt&&dnsCurrent(binding)){dnsUiState.resolverDirty.delete('adblock');
            dnsSetAdblockState(`Ad blocking ${enabled?'enabled':'disabled'}.`); showCoronatioToast(`Ad blocking ${enabled?'enabled':'disabled'}.`,'success');
            await dnsReadResolver(binding,{supersede:true});
            }}catch(failure){if(dnsCurrent(binding)){dnsUiState.resolverDirty.delete('adblock');dnsSetAdblockState(failure?.message||'Ad blocking change failed');showCoronatioToast(failure?.message||'Ad blocking change failed','error');
            await dnsReadResolver(binding,{supersede:true});
            }}finally{if(dnsCurrent(binding))dnsSetMutationBusy(false);
          }
    }
    async function saveDnsUpstream() {
      const binding=dnsUiState.binding;
        if(!dnsCurrent(binding)||!Array.isArray(dnsUiState.resolver?.upstreams)||typeof dnsUiState.resolver?.dnsOverTls!=='boolean'||dnsUiState.mutationBusy)return;
        const root=binding.root, selected=root.querySelector('[data-dns-upstream-provider]:checked'), customToggle=root.querySelector('[data-dns-upstream-custom-toggle]');
        const addresses=customToggle?.checked?[...new Set([...root.querySelectorAll('[data-dns-upstream-custom-addresses]')].flatMap(input=>input.value.split(',')).map(dnsUpstreamBase).filter(Boolean))]:[];
        if(!selected&&!customToggle?.checked){dnsSetState('Choose an upstream resolver.');return;}
        if(customToggle?.checked&&!addresses.length){dnsSetState('Enter at least one upstream address.');return;}
        if(addresses.length>8){dnsSetState('Enter at most eight resolver addresses.');return;}
        const dot=Boolean(root.querySelector('[data-dns-dot]')?.checked),payload=selected?{preset:selected.value,custom:null,dot}:{preset:null,custom:addresses,dot};
        dnsSetMutationBusy(true);

      try{const receipt=await dnsMutation(binding,'upstream','/api/v1/network/dns/upstream',{method:'POST',body:JSON.stringify(payload)});
          if(receipt&&dnsCurrent(binding)){dnsUiState.resolverDirty.delete('upstreams');
            showCoronatioToast('Resolver settings saved.','success');
            await dnsReadResolver(binding,{supersede:true});
            }}catch(failure){if(dnsCurrent(binding)){showCoronatioToast(failure?.message||'Resolver change failed','error');
            await dnsReadResolver(binding,{supersede:true});
            }}finally{if(dnsCurrent(binding))dnsSetMutationBusy(false);
          }
    }
    function dnsReadResolver(binding,options={}) {
      const slot=binding.root.querySelector('[data-scaffold-slot="dns-resolver"]');
        if(!slot)return Promise.resolve(false);
        return scaffoldRegistry.run(binding,'dns-resolver',async ctx=>{if(!ctx.current()||!dnsCurrent(binding))return false;
          dnsUiState.resolverReady=false;
          dnsSetResolverControls(true);
          dnsSetState('Refreshing resolver status; last successful values remain visible.');
          const envelope=await ctx.fetchJson('/api/v1/network/dns/resolver/status');
          if(!ctx.current()||!dnsCurrent(binding))return false;
          if(!envelope||envelope.ok!==true)throw new Error(dnsRefusal(envelope)||'Resolver response is incomplete');
          const source=resolverReceipt(envelope);
          if(!source)throw new Error('Resolver status fields are unavailable');
          const status=Object.fromEntries(['adblockEnabled','upstreams','dnsOverTls','blocklistDomainCount','blocklistLastUpdate','blocklistCheckedAt','blocklistSources','unboundActive'].filter(key=>Object.prototype.hasOwnProperty.call(source,key)).map(key=>[key,source[key]]));
          if(!ctx.current()||!dnsCurrent(binding))return false;
          dnsUiState.resolver=status;
          dnsUiState.resolverReady=true;
          renderResolverStatus(status);
          dnsSetResolverControls();
          ctx.ready(slot);
          dnsSetState('Resolver status is current.');
          return true;
          },{slots:[slot],supersede:options.supersede===true,onFailure:({current,reason})=>{if(!current()||!dnsCurrent(binding))return;
            dnsUiState.resolverReady=false;
            dnsSetResolverControls(true);
            dnsSetState(`Resolver status unavailable; showing the last successful values. ${reason||'Read failed'}`);
            }});

    }
    function dnsAdopt(binding) {
      if (!binding || !headerState.isAdmin || binding.guest !== 'devices' || !scaffoldRegistry.current(binding)) return false;
      if (dnsUiState.binding !== binding) {
        dnsUiState.binding = binding; dnsUiState.resolver = null;
        dnsUiState.resolverReady = false; dnsUiState.mutationBusy = false; dnsUiState.resolverDirty.clear();
        scaffoldRegistry.onRetire(binding, () => {
          if (dnsUiState.binding !== binding) return;
          dnsUiState.resolverReady = false; dnsUiState.resolver = null;
          dnsUiState.mutationBusy = false; dnsUiState.resolverDirty.clear();
          dnsSetResolverControls(); dnsUiState.binding = null;
        });
      }
      return dnsCurrent(binding);
    }
    document.addEventListener('click',async event=>{const binding=dnsUiState.binding,target=event.target instanceof Element?event.target:null;
        if(!target||!dnsCurrent(binding)||!binding.root.contains(target))return;
        const sourceRemove=target.closest('[data-dns-blocklist-source-remove]');
        if(sourceRemove&&!sourceRemove.disabled)return changeDnsBlocklistSource('remove',sourceRemove.dataset.dnsBlocklistSourceRemove);
        const preset=target.closest('[data-dns-blocklist-preset]');
        if(preset&&!preset.disabled)return changeDnsBlocklistSource('add',preset.dataset.dnsBlocklistPreset);
        if(target.closest('[data-dns-blocklist-add]'))return changeDnsBlocklistSource('add',binding.root.querySelector('[data-dns-blocklist-url]')?.value.trim()||'');
        if(target.closest('[data-dns-blocklist-update]'))return updateDnsBlocklist();
        if(target.closest('[data-dns-upstream-save]'))return saveDnsUpstream();
        if(target.closest('[data-dns-upstream-cancel]')){dnsUiState.resolverDirty.delete('upstreams');renderResolverStatus(dnsUiState.resolver);return;}
        },true);

    document.addEventListener('change',event=>{const binding=dnsUiState.binding,target=event.target instanceof Element?event.target:null;
        if(!target||!dnsCurrent(binding)||!binding.root.contains(target))return;
        const adblock=target.closest('[data-dns-adblock]');
        if(adblock){dnsUiState.resolverDirty.add('adblock');
          void setDnsAdblock(adblock.checked);
          return;
          }if(target.closest('[data-dns-upstream-provider], [data-dns-upstream-custom-toggle], [data-dns-dot]')){dnsUiState.resolverDirty.add('upstreams');
          const toggle=binding.root.querySelector('[data-dns-upstream-custom-toggle]'),custom=binding.root.querySelector('[data-dns-upstream-custom]');
          if(custom&&toggle)custom.hidden=!toggle.checked;
          dnsSetResolverControls();

          }},true);

    document.addEventListener('input',event=>{
      const binding=dnsUiState.binding,target=event.target instanceof Element?event.target:null;
      if(!target||!dnsCurrent(binding)||!binding.root.contains(target))return;
      if(target.matches('[data-dns-upstream-custom-addresses]')){
        dnsUiState.resolverDirty.add('upstreams');
        dnsSetResolverControls();

      }
    },true);
    document.addEventListener('keydown',event=>{const binding=dnsUiState.binding;
        if(event.key==='Enter'&&event.target.matches?.('[data-dns-blocklist-url]')&&dnsCurrent(binding)&&binding.root.contains(event.target)&&!event.target.disabled){event.preventDefault();void changeDnsBlocklistSource('add',event.target.value.trim());return;}
        });

    window.addEventListener('coronatio:privileged-state-retired',()=>{
        dnsUiState.resolver=null; dnsUiState.resolverReady=false; dnsUiState.mutationBusy=false;
        dnsUiState.binding=null; dnsUiState.resolverDirty.clear();
        document.querySelectorAll('[data-pane-panel="devices"] [data-dns-service-status]').forEach(node=>node.replaceChildren());
        document.querySelectorAll('[data-pane-panel="devices"] [data-dns-upstream-custom-addresses]').forEach(node=>{node.value='';});
        document.querySelectorAll('[data-pane-panel="devices"] [data-dns-adblock], [data-pane-panel="devices"] [data-dns-dot], [data-pane-panel="devices"] [data-dns-upstream-provider], [data-pane-panel="devices"] [data-dns-upstream-custom-toggle], [data-pane-panel="devices"] [data-dns-resolver-control]').forEach(node=>{if('checked'in node)node.checked=false;node.disabled=true;});
        });

"####
}
