document.currentScript.coronatioFactories.immortalFloor = function ({
  applyAdminDomState, applyTabBarVisibility, closeAllCoronatioModals, closeViewportStreamFamily,
  coronatioAttendanceRuntime, getAdminClients, getPanes, getTabs, headerState, immortalFloorGuestSlot,
  immortalFloorShell, isExpiredAttendanceResponse, lawfulPaneCandidate, panelFromHtmxEvent,
  reconcileViewportStreamFamily, renderTestMonthlyCalendar, tabBar, takePendingAdminHydration,
}, { healthyCartridgePayload, morphLivePane, nativePaneContracts, nativePaneMorphTarget,
  nativePanePayload, scaffoldRegistry }) {
    const immortalFloorStates = Object.freeze(['BootFloor', 'Seated', 'GuestRevolution', 'BareFloor']);
    const immortalFloor = (() => {
      let state = 'BootFloor'; let generation = 0; let activeGuest = null;
      let crossingGuest = null;
      let visibilityEpoch = 0; let pageVisible = document.visibilityState === 'visible';
      let activeIntent = null; let interruptedIntent = null;
      // The admin admission has the right of way (pali:coronatio-admin-pin-admission-crossing-tablet, 2026-11-08).
      let adminAdmissionHold = null;
      let queuedAdminTab = null;

      const ready = new Promise(resolve => requestAnimationFrame(() => {
        if (immortalFloorShell && tabBar && getPanes().length) {
          immortalFloorShell.dataset.startupPhase = 'Ready';
          resolve(true);
        } else resolve(false);
      }));
      function expose(next, detail = '') {
        if (!immortalFloorStates.includes(next)) throw new Error('Invalid Immortal Floor state: ' + next);
        const wasBareFloor = state === 'BareFloor';
        state = next;
        if (next === 'BareFloor') closeAllCoronatioModals();
        if (next !== 'Seated') getAdminClients()?.retireAdminDiskSnapshot();
        document.documentElement.dataset.immortalFloorState = next;
        const activePanes = next === 'GuestRevolution' ? getPanes().filter(pane => pane.classList.contains('active')) : [];
        const retainedPane = activeGuest && activePanes.length === 1 ? activePanes[0] : null;
        const retainedHealthyGuest = retainedPane?.dataset.panePanel === activeGuest && retainedPane.parentElement === immortalFloorGuestSlot && healthyStructure(retainedPane, activeGuest, retainedPane.innerHTML) ? activeGuest : null;
        if (immortalFloorShell) {
          immortalFloorShell.dataset.immortalFloorState = next;
          if (retainedHealthyGuest) immortalFloorShell.dataset.retainedHealthyGuest = retainedHealthyGuest;
          else delete immortalFloorShell.dataset.retainedHealthyGuest;
        }
        if (immortalFloorGuestSlot) immortalFloorGuestSlot.dataset.slotEmpty = String(!activeGuest && next !== 'Seated');
        const message = immortalFloorShell?.querySelector('[data-immortal-floor-message]');
        if (message) message.textContent = detail || ({ BootFloor: 'Preparing your controls…', GuestRevolution: 'Changing view…', BareFloor: 'Controls remain available. Choose a tab to try again.', Seated: '' }[next]);
        const refresh = immortalFloorShell?.querySelector('[data-immortal-floor-refresh]');
        if (refresh) refresh.hidden = next !== 'BareFloor';
        if (wasBareFloor || next === 'BareFloor') applyTabBarVisibility();
      }
      function emptySlot() {
        const resetIds = new Set([activeGuest, crossingGuest].filter(Boolean));
        closeViewportStreamFamily();
        if (crossingGuest) window.retireGuestScaffoldSlots?.(crossingGuest, 'Guest crossing left the floor');
        if (activeGuest) {
          window.retireGuestScaffoldSlots?.(activeGuest, 'Guest left the floor');
          scaffoldRegistry.retire(activeGuest);
        }
        getPanes().forEach(pane => {
          pane.classList.remove('active', 'immortal-floor-enter');
          pane.setAttribute('aria-hidden', 'true');
        });
        resetIds.forEach(id => {
          if (nativePaneContracts[id]?.held) window.nativePaneSkeletonFloor?.reset(id, headerState.isAdmin ? 'admin' : 'guest');
        });
        activeGuest = null;
        if (immortalFloorShell) delete immortalFloorShell.dataset.retainedHealthyGuest;
        if (immortalFloorGuestSlot) immortalFloorGuestSlot.dataset.slotEmpty = 'true';
      }
      let admissionRequest = null;
      const admissionOwners = new WeakMap();
      const admissionOobMarker = 'crown-htmx-oob-owner:';
      const admissionOobSelector = '[hx-swap-oob], [data-hx-swap-oob]';
      let nextAdmissionOobId = 0;
      function ownsVisibleActivation(crossing, id, epoch) {
        return crossing === generation && crossingGuest === id && epoch === visibilityEpoch && document.visibilityState === 'visible';
      }
      function intentOptions(options) {
        const projection = {};
        if (typeof options?.refresh === 'boolean') projection.refresh = options.refresh;
        if (typeof options?.detail === 'string') projection.detail = options.detail;
        return projection;
      }
      function ownsVisibleAdmission(record) {
        return Boolean(record && record === admissionRequest && !record.retired && !record.settled
          && record.crossing === generation && record.visibilityEpoch === visibilityEpoch
          && crossingGuest === record.id && document.visibilityState === 'visible');
      }
      function admissionVisitNodes(root, visit) {
        visit(root);
        if (root.nodeType === Node.ELEMENT_NODE && root.tagName === 'TEMPLATE') {
          admissionVisitNodes(root.content, visit);
          return;
        }
        Array.from(root.childNodes || []).forEach(node => admissionVisitNodes(node, visit));
      }
      function admissionPrimaryFragment(fragment) {
        let hasOutOfBand = false;
        function removeFrom(parent) {
          let removed = false;
          Array.from(parent.childNodes || []).forEach(node => {
            if (node.nodeType === Node.ELEMENT_NODE && node.matches(admissionOobSelector)) {
              node.remove();
              removed = true;
              return;
            }
            if (node.nodeType === Node.ELEMENT_NODE && node.tagName === 'TEMPLATE') {
              if (removeFrom(node.content)) {
                node.remove();
                removed = true;
              }
              return;
            }
            if (removeFrom(node)) removed = true;
          });
          return removed;
        }
        const primary = fragment.cloneNode(true);
        hasOutOfBand = removeFrom(primary);
        return { primary, hasOutOfBand };
      }
      function admissionTagOutOfBand(html, token) {
        const template = document.createElement('template');
        template.innerHTML = String(html || '');
        let tagged = false;
        admissionVisitNodes(template.content, node => {
          if (node.nodeType === Node.ELEMENT_NODE && node.matches(admissionOobSelector)) {
            node.insertBefore(document.createComment(`${admissionOobMarker}${token}`), node.firstChild);
            tagged = true;
          }
        });
        return tagged ? template.innerHTML : String(html || '');
      }
      function admissionOobRequestToken() {
        const nonce = window.crypto?.randomUUID?.() || `${Date.now().toString(36)}-${Math.random().toString(36).slice(2)}`;
        return `admission-oob-${++nextAdmissionOobId}-${nonce}`;
      }
      function admissionStripOobMarkers(fragment) {
        const tokens = new Set();
        if (!fragment) return tokens;
        admissionVisitNodes(fragment, node => {
          if (node.nodeType !== Node.COMMENT_NODE || !node.data.startsWith(admissionOobMarker)) return;
          const token = node.data.slice(admissionOobMarker.length);
          if (!token.startsWith('admission-oob-')) return;
          tokens.add(token);
          node.remove();
        });
        return tokens;
      }
      function retireAdmissionRequest(record = admissionRequest, reason = 'Admission retired', { structuralFault = false } = {}) {
        if (!record || record.retired) return false;
        record.retired = true;
        if (structuralFault) record.structuralFault = true;
        if (admissionRequest === record) admissionRequest = null;
        record.cleanup?.();
        record.pendingHtml = null;
        record.oobToken = null;
        const error = structuralFault ? Object.assign(new Error(reason), { structuralFault: true }) : new DOMException(reason, 'AbortError');
        try { record.cancel?.(error); } catch (_) {}
        try { if (record.xhr && record.xhr.readyState !== XMLHttpRequest.DONE) record.xhr.abort(); } catch (_) {}
        return true;
      }
      document.body.addEventListener('htmx:beforeRequest', event => {
        const record = admissionRequest;
        const detail = event.detail || {};
        if (!ownsVisibleAdmission(record) || record.tab !== detail.elt || detail.target !== record.pane || detail.xhr == null) return;
        record.xhr = detail.xhr;
        record.target = detail.target;
        try { record.xhr.timeout = record.timeoutMs; } catch (_) {}
        try { record.xhr.addEventListener('loadstart', () => { record.sent = true; }, { once: true }); } catch (_) {}
        admissionOwners.set(record.xhr, record);
      });
      document.body.addEventListener('htmx:oobBeforeSwap', event => {
        const tokens = admissionStripOobMarkers(event.detail?.fragment);
        if (!tokens.size) return;
        const token = tokens.size === 1 ? tokens.values().next().value : '';
        const owner = admissionRequest;
        if (tokens.size !== 1 || !owner || owner.oobToken !== token || !ownsVisibleAdmission(owner) || !isAdmissionRequest(owner.xhr)) {
          event.detail.shouldSwap = false;
        }
      });
      document.body.addEventListener('htmx:beforeSwap', event => {
        const xhr = event.detail?.xhr;
        const owner = xhr && admissionOwners.get(xhr);
        if (!owner) return;
        if (!ownsVisibleAdmission(owner)) {
          event.detail.shouldSwap = false;
          return;
        }
        if (isExpiredAttendanceResponse(owner.xhr)) {
          event.detail.shouldSwap = false;
          retireAdmissionRequest(owner, 'Admin attendance expired');
          coronatioAttendanceRuntime.onExpiredAttendance?.(event.detail?.requestConfig?.headers?.['X-Caduceus-Attendance'] || null);
          return;
        }
        const html = String(event.detail.serverResponse || '');
        const payload = inspectAdmissionPayload(owner.pane, owner.id, html);
        if (!payload.ok) {
          owner.failed = true;
          owner.structuralFault = payload.structuralFault;
          event.detail.shouldSwap = false;
          return;
        }
        if (Number(owner.xhr?.status || 0) < 200 || Number(owner.xhr?.status || 0) >= 300) {
          owner.failed = true;
          event.detail.shouldSwap = false;
          return;
        }
        if (owner.timer !== null) window.clearTimeout(owner.timer);
        owner.timer = null;
        const sourceOwned = Object.prototype.hasOwnProperty.call(nativePaneContracts, owner.id);
        owner.oobToken = null;
        if (sourceOwned && payload.hasOutOfBand) {
          owner.oobToken = admissionOobRequestToken();
          event.detail.serverResponse = admissionTagOutOfBand(html, owner.oobToken);
        }
        if (owner.sameGuestRefresh) {
          owner.pendingHtml = payload.primaryHtml;
          owner.accepted = true;
          if (sourceOwned) event.detail.swapOverride = 'none';
          else event.detail.shouldSwap = false;
        }
      });
      function panelIdFromHtmxEvent(event) {
        const panel = panelFromHtmxEvent(event);
        return panel instanceof HTMLElement ? (panel.dataset.viewPanel || panel.dataset.panePanel || '') : '';
      }
      function inspectAdmissionPayload(pane, id, html) {
        const source = String(html || '');
        if (!pane?.isConnected || !source.trim()) return { ok: false, structuralFault: true, reason: 'admission-structure-invalid' };
        const sourceOwned = Object.prototype.hasOwnProperty.call(nativePaneContracts, id);
        const template = document.createElement('template');
        template.innerHTML = source;
        if (template.content.querySelector('script')) return { ok: false, structuralFault: true, reason: 'admission-forbidden-script' };
        if (template.content.querySelector('[data-cartridge-fault], [data-cartridge-fault-kind], [data-service-card-fault-kind], [data-admin-membrane-refusal]')) {
          return { ok: false, structuralFault: true, reason: 'admission-refused' };
        }
        const primary = sourceOwned ? admissionPrimaryFragment(template.content) : { primary: template.content, hasOutOfBand: false };
        if (primary.primary.childElementCount === 0) return { ok: false, structuralFault: true, reason: 'admission-structure-invalid' };
        const valid = sourceOwned ? Boolean(nativePanePayload(id, primary.primary)) : healthyCartridgePayload(id, template.content);
        if (!valid) return { ok: false, structuralFault: true, reason: 'admission-structure-invalid' };
        let primaryHtml = source;
        if (sourceOwned && primary.hasOutOfBand) {
          const primaryTemplate = document.createElement('template');
          primaryTemplate.content.append(primary.primary);
          primaryHtml = primaryTemplate.innerHTML;
        }
        return { ok: true, structuralFault: false, primaryHtml, hasOutOfBand: sourceOwned && primary.hasOutOfBand };
      }
      function healthyStructure(pane, id, html = pane?.innerHTML) {
        return Boolean(pane?.isConnected && pane.childElementCount > 0 && inspectAdmissionPayload(pane, id, html).ok);
      }
      async function admitFreshGuest(id, crossing, sameGuestRefresh = false, activationEpoch) {
        if (!ownsVisibleActivation(crossing, id, activationEpoch)) throw new DOMException('Document hidden', 'AbortError');
        const pane = getPanes().find(candidate => candidate.dataset.panePanel === id);
        const tab = getTabs().find(candidate => candidate.dataset.pane === id);
        if (!pane) {
          const error = new Error('admission-structure-invalid');
          error.structuralFault = true;
          throw error;
        }
        if (!tab?.getAttribute('hx-get') || typeof window.htmx?.trigger !== 'function') {
          const error = new Error('admission-actuator-missing');
          error.structuralFault = true;
          throw error;
        }
        const timeoutCandidate = Number(tab.dataset.admissionTimeoutMs);
        const admissionTimeoutMs = Number.isSafeInteger(timeoutCandidate) && timeoutCandidate > 0 ? Math.min(timeoutCandidate, 30000) : 1500;
        if (admissionRequest) retireAdmissionRequest(admissionRequest, 'Admission superseded');
        const record = { id, tab, pane, crossing, visibilityEpoch: activationEpoch, sameGuestRefresh, xhr: null, target: null, sent: false, timer: null, timeoutMs: admissionTimeoutMs, accepted: false, failed: false, structuralFault: false, retired: false, settled: false, pendingHtml: null, oobToken: null, cleanup: null, cancel: null, resolve: null, reject: null };
        admissionRequest = record;
        await new Promise((resolve, reject) => {
          record.resolve = resolve; record.reject = reject;
          const cleanup = () => {
            if (record.cleaned) return;
            record.cleaned = true;
            document.body.removeEventListener('htmx:afterSwap', afterSwap);
            document.body.removeEventListener('htmx:afterRequest', afterRequest);
            document.body.removeEventListener('htmx:timeout', failed);
            document.body.removeEventListener('htmx:responseError', failed);
            document.body.removeEventListener('htmx:sendError', failed);
            if (record.timer !== null) window.clearTimeout(record.timer);
            record.timer = null;
            if (admissionRequest === record) admissionRequest = null;
            record.pendingHtml = null;
            record.oobToken = null;
            record.cleanup = null;
          };
          const settle = (error = null, value = undefined) => {
            if (record.settled) return false;
            record.settled = true;
            cleanup();
            const resolveRecord = record.resolve; const rejectRecord = record.reject;
            record.resolve = null; record.reject = null; record.cancel = null;
            if (error) rejectRecord?.(error); else resolveRecord?.(value);
            return true;
          };
          record.cleanup = cleanup;
          record.cancel = error => settle(error || new DOMException('Admission retired', 'AbortError'));
          const isOwnRequest = event => event.detail?.xhr && event.detail.xhr === record.xhr && event.detail.target === pane && ownsVisibleAdmission(record);
          const afterSwap = event => {
            if (!isOwnRequest(event)) return;
            if (!healthyStructure(pane, id, pane.innerHTML)) {
              record.structuralFault = true;
              const error = new Error('admission-structure-invalid');
              error.structuralFault = true;
              settle(error);
              return;
            }
            record.accepted = true;
            pane.dataset.nativeStructureReady = 'true';
            if (!sameGuestRefresh) settle(null, pane);
          };
          const afterRequest = async event => {
            if (!isOwnRequest(event)) return;
            if (record.failed) {
              const error = new Error(record.structuralFault ? 'admission-structure-invalid' : 'admission-fault');
              error.structuralFault = record.structuralFault;
              settle(error);
              return;
            }
            if (!sameGuestRefresh) return;
            if (!record.accepted || !record.pendingHtml) { settle(new Error('admission-fault')); return; }
            await new Promise(resolveFrame => requestAnimationFrame(() => requestAnimationFrame(resolveFrame)));
            if (!ownsVisibleAdmission(record)) { settle(new Error('admission-superseded')); return; }
            const pendingHtml = record.pendingHtml;
            record.pendingHtml = null;
            const morphTarget = nativePaneMorphTarget(pane, id);
            if (!morphTarget) {
              const error = new Error('admission-structure-invalid');
              error.structuralFault = true;
              settle(error);
              return;
            }
            const insertedNodes = [];
            morphLivePane(morphTarget, pendingHtml, {
              outerRoot: nativePaneContracts[id]?.swap === 'outerHTML',
              preserveOuterRootAttributes: nativePaneContracts[id]?.preserveOuterRootAttributes,
              insertedNodes
            });
            if (!healthyStructure(pane, id, pane.innerHTML)) {
              const error = new Error('admission-structure-invalid');
              error.structuralFault = true;
              settle(error);
              return;
            }
            insertedNodes.forEach(node => {
              if (!ownsVisibleAdmission(record) || !node.isConnected || !pane.contains(node)) return;
              try { window.htmx.process(node); } catch (_) {}
            });
            pane.dataset.nativeStructureReady = 'true';
            settle(null, pane);
          };
          const failed = event => {
            if (!record.xhr || event.detail?.xhr !== record.xhr || (event.detail?.target && event.detail.target !== pane)) return;
            const body = record.xhr.responseText || '';
            const payload = body ? inspectAdmissionPayload(pane, id, body) : { ok: false, structuralFault: false };
            const actuatorMissing = !record.sent;
            record.structuralFault = actuatorMissing || payload.structuralFault === true;
            const reason = actuatorMissing ? 'admission-actuator-missing'
              : event.type === 'htmx:timeout' ? 'admission-timeout'
              : record.structuralFault ? payload.reason : 'admission-fault';
            const error = new Error(reason);
            error.structuralFault = record.structuralFault;
            settle(error);
          };
          document.body.addEventListener('htmx:afterSwap', afterSwap);
          document.body.addEventListener('htmx:afterRequest', afterRequest);
          document.body.addEventListener('htmx:timeout', failed);
          document.body.addEventListener('htmx:responseError', failed);
          document.body.addEventListener('htmx:sendError', failed);
          record.timer = window.setTimeout(() => {
            if (!record.sent) {
              retireAdmissionRequest(record, 'admission-actuator-missing', { structuralFault: true });
              return;
            }
            retireAdmissionRequest(record, 'admission-timeout');
          }, admissionTimeoutMs);
          try { window.htmx.trigger(tab, 'immortal-floor-admit'); }
          catch (_) { retireAdmissionRequest(record, 'admission-actuator-missing', { structuralFault: true }); }
        });
        if (id === 'test') renderTestMonthlyCalendar();
        return pane;
      }
      async function seatGuest(id, crossing, epoch, detail = '') {
        const pane = getPanes().find(candidate => candidate.dataset.panePanel === id);
        if (!pane) return false;
        if (!ownsVisibleActivation(crossing, id, epoch)) return false;
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        if (!ownsVisibleActivation(crossing, id, epoch)) return false;
        const contract = nativePaneContracts[id];
        if (contract?.held && !window.nativePaneSkeletonFloor?.project(id, headerState.isAdmin ? 'admin' : 'guest')) return false;
        if (!healthyStructure(pane, id, pane.innerHTML)) {
          const error = new Error('admission-structure-invalid');
          error.structuralFault = true;
          throw error;
        }
        getTabs().forEach(tab => { const active = tab.dataset.pane === id; tab.setAttribute('aria-selected', String(active)); tab.classList.toggle('active', active); });
        getPanes().forEach(candidate => { const active = candidate === pane; candidate.classList.toggle('active', active); candidate.classList.toggle('immortal-floor-enter', active); candidate.setAttribute('aria-hidden', String(!active)); });
        const departedGuest = activeGuest && activeGuest !== id ? activeGuest : null;
        if (departedGuest) {
          scaffoldRegistry.retire(departedGuest);
          const keepBackups = departedGuest === 'backblaze' && headerState.isAdmin && coronatioAttendanceRuntime.currentAttendance;
          if (nativePaneContracts[departedGuest]?.held && !keepBackups) window.nativePaneSkeletonFloor?.reset(departedGuest, headerState.isAdmin ? 'admin' : 'guest');
        }
        activeGuest = id; crossingGuest = null; expose('Seated', detail); applyAdminDomState(); applyTabBarVisibility();
        const tab = getTabs().find(candidate => candidate.dataset.pane === id);
        tab?.scrollIntoView?.({inline: 'nearest', block: 'nearest'});
        scaffoldRegistry.bind(id);
        if (id === 'linker' && headerState.isAdmin) getAdminClients()?.refreshLinker(pane);
        if (id === 'admin' && window.htmx && takePendingAdminHydration()) {
          window.htmx.process(pane);
        }
        reconcileViewportStreamFamily();
        return true;
      }
      async function activate(requested, options = {}) {
        // Remember the latest intent without starting a second crossing during PIN admission.
        if (adminAdmissionHold && options.adminAdmission !== adminAdmissionHold) {
          queuedAdminTab = { id: requested, options: intentOptions(options) };
          return false;
        }
        const selected = lawfulPaneCandidate(requested);
        if (document.visibilityState !== 'visible') {
          if (state === 'Seated' && activeGuest === selected && !options.refresh) return true;
          interruptedIntent = { id: selected, options: intentOptions(options) };
          return false;
        }
        if (state === 'Seated' && activeGuest === selected && !options.refresh) {
          crossingGuest = null;
          interruptedIntent = null;
          applyAdminDomState();
          return true;
        }
        const outgoing = activeGuest;
        const activePanes = getPanes().filter(pane => pane.classList.contains('active'));
        const outgoingPane = outgoing && activePanes.length === 1 && activePanes[0].dataset.panePanel === outgoing
          && activePanes[0].parentElement === immortalFloorGuestSlot && activePanes[0].isConnected ? activePanes[0] : null;
        const hadHealthyFloor = Boolean(outgoingPane && healthyStructure(outgoingPane, outgoing, outgoingPane.innerHTML));
        if (crossingGuest) window.retireGuestScaffoldSlots?.(crossingGuest, 'Guest crossing replaced');
        if (outgoing) window.retireGuestScaffoldSlots?.(outgoing, 'Guest replaced');
        const crossing = ++generation;
        const epoch = visibilityEpoch;
        const intent = { id: selected, options: intentOptions(options), crossing, epoch };
        interruptedIntent = null;
        activeIntent = intent;
        if (admissionRequest) retireAdmissionRequest(admissionRequest);
        if (outgoing) scaffoldRegistry.retire(outgoing);
        closeViewportStreamFamily();
        crossingGuest = selected;
        const readyNow = await ready;
        if (!readyNow) {
          if (crossing === generation) { emptySlot(); expose('BareFloor'); }
          if (activeIntent === intent && document.visibilityState === 'visible') activeIntent = null;
          return false;
        }
        if (!ownsVisibleActivation(crossing, selected, epoch)) {
          if (activeIntent === intent && document.visibilityState === 'visible') activeIntent = null;
          return false;
        }
        expose('GuestRevolution');
        try {
          const sameGuestRefresh = hadHealthyFloor && outgoing === selected;
          if (!ownsVisibleActivation(crossing, selected, epoch)) return false;
          if (selected !== 'headless' && !nativePaneContracts[selected]?.held) {
            await admitFreshGuest(selected, crossing, sameGuestRefresh, epoch);
          }
          if (!ownsVisibleActivation(crossing, selected, epoch)) return false;
          if (!await seatGuest(selected, crossing, epoch, options.detail)) {
            if (!ownsVisibleActivation(crossing, selected, epoch)) return false;
            throw new Error('guest-structure-unhealthy');
          }
          return true;
        } catch (error) {
          if (!ownsVisibleActivation(crossing, selected, epoch)) return false;
          retireAdmissionRequest();
          if (error?.structuralFault) {
            fault(error?.message || 'admission-structure-invalid');
          } else if (hadHealthyFloor && activeGuest === outgoing) {
            crossingGuest = null;
            const retainedPane = getPanes().find(p=>p.dataset.panePanel===outgoing);
            if(retainedPane)retainedPane.dataset.viewportFaulted='false';
            expose('Seated', 'The requested view did not refresh. The last healthy view remains open.');
            applyAdminDomState();
            applyTabBarVisibility();
            reconcileViewportStreamFamily();
          } else {
            fault(error?.message || 'admission-fault');
          }
          return false;
        } finally {
          if (activeIntent === intent && document.visibilityState === 'visible') activeIntent = null;
        }
      }
      function visibilityChanged() {
        const visible = document.visibilityState === 'visible';
        if (visible === pageVisible) return false;
        pageVisible = visible;
        if (!visible) {
          if (crossingGuest) window.retireGuestScaffoldSlots?.(crossingGuest, 'Document hidden');
          if (activeGuest) window.retireGuestScaffoldSlots?.(activeGuest, 'Document hidden');
          if (activeIntent && activeIntent.crossing === generation && activeIntent.epoch === visibilityEpoch
              && crossingGuest === activeIntent.id) {
            interruptedIntent = { id: activeIntent.id, options: intentOptions(activeIntent.options) };
          }
          visibilityEpoch += 1;
          generation += 1;
          if (admissionRequest) retireAdmissionRequest(admissionRequest, 'Document hidden');
          activeIntent = null;
          crossingGuest = null;
          if (activeGuest) {
            const pane = getPanes().find(candidate => candidate.dataset.panePanel === activeGuest);
            if (state === 'Seated' || healthyStructure(pane, activeGuest, pane?.innerHTML)) {
              if (state !== 'Seated') {
                expose('Seated');
                applyAdminDomState();
                applyTabBarVisibility();
              }
            } else {
              emptySlot();
              expose('BareFloor');
            }
          } else {
            emptySlot();
            expose('BareFloor');
          }
          return true;
        }
        visibilityEpoch += 1;
        const intent = interruptedIntent;
        interruptedIntent = null;
        if (intent) {
          const selected = lawfulPaneCandidate(intent.id);
          const alreadySeated = state === 'Seated' && activeGuest === selected && !intent.options.refresh;
          void activate(selected, intent.options);
          return alreadySeated;
        }
        return true;
      }
      function fault(kind = 'guest-fault') {
        if (admissionRequest) retireAdmissionRequest(admissionRequest, 'Admission fault');
        generation += 1;
        emptySlot();
        expose('BareFloor', 'This view could not open. Choose a tab to try again.');
        console.warn('[coronatio] view failed to open', { pane: crossingGuest, guest: crossingGuest, kind });
        crossingGuest = null;
        document.documentElement.dataset.immortalFloorFault = kind;
      }
      function holdForAdminAdmission() {
        queuedAdminTab = null;
        adminAdmissionHold = Object.freeze({});
        return adminAdmissionHold;
      }
      function releaseAdminAdmission(hold, admitted) {
        if (!hold || adminAdmissionHold !== hold) return;
        const intent = queuedAdminTab;
        queuedAdminTab = null;
        adminAdmissionHold = null;
        if (admitted && intent && lawfulPaneCandidate(intent.id) === intent.id) void activate(intent.id, intent.options);
      }
      function hasHealthySeatedGuest(id) {
        const activePanes = getPanes().filter(pane => pane.classList.contains('active'));
        const pane = activePanes.length === 1 ? activePanes[0] : null;
        return Boolean(state === 'Seated' && activeGuest === id && pane?.dataset.panePanel === id
          && pane.parentElement === immortalFloorGuestSlot && healthyStructure(pane, id, pane.innerHTML));
      }
      function admissionOwner(xhr) {
        const record = xhr && admissionOwners.get(xhr);
        if (!ownsVisibleAdmission(record) || record.xhr !== xhr || record.target !== record.pane || !record.pane?.isConnected) return null;
        return { guest: record.id, pane: record.pane };
      }
      function isAdmissionRequest(xhr) { return admissionOwner(xhr) !== null; }
      function failAdmission(xhr, kind = 'admission-fault') {
        const record = xhr && admissionOwners.get(xhr);
        if (!record || !admissionOwner(xhr)) return false;
        const coldFault = !activeGuest;
        retireAdmissionRequest(record, kind);
        // activate() owns the cold-versus-refresh decision.  Do not empty the
        // floor here: it may still be showing a healthy outgoing guest.
        return coldFault;
      }
      function adminLost() {
        queuedAdminTab = null;
        window.retireGuestScaffoldSlots?.(null, 'Admin role retired');
        Object.keys(nativePaneContracts).forEach(id => scaffoldRegistry.retire(id, 'Admin role retired'));
        ['stats', 'upload'].forEach(id => window.nativePaneSkeletonFloor?.reset(id, 'guest'));
        const adminOnlyPaneIds = new Set([
          'admin', 'backblaze', 'linker', 'devices',
          ...getTabs().filter(tab => tab.dataset.adminOnly === 'true').map(tab => tab.dataset.pane)
        ]);
        const adminOnly = id => Boolean(id && adminOnlyPaneIds.has(id));
        if (adminOnly(interruptedIntent?.id)) interruptedIntent = null;
        if (adminOnly(activeIntent?.id)) activeIntent = null;
        const activeWasAdminOnly = adminOnly(activeGuest);
        if (adminOnly(crossingGuest)) {
          generation += 1;
          retireAdmissionRequest(admissionRequest, 'Admin role retired');
          crossingGuest = null;
          if (!activeWasAdminOnly && activeGuest) {
            const retainedPane = getPanes().find(pane => pane.dataset.panePanel === activeGuest);
            if (healthyStructure(retainedPane, activeGuest, retainedPane?.innerHTML)) {
              expose('Seated', 'Admin access ended.');
              applyAdminDomState();
              applyTabBarVisibility();
              if (!headerState.isAdmin) reconcileViewportStreamFamily();
              return true;
            }
          }
          emptySlot();
          expose('BareFloor', 'Admin access ended. Choose a permitted tab.');
          return true;
        }
        if (activeWasAdminOnly) {
          generation += 1;
          retireAdmissionRequest(admissionRequest, 'Admin role retired');
          emptySlot();
          crossingGuest = null;
          expose('BareFloor', 'Admin access ended. Choose a permitted tab.');
          return true;
        }
        if (!headerState.isAdmin && state === 'Seated' && activeGuest) reconcileViewportStreamFamily();
        return false;
      }
      document.querySelectorAll('template[data-native-role-skeleton][data-role="admin"]').forEach(template => {
        window.nativePaneSkeletonFloor?.registerRole(template.dataset.nativeRoleSkeleton, 'admin', template.innerHTML);
        template.remove();
      });
      window.nativePaneSkeletonFloor?.ids.forEach(id => {
        const pane = document.querySelector(`[data-pane-panel="${CSS.escape(id)}"]`);
        if (pane) window.nativePaneSkeletonFloor?.register(id, headerState.isAdmin ? 'admin' : 'guest', pane);
      });
      expose('BootFloor');
      return Object.freeze({ activate, fault, holdForAdminAdmission, releaseAdminAdmission, get adminAdmissionHeld() { return adminAdmissionHold !== null; }, hasHealthySeatedGuest, admissionOwner, isAdmissionRequest, failAdmission, adminLost, visibilityChanged, get visibilityEpoch() { return visibilityEpoch; }, get state() { return state; }, get activeGuest() { return activeGuest; } });
    })();
    window.immortalFloor = immortalFloor;
    window.getImmortalFloorState = () => immortalFloor.state;
    function showPane(id, options) { return immortalFloor.activate(id, options); }
    return { immortalFloor, showPane };
};
