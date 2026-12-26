    const adminDiskSnapshotFamily = Object.freeze({ paneId: 'admin', topics: [], snapshotRoutes: ['/api/v1/storage/disk/census'], authClass: 'admin', timeoutMs: 15000 });
    let adminDiskSnapshotOwner = null;
    let adminDiskSnapshotLastGood = null;
    let adminDiskPageHidden = false;
    function applyAdminDomState() {
      if (adminButton) {
        adminButton.dataset.adminState = headerState.isAdmin ? 'logged-in' : 'logged-out';
        adminButton.textContent = headerState.isAdmin ? 'Exit Admin Mode' : 'Enter Admin Mode';
      }
      if (appRoot) appRoot.dataset.adminMode = headerState.isAdmin ? 'true' : 'false';
      if (tabBar) tabBar.dataset.adminMode = headerState.isAdmin ? 'true' : 'false';
      document.querySelectorAll('[data-admin-only]:not([data-admin-only="false"])').forEach(el => {
        el.hidden = !headerState.isAdmin;
        el.setAttribute('aria-hidden', String(!headerState.isAdmin));
      });
      if (!headerState.isAdmin) {
        const tailscaleModal = infoBody.querySelector('[data-modal-kind-body="tailscale"]');
        if (tailscaleModal) setTailscaleModalView(tailscaleModal);
        const status = document.querySelector('[data-indicator="tailscale"]')?.dataset.tailscaleStatus || 'loading';
        hydrateTailscaleModal({ status });
        document.querySelectorAll('[data-upload-history-backdrop], [data-upload-blacklist-backdrop]').forEach(closeUploadModal);
      }
      const vpnModal = infoBody.querySelector('[data-modal-kind-body="openvpn"]');
      if (vpnModal && Boolean(vpnModal.querySelector('[data-vpn-open-view]')) !== headerState.isAdmin) {
        if (!headerState.isAdmin) setVpnModalView(vpnModal);
        if (isInfoModalOpen()) {
          openInfoModal(infoTitle.textContent, 'openvpn');
          if (!headerState.isAdmin) infoBackdrop.querySelector('[data-info-modal-close]')?.focus();
        } else if (!headerState.isAdmin) {
          resetInfoSave('');
          infoBody.innerHTML = modalTemplate('openvpn');
        }
      }
    }
    function retirePrivilegedClientState() {
      window.scaffoldRegistry?.retire('admin', 'Admin role retired');
      window.immortalFloor?.adminLost?.();
      if (window.__coronatioPrivilegedStateRetired !== true) {
        window.__coronatioPrivilegedStateRetired = true;
        window.dispatchEvent(new Event('coronatio:privileged-state-retired'));
      }
    }
    function setAdminMode(value, options = {}) {
      const previousActive = currentActiveTabId();
      const previousAdmin = headerState.isAdmin;
      headerState.isAdmin = Boolean(value);
      if (headerState.isAdmin) window.__coronatioPrivilegedStateRetired = false;
      if (!headerState.isAdmin) {
        retireAdminDiskSnapshot();
        if (previousAdmin) {
          retirePrivilegedClientState();
          invalidateAdminIndicatorModal();
          internetState.publicIp = undefined;
        }
      }
      applyAdminDomState();
      if (previousAdmin && !headerState.isAdmin) setInternetIndicatorState({ status: internetState.status });
      const currentIndicatorKind = infoBody.querySelector('[data-modal-kind-body]')?.dataset.modalKindBody;
      if (previousAdmin !== headerState.isAdmin && isInfoModalOpen() && infoBody.querySelector('[data-indicator-fragment]')) {
        openInfoModal(infoTitle.textContent, currentIndicatorKind);
      }
      if (previousAdmin !== headerState.isAdmin && isInfoModalOpen() && ['power-meter', 'tailscale', 'internet', 'services'].includes(currentIndicatorKind)) {
        if (!headerState.isAdmin && currentIndicatorKind === 'power-meter') cancelPowerCalibrationEditing();
        openInfoModal(infoTitle.textContent, currentIndicatorKind);
      }
      if (headerState.isAdmin) void upgradeOpenStreams();
      else void downgradeOpenStreams();
      if (options.boot) return Promise.resolve(true);
      if (headerState.isAdmin && options.admission) return AdminChromeProjection(previousActive, options.hold);
      return refreshTabBar(previousActive).then(selectedTab => {
        refreshElementFragment('stats');
        if (!headerState.isAdmin && (!sessionLawfulTab(selectedTab)
            || window.immortalFloor?.state !== 'Seated'
            || window.immortalFloor?.activeGuest !== selectedTab)) void runFavoriteLadder({ startAt: 1 });
        return true;
      });
    }
    let adminClients = null;
    let adminClientLoad = null;
    function loadAdminClientBundle(path) {
      if (typeof path !== 'string' || !/^\/static\/crown\/admin\.[a-f0-9]{16}\.js$/.test(path)) {
        throw new Error('Admin client asset path is missing or invalid');
      }
      if (adminClientLoad) return adminClientLoad;
      adminClientLoad = new Promise((resolve, reject) => {
        const script = document.createElement('script');
        script.src = new URL(path, location.origin).href;
        const cleanup = () => {
          clearTimeout(timeout);
          script.onload = null;
          script.onerror = null;
          script.remove();
        };
        const loadFailed = () => {
          cleanup();
          adminClientLoad = null;
          reject(new Error('Admin client asset did not load'));
        };
        const timeout = setTimeout(loadFailed, 8000);
        script.onerror = loadFailed;
        script.onload = () => {
          const install = script.installCrownAdminClients;
          cleanup();
          if (typeof install !== 'function') {
            adminClientLoad = null;
            reject(new Error('Admin client asset did not register'));
            return;
          }
          try {
            adminClients = install({
              caduceusReceiptMatchesPath, caduceusStaffReceiptSchema, canonicalNetworkNoteMac,
              closeCrownDialog, currentAttendance: () => coronatioAttendanceRuntime.currentAttendance,
              headerState: { get isAdmin() { return headerState.isAdmin; } }, morphLivePane,
              identityLastActivityView, networkRosterPrivacy, networkRosterValue, openCrownDialog, openOwnedCrownDialog,
              scaffoldReadProjectionAllowed, scaffoldRegistry, showCoronatioToast,
              switchScopedTabs, viewportFamilyAdmitted,
            });
            resolve();
          } catch (error) {
            // Installation may already have attached listeners; never rerun it in this document.
            reject(error);
          }
        };
        document.head.appendChild(script);
      });
      return adminClientLoad;
    }
    let adminDocumentPatchPendingHydration = false;
    function captureAdminDocumentSkeletons(root) {
      ['admin', 'backblaze', 'devices'].forEach(id => {
        const pane = [...root.children].find(node => node instanceof HTMLElement
          && node.dataset.panePanel === id
          && node.hasAttribute('data-admin-document-patch-owned'));
        if (pane) window.nativePaneSkeletonFloor?.register(id, 'admin', pane);
      });
      root.querySelectorAll('template[data-admin-document-patch-owned][data-native-role-skeleton][data-role="admin"]').forEach(template => {
        window.nativePaneSkeletonFloor?.registerRole(template.dataset.nativeRoleSkeleton, 'admin', template.innerHTML);
        template.remove();
      });
    }
    function retireAdminDocumentSkeletons() {
      ['admin', 'backblaze', 'devices'].forEach(id => window.nativePaneSkeletonFloor?.retire(id));
      ['upload', 'stats'].forEach(id => window.nativePaneSkeletonFloor?.retire(id, 'admin'));
    }
    async function installAdminDocumentPatch(patch, tabsHtml, attendance, isCurrent) {
      if (typeof patch !== 'string' || typeof tabsHtml !== 'string' || !immortalFloorGuestSlot) return false;
      const template = document.createElement('template');
      template.innerHTML = patch;
      const children = [...template.content.children];
      const marker = children.find(node => node.matches('[data-admin-document-patch="true"]'));
      const paneIds = ['admin', 'backblaze', 'linker', 'devices'];
      const panesToInstall = children.filter(node => node.matches('[data-admin-document-patch-owned][data-pane-panel]'));
      const roleTemplates = children.filter(node => node.matches('template[data-admin-document-patch-owned][data-native-role-skeleton][data-role="admin"]'));
      const installedIds = new Set(panesToInstall.map(node => node.dataset.panePanel));
      const roleIds = new Set(roleTemplates.map(node => node.dataset.nativeRoleSkeleton));
      if (!marker || panesToInstall.length !== paneIds.length || paneIds.some(id => !installedIds.has(id))
          || roleTemplates.length !== 2 || ['upload', 'stats'].some(id => !roleIds.has(id))) return false;
      await loadAdminClientBundle(marker.dataset.crownAdminJs);
      if (!isCurrent()) return false;
      coronatioAttendanceRuntime.currentAttendance = attendance;
      immortalFloorGuestSlot.querySelectorAll('[data-admin-document-patch-owned], [data-admin-document-patch="true"]').forEach(node => node.remove());
      marker.setAttribute('data-admin-document-patch-owned', 'true');
      immortalFloorGuestSlot.appendChild(marker);
      [...panesToInstall, ...roleTemplates].forEach(node => {
        node.setAttribute('data-admin-document-patch-owned', 'true');
        immortalFloorGuestSlot.appendChild(node);
      });
      captureAdminDocumentSkeletons(immortalFloorGuestSlot);
      panes = [...document.querySelectorAll('[data-pane-panel]')];
      adminDocumentPatchPendingHydration = true;
      // The admin bar arrives with the server's default tab selected; the tab the visitor stands on stays selected.
      const activeBeforePatch = currentActiveTabId();
      replaceTabBar(tabsHtml);
      if (tabs.some(tab => tab.dataset.pane === activeBeforePatch)) {
        tabs.forEach(tab => { const active = tab.dataset.pane === activeBeforePatch; tab.setAttribute('aria-selected', String(active)); tab.classList.toggle('active', active); });
        applyTabBarVisibility();
      }
      return true;
    }
    function removeAdminDocumentPatch() {
      retireAdminDiskSnapshot();
      if (document.querySelector('[data-admin-document-patch-owned], [data-admin-document-patch="true"]')
          || window.immortalFloor?.activeGuest === 'admin' || headerState.isAdmin) retirePrivilegedClientState();
      document.querySelectorAll('[data-admin-document-patch-owned], [data-admin-document-patch="true"]').forEach(node => node.remove());
      retireAdminDocumentSkeletons();
      panes = [...document.querySelectorAll('[data-pane-panel]')];
      adminDocumentPatchPendingHydration = false;
    }
    async function clearAdminMode() {
      try {
        await downgradeOpenStreams();
        if (coronatioAttendanceRuntime.currentAttendance) await fetch('/api/v1/attendance/invalidate', { method: 'POST', cache: 'no-store' });
      } catch (_) {
        // Browser projection still becomes guest when the clear route is unavailable.
      } finally {
        coronatioAttendanceRuntime.currentAttendance = null;
        removeAdminDocumentPatch();
        setAdminMode(false);
      }
    }
    async function bootstrapAdminMode() {
      // A document is always born GUEST. No cookie, refresh, or prior document may restore attendance.
      setAdminMode(false, { boot: true });
    }
    let pinDialogGeneration = 0;
    function openPinModal(mode, opener = document.activeElement) {
      if (!(modalBackdrop instanceof HTMLDialogElement) || modalBackdrop.open) return;
      pinDialogGeneration++;
      modalMode = mode;
      modalTitle.textContent = mode === 'change' ? 'Change Admin PIN' : 'Enter Admin Mode';
      modalBackdrop.querySelector('[data-pin-enter-panel]').hidden = mode === 'change';
      modalBackdrop.querySelector('[data-pin-change-panel]').hidden = mode !== 'change';
      const enterForm = modalBackdrop.querySelector('[data-pin-enter-form]');
      const changeForm = modalBackdrop.querySelector('[data-pin-change-form]');
      enterForm.querySelectorAll('input').forEach(input => { input.disabled = mode === 'change'; });
      changeForm.querySelectorAll('input').forEach(input => { input.disabled = mode !== 'change'; });
      modalMessage.textContent = '';
      [currentPinInput, changeCurrentPinInput, newPinInput, confirmPinInput].forEach(input => { input.value = ''; });
      openOwnedCrownDialog(modalBackdrop, closePinModal, opener);
      (mode === 'change' ? changeCurrentPinInput : currentPinInput).focus();
    }
    function closePinModal(options) {
      pinDialogGeneration++;
      [currentPinInput, changeCurrentPinInput, newPinInput, confirmPinInput].forEach(input => { input.value = ''; });
      modalMessage.textContent = '';
      closeCrownDialog(modalBackdrop, options);
    }
    function handleExpiredAttendance(expiredToken = null) {
      if (expiredToken && coronatioAttendanceRuntime.currentAttendance && expiredToken !== coronatioAttendanceRuntime.currentAttendance) return;
      if (!headerState.isAdmin && !coronatioAttendanceRuntime.currentAttendance) return;
      coronatioAttendanceRuntime.currentAttendance = null;
      removeAdminDocumentPatch();
      void setAdminMode(false).catch(() => {});
      showCoronatioToast('Admin session expired — re-enter PIN', 'error');
      if (modalBackdrop.open && modalMode !== 'enter') closePinModal();
      openPinModal('enter');
    }
    coronatioAttendanceRuntime.onExpiredAttendance = handleExpiredAttendance;
    if (!coronatioAttendanceRuntime.expiredAttendanceListener) {
      coronatioAttendanceRuntime.expiredAttendanceListener = event => coronatioAttendanceRuntime.onExpiredAttendance?.(coronatioAttendanceRuntime.htmxExpiryRequests?.get(event.target)?.token || null);
      document.body.addEventListener('coronatio:attendance-expired', coronatioAttendanceRuntime.expiredAttendanceListener);
    }
    function indicatorAdminSection(inner) {
      return headerState.isAdmin ? `<div data-admin-only data-admin-surface="indicator-modal" data-admin-enhanced="true">${inner}</div>` : '';
    }
    __INDICATOR_MODAL_REGISTRY__
    function indicatorModalTemplate(kind) {
      const render = indicatorModalTemplates[kind];
      return render ? render() : '';
    }
    function modalTemplate(kind) {
      const indicator = indicatorModalTemplate(kind);
      if (indicator) return indicator;
      return '';
    }
    function internetStatusModalText() {
      if (internetState.status === 'connected') return 'Connected';
      if (internetState.status === 'disconnected') return 'Disconnected';
      if (internetState.status === 'error' || internetState.status === 'unavailable') return 'Unavailable';
      return 'Checking…';
    }
    function internetSpeedValue(value) {
      return typeof value === 'number' && Number.isFinite(value)
        ? String(value)
        : (typeof value === 'string' && value.trim() ? value : '—');
    }
    function renderInternetModalSeats(modal = infoBody.querySelector('[data-modal-kind-body="internet"]')) {
      if (!modal) return;
      const connection = modal.querySelector('[data-internet-connection]');
      if (connection) {
        const mark = connection.querySelector('.ui-status-mark');
        const word = mark?.querySelector('.ui-status-mark__word');
        if (mark) mark.dataset.tone = internetState.status === 'connected' ? 'good' : (['disconnected', 'error', 'unavailable'].includes(internetState.status) ? 'stopped' : 'idle');
        if (word) word.textContent = internetStatusModalText();
      }
      const detail = modal.querySelector('[data-internet-detail]');
      if (detail) detail.textContent = [headerState.isAdmin && internetState.publicIp ? internetState.publicIp : '', internetState.firstMissingSignal || ''].filter(Boolean).join(' · ');
      const results = internetState.speedTestResults;
      const loading = internetState.isSpeedTesting;
      for (const [selector, key] of [
        ['[data-internet-download]', 'download'],
        ['[data-internet-upload]', 'upload'],
        ['[data-internet-latency]', 'latency']
      ]) {
        const reading = modal.querySelector(selector);
        if (reading) reading.textContent = loading ? 'Running…' : internetSpeedValue(results?.[key]);
      }
      const error = modal.querySelector('[data-internet-speed-error]');
      if (error) {
        const words = error.querySelector('.ui-result-line__words');
        if (words) words.textContent = internetState.speedTestError || '';
        error.hidden = !internetState.speedTestError;
      }
    }
    function setInternetIndicatorState(data) {
      if (!data) return;
      internetState.status = data.status || 'unavailable';
      internetState.publicIp = headerState.isAdmin && typeof data.publicIp === 'string' ? data.publicIp : undefined;
      internetState.firstMissingSignal = readSignal(data, 'firstMissingSignal', 'first_missing_signal');
      if (internetIndicator) {
        internetIndicator.classList.remove('ok', 'warn', 'error', 'loading');
        if (internetState.status === 'connected') internetIndicator.classList.add('ok');
        else if (internetState.status === 'disconnected' || internetState.status === 'error' || internetState.status === 'unavailable') internetIndicator.classList.add('error');
        else internetIndicator.classList.add('loading');
        const title = internetState.status === 'loading' ? 'Checking internet connection...' : (headerState.isAdmin && internetState.publicIp ? `Internet: ${internetState.status} (${internetState.publicIp})` : `Internet: ${internetState.status}`);
        internetIndicator.title = internetState.firstMissingSignal ? `${title} · ${internetState.firstMissingSignal}` : title;
        internetIndicator.setAttribute('aria-label', internetState.status === 'loading' ? 'Checking Internet Status' : 'Internet Status ' + internetState.status);
      }
      const modalStatus = infoBody.querySelector('[data-modal-kind-body="internet"] [data-modal-status][data-route-read="/api/status"]');
      if (modalStatus) {
        modalStatus.textContent = internetStatusModalText();
        modalStatus.classList.remove('loading', 'connected', 'disconnected', 'error', 'unavailable');
        modalStatus.classList.add(internetState.status);
      }
      renderInternetModalSeats();
    }
    function setServicesIndicatorState(data) {
      const button = document.querySelector('[data-indicator="services"]');
      if (!button) return;
      const status = data?.status || 'unavailable';
      button.classList.remove('loading', 'ok', 'warn', 'error');
      const indicatorClass = status === 'up' ? 'ok' : (status === 'partial' || status === 'unknown' ? 'warn' : (status === 'unavailable' || status === 'down' ? 'error' : 'loading'));
      button.classList.add(indicatorClass);
      const signal = readSignal(data, 'firstMissingSignal');
      button.title = status === 'unavailable' ? `Services status unavailable${signal ? ': ' + signal : ''}` : `Services: ${status}${signal ? ' · ' + signal : ''}`;
      button.setAttribute('aria-label', 'Services Status ' + status);
    }
    let infoModalGeneration = 0;
    function isInfoModalOpen() {
      return infoBackdrop.open;
    }
    function infoSaveFor(modal, selector) {
      if (!modal || infoBody.querySelector('[data-modal-kind-body]') !== modal) return null;
      return infoBackdrop.querySelector(selector);
    }
    function resetInfoSave(kind) {
      const old = infoBackdrop.querySelector('[data-info-modal-save]');
      if (!old) return;
      const save = old.cloneNode(false);
      save.disabled = true;
      save.hidden = true;
      old.replaceWith(save);
    }
    function clearTransmissionSecrets(root = infoBody) {
      root.querySelectorAll('[data-transmission-password], [data-transmission-username], [data-vpn-login] input[name="username"], [data-vpn-login] input[name="password"], [data-authkey-input]').forEach(input => { input.value = ''; });
    }
    let vpnModalViewRevision = 0;
    function setVpnModalView(modal, view = 'overview') {
      const sections = [...modal.querySelectorAll('[data-vpn-view]')];
      const next = headerState.isAdmin ? view : 'overview';
      const active = sections.find(section => section.dataset.vpnView === next) || sections[0];
      sections.forEach(section => { section.hidden = section !== active; });
      vpnModalViewRevision += 1;
      clearTransmissionSecrets(modal);
      modal.querySelectorAll('[data-modal-output]').forEach(output => { output.textContent = ''; output.hidden = true; });
      return active;
    }
    function invalidateAdminIndicatorModal() {
      infoModalGeneration += 1;
      const powerModal = infoBody.querySelector('[data-modal-kind-body="power-meter"]');
      if (powerModal) setPowerModalView(powerModal);
      else cancelPowerCalibrationEditing();
      clearTransmissionSecrets();
      resetInfoSave('');
    }
    function modalResponseIsCurrent(generation, expectedModal, expectedAdmin) {
      return generation === infoModalGeneration &&
        headerState.isAdmin === expectedAdmin &&
        isInfoModalOpen() &&
        expectedModal instanceof Element &&
        infoBody.querySelector('[data-modal-kind-body]') === expectedModal;
    }
    function setVpnIndicatorState(data, stateOverride = null) {
      const button = document.querySelector('[data-indicator="openvpn"]');
      if (!button) return;
      const valid = ['running', 'stopped'].includes(data?.vpnStatus) && ['running', 'stopped'].includes(data?.transmissionStatus);
      const state = ['ok', 'warn', 'error'].includes(stateOverride) ? stateOverride : (data?.status === 'available' && valid
        ? (data.vpnStatus === 'running' && data.transmissionStatus === 'running' ? 'ok' : (data.vpnStatus === 'running' || data.transmissionStatus === 'running' ? 'warn' : 'error'))
        : 'unavailable');
      button.classList.remove('loading', 'ok', 'warn', 'error');
      button.classList.add(state === 'unavailable' ? 'error' : state);
      button.dataset.indicatorState = state;
      const label = state === 'unavailable' ? 'VPN & Transmission status unavailable' : `VPN & Transmission ${state}`;
      button.title = label;
      button.setAttribute('aria-label', label);
    }
    function paintStatusMark(node, word, markTone, tileTone, tileSelector) {
      if (!node) return;
      const wordNode = node.querySelector('.ui-status-mark__word');
      if (wordNode) wordNode.textContent = word;
      node.dataset.tone = markTone;
      const tile = node.closest(tileSelector);
      if (tile) tile.dataset.tone = tileTone;
    }
    function hydrateTransmissionModal(data, modal = infoBody.querySelector('[data-modal-kind-body="openvpn"]')) {
      if (!modal) return;
      setVpnIndicatorState(data, data?.indicatorState);
      const combined = modal.querySelector('[data-vpn-combined-detail]');
      if (combined) {
        const vpn = data?.vpnStatus, transmission = data?.transmissionStatus;
        const known = ['running', 'stopped'].includes(vpn) && ['running', 'stopped'].includes(transmission);
        const both = vpn === 'running' && transmission === 'running';
        const off = vpn === 'stopped' && transmission === 'stopped';
        paintStatusMark(modal.querySelector('[data-modal-status]'),
          !known ? 'Unavailable' : both ? 'Running' : off ? 'Off' : 'Partly running',
          !known ? 'stopped' : both ? 'good' : off ? 'idle' : 'moving',
          !known ? 'error' : both ? 'success' : off ? 'muted' : 'warning', '[data-vpn-status-tile]');
        const part = value => value === 'running' ? 'on' : value === 'stopped' ? 'off' : 'unavailable';
        combined.textContent = `VPN ${part(vpn)} · Transmission ${part(transmission)}`;
        return;
      }
      for (const [selector, status] of [
        ['[data-modal-status]', data?.vpnStatus],
        ['[data-modal-secondary-status]', data?.transmissionStatus]
      ]) {
        const node = modal.querySelector(selector);
        paintStatusMark(node, status === 'running' ? 'Running' : (status === 'stopped' ? 'Off' : 'Unavailable'),
          status === 'running' ? 'good' : (status === 'stopped' ? 'idle' : 'stopped'),
          status === 'running' ? 'success' : (status === 'stopped' ? 'muted' : 'error'), '[data-vpn-status-tile]');
      }
    }
    function setVpnSummary(modal, view, text) {
      const summary = modal.querySelector(`[data-vpn-summary="${view}"]`);
      if (summary) summary.textContent = text;
    }
    function updateVpnProviderSummary(modal) {
      const protocol = modal.dataset.vpnProtocolSummary || '';
      const piaKey = modal.dataset.vpnPiaKeySummary || '';
      const parts = [protocol, piaKey].filter(Boolean);
      if (parts.length) setVpnSummary(modal, 'provider', parts.join(' · '));
    }
    function renderTransmissionKeyPresence(modal, data) {
      const presence = data?.presence || {};
      for (const service of ['pia', 'transmission']) {
        const value = presence[service];
        const shortState = value === true ? 'Key set' : (value === false ? 'Not set' : 'Unavailable');
        const notice = value === true
          ? 'Already configured — entering new credentials will overwrite the existing key.'
          : (value === false
            ? 'Not configured yet — enter credentials to set up.'
            : 'Key status unavailable.');
        const node = modal.querySelector(`[data-transmission-key-presence="${service}"]`);
        if (node) node.textContent = notice;
        const badge = modal.querySelector(`[data-transmission-key-badge="${service}"]`);
        if (badge) {
          badge.textContent = value === true ? 'Set' : (value === false ? 'Not set' : 'Unavailable');
          const tile = badge.closest('.ui-secret-tile');
          if (tile) tile.dataset.state = value === true ? 'ok' : (value === false ? 'unset' : 'error');
        }
        if (service === 'pia') {
          modal.dataset.vpnPiaKeySummary = shortState;
        } else {
          setVpnSummary(modal, 'transmission', shortState);
        }
      }
      updateVpnProviderSummary(modal);
    }
    const transmissionServiceStates = new WeakMap();
    let transmissionServiceReadRevision = 0;
    function applyTransmissionServiceButtons(modal, state) {
      const busy = transmissionServiceBusy();
      for (const [action, reached] of [
        ['start', state?.active === true], ['stop', state?.active === false],
        ['enable', state?.enabled === true], ['disable', state?.enabled === false]
      ]) {
        const button = modal.querySelector(`[data-service-action="${action}"]`);
        const known = action === 'start' || action === 'stop'
          ? typeof state?.active === 'boolean'
          : typeof state?.enabled === 'boolean';
        if (button) button.disabled = busy || !headerState.isAdmin || !known || reached || button.classList.contains('pending-operation');
      }
      const save = modal.querySelector('[data-vpn-settings-save]');
      const protocol = modal.querySelector('[data-vpn-protocol]');
      if (save) save.disabled = busy || !headerState.isAdmin || !vpnProtocolLabel(protocol?.value);
      syncIndicatorSwitches(modal, 'vpn');
    }
    function renderTransmissionServiceStatus(modal, data) {
      const successful = (data?.ok === true || data?.success === true) && data?.success !== false && data?.ok !== false;
      if (successful) {
        const state = {};
        if (typeof data.active === 'boolean') state.active = data.active;
        if (typeof data.enabled === 'boolean') state.enabled = data.enabled;
        transmissionServiceStates.set(modal, state);
        applyTransmissionServiceButtons(modal, state);
      } else {
        transmissionServiceStates.set(modal, {});
        applyTransmissionServiceButtons(modal, {});
      }
      const state = transmissionServiceStates.get(modal) || {};
      const activeKnown = successful && typeof state.active === 'boolean';
      const enabledKnown = successful && typeof state.enabled === 'boolean';
      syncIndicatorSwitch(modal, 'vpn', 'connected', activeKnown ? state.active : null, activeKnown);
      syncIndicatorSwitch(modal, 'vpn', 'enabled', enabledKnown ? state.enabled : null, enabledKnown);
      const bootDetail = modal.querySelector('[data-vpn-boot-detail]');
      if (bootDetail) bootDetail.textContent = !enabledKnown ? 'Not available' : state.enabled
        ? 'Turns itself back on after a restart.' : "You'll turn it on yourself after a restart.";
      const bootTile = modal.querySelector('[data-vpn-boot-tile]');
      if (bootTile) bootTile.dataset.tone = !enabledKnown ? 'error' : state.enabled ? 'success' : 'muted';
    }
    function vpnProtocolLabel(value) {
      return value === 'openvpn' ? 'OpenVPN' : (value === 'wireguard' ? 'WireGuard' : '');
    }
    function renderTransmissionVpnSettings(modal, data) {
      const value = data?.ok === true ? data.vpn?.protocol : null;
      const label = vpnProtocolLabel(value);
      const protocol = modal.querySelector('[data-vpn-protocol]');
      if (protocol) {
        protocol.value = label ? value : '';
        protocol.disabled = transmissionServiceBusy() || !headerState.isAdmin;
      }
      const save = modal.querySelector('[data-vpn-settings-save]');
      if (save) save.disabled = transmissionServiceBusy() || !headerState.isAdmin || !label;
      const summary = label ? `PIA · ${label}` : 'Protocol unavailable';
      modal.dataset.vpnProtocolSummary = summary;
      setVpnSummary(modal, 'settings', summary);
      updateVpnProviderSummary(modal);
    }
    async function hydrateTransmissionAdminReads(generation, modal, includeSettings = true) {
      if (!headerState.isAdmin || !modal) return;
      const isCurrent = () => modalResponseIsCurrent(generation, modal, true);
      const serviceReadRevision = ++transmissionServiceReadRevision;
      const renderCurrentServiceStatus = (modal, data) => {
        // A pre-action status read must not overwrite the action's newer state.
        if (serviceReadRevision === transmissionServiceReadRevision) renderTransmissionServiceStatus(modal, data);
      };
      const read = async (route, options, render) => {
        let data = null;
        try {
          // The document's decorated fetch carries both Caduceus attendance headers.
          const response = await fetch(route, { ...options, cache: 'no-store' });
          if (response.ok) data = await response.json();
        } catch (_) { /* This read is unavailable without affecting its siblings. */ }
        if (isCurrent()) render(modal, data);
      };
      const reads = [
        read('/api/transmission/keys', {}, renderTransmissionKeyPresence),
        read('/api/service/control', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ service: 'transmissionVPN', action: 'status' }) }, renderCurrentServiceStatus)
      ];
      const renderCurrentVpnSettings = (modal, data) => {
        if (serviceReadRevision === transmissionServiceReadRevision) renderTransmissionVpnSettings(modal, data);
      };
      if (includeSettings) reads.push(read('/api/v1/transmission/vpn/settings', {}, renderCurrentVpnSettings));
      await Promise.all(reads);
    }
    function readSignal(data, ...keys) {
      for (const key of keys) {
        const value = data?.[key];
        if (typeof value === 'string' && value.trim() && value !== 'none') return value;
      }
      return '';
    }
    function unavailableReadData(data, fallback) {
      return {
        ok: false,
        success: false,
        status: 'unavailable',
        firstMissingSignal: readSignal(data, 'firstMissingSignal', 'first_missing_signal') || fallback
      };
    }
    function unavailablePowerUsage(data, fallback, firstMissingSignal = '') {
      const unavailable = unavailableReadData(data, fallback);
      if (firstMissingSignal) unavailable.firstMissingSignal = firstMissingSignal;
      const factor = data?.calibration;
      unavailable.calibration = validPowerFactor(factor)
        ? factor
        : powerState.calibrationFactor;
      unavailable.historyFirstMissingSignal = readSignal(data, 'historyFirstMissingSignal', 'history_first_missing_signal') || unavailable.firstMissingSignal;
      return unavailable;
    }
    function routeUnavailableSignal(route) {
      return ({
        '/api/status': 'internet-status-unavailable',
        '/api/status/tailscale': 'tailscale-status-unavailable',
        '/api/status/tailscale/config': 'tailscale-config-unavailable',
        '/api/status/vpn/pia': 'vpn-status-unavailable',
        '/api/status/services': 'services-status-unavailable',
        '/api/status/power/usage': 'power-usage-unavailable'
      })[route] || 'status-read-unavailable';
    }
    function routeReadWasRefused(response, data) {
      return !response.ok || !data || typeof data !== 'object' || Array.isArray(data) || data?.ok === false || data?.success === false || data?.refused === true;
    }
    function routeReadLabel(route, data) {
      const ok = data && (data.ok === true || data.success === true);
      const signal = readSignal(data, 'firstMissingSignal', 'first_missing_signal');
      const missing = signal ? ' · ' + signal : '';
      if (route === '/api/status') {
        setInternetIndicatorState(data);
        return internetStatusModalText();
      }
      if (route === '/api/status/tailscale') return tailscaleStatusText(tailscaleStatusClass(data));
      if (route === '/api/status/services') return ok ? 'Services status: ' + String(data.status || 'unavailable') + missing : (signal || 'Services status unavailable');
      if (route.includes('power')) return typeof data?.current === 'number' && Number.isFinite(data.current) ? formatPowerWatts(data.current) + ' W' : (signal || 'Power readback unavailable');
      return ok ? 'Internet status: ' + String(data.status || 'unavailable') + missing : (signal || 'Internet status unavailable');
    }
    const powerState = { usage: null, calibrationFactor: 1, defaultFactor: null, processor: '', known: false, overridden: false, minimum: null, maximum: null, calibrationReadbackConfirmed: false, previewFactor: null, previewInvalid: false, usageSignal: '', historySignal: '', calibrationSignal: '' };
    let powerCalibrationRevision = 0;
    let powerSaveQueuedFactor = null;
    let powerSaveRunner = null;
    let powerSaveController = null;
    let powerSaveEpoch = 0;
    let powerResetPending = false;
    function powerRangeKnown() {
      return Number.isFinite(powerState.minimum) && Number.isFinite(powerState.maximum) && powerState.minimum <= powerState.maximum;
    }
    function validPowerFactor(factor) {
      return typeof factor === 'number' && Number.isFinite(factor) && (!powerRangeKnown() || (factor >= powerState.minimum && factor <= powerState.maximum));
    }
    function powerFactorInvalidMessage() {
      return powerRangeKnown() ? `Enter a finite factor from ${String(powerState.minimum)} to ${String(powerState.maximum)}.` : 'Enter a finite factor.';
    }
    function currentPowerFactor() {
      const factor = powerState.calibrationFactor;
      return validPowerFactor(factor) ? factor : 1;
    }
    function formatPowerWatts(rawWatts, factor = currentPowerFactor()) {
      return typeof rawWatts === 'number' && Number.isFinite(rawWatts) ? (rawWatts * factor).toFixed(1) : 'unavailable';
    }
    function calibratedPowerValue(rawWatts) {
      return typeof rawWatts === 'number' && Number.isFinite(rawWatts) ? rawWatts * currentPowerFactor() : null;
    }
    function powerStatusColor(displayWatts) {
      if (displayWatts < 1) return 'var(--statusUp)';
      if (displayWatts < 5) return 'var(--statusPartial)';
      return 'var(--statusDown)';
    }
    function powerIndicatorState(displayWatts) {
      if (displayWatts === null) return powerState.usage === null ? 'loading' : 'error';
      return displayWatts < 1 ? 'ok' : (displayWatts < 5 ? 'warn' : 'error');
    }
    function setPowerUsage(data) {
      if (!data || typeof data !== 'object') return;
      powerState.usage = data;
      powerState.usageSignal = readSignal(data, 'firstMissingSignal');
      powerState.historySignal = readSignal(data, 'historyFirstMissingSignal');
      const factor = data.calibration;
      if (!powerState.calibrationReadbackConfirmed && !powerState.previewInvalid && powerState.previewFactor === null && validPowerFactor(factor)) {
        powerState.calibrationFactor = factor;
      }
      hydratePowerIndicator();
      if (isInfoModalOpen() && infoBody.querySelector('[data-modal-kind-body="power-meter"]')) renderPowerModal();
    }
    function hydratePowerIndicator() {
      const button = document.querySelector('[data-indicator="power-meter"]');
      const number = button?.querySelector('.power-value-small-number');
      if (!button || !number) return;
      const current = powerState.usage?.current;
      const display = calibratedPowerValue(current);
      number.textContent = display === null ? '—' : display.toFixed(1);
      button.classList.remove('ok', 'warn', 'error', 'loading');
      const state = powerIndicatorState(display);
      button.classList.add(state);
      const color = display === null ? 'var(--statusUnknown)' : powerStatusColor(display);
      button.style.color = color;
      button.querySelector('.indicator-icon')?.style.setProperty('color', color);
      button.querySelector('.power-value-small')?.style.setProperty('color', color);
      const signal = readSignal(powerState.usage, 'firstMissingSignal');
      button.title = display === null ? `Power readback unavailable${signal ? ': ' + signal : ''}` : `Power: ${display.toFixed(1)}W`;
      button.setAttribute('aria-label', display === null ? 'Power readback unavailable' : `Power Usage ${display.toFixed(1)} Watts`);
    }
    function powerTimestamp(data = powerState.usage) {
      const value = data?.timestamp ?? data?.ts;
      return typeof value === 'string' || typeof value === 'number' ? String(value) : '';
    }
    function renderPowerModal() {
      const modal = infoBody.querySelector('[data-modal-kind-body="power-meter"]');
      if (!modal) return;
      const factor = currentPowerFactor();
      for (const key of ['current', '5', '30', '60']) {
        const raw = key === 'current' ? powerState.usage?.current : powerState.usage?.averages?.[`${key}s`];
        const node = modal.querySelector(`[data-power-reading="${key}"]`);
        if (node) node.textContent = typeof raw === 'number' && Number.isFinite(raw) ? (raw * factor).toFixed(1) : '—';
      }
      const summary = modal.querySelector('[data-power-settings-summary]');
      if (summary) summary.textContent = `CPU ×${factor.toFixed(2)}`;
      const source = modal.querySelector('[data-power-source]');
      if (source) source.textContent = powerCalibrationSource({ factor: powerState.calibrationFactor, default: powerState.defaultFactor, overridden: powerState.overridden });
      syncPowerCalibrationMeta(modal);
      const chart = modal.querySelector('[data-power-chart]');
      const history = Array.isArray(powerState.usage?.historical) ? powerState.usage.historical : [];
      const scaledHistorical = history.filter(value => typeof value === 'number' && Number.isFinite(value)).map(value => value * factor);
      window.CrownLineChart?.render(chart, scaledHistorical, { xStart: '-60s', xMid: '-30s', xEnd: 'now' });
    }
    function setPowerModalView(modal, view = 'overview') {
      if (!modal) return null;
      const sections = [...modal.querySelectorAll('[data-power-view]')];
      const next = headerState.isAdmin ? view : 'overview';
      const active = sections.find(section => section.dataset.powerView === next) || sections[0];
      sections.forEach(section => { section.hidden = section !== active; });
      if (next === 'overview') {
        cancelPowerCalibrationEditing();
        syncPowerCalibrationControls(modal, powerState.calibrationFactor);
        setPowerCalibrationStatus(modal, '');
      }
      return active;
    }
    function powerModalIsCurrent(generation, modal, expectedAdmin = headerState.isAdmin) {
      return headerState.isAdmin === expectedAdmin && modalResponseIsCurrent(generation, modal, expectedAdmin) && modal.dataset.modalKindBody === 'power-meter';
    }
    function setPowerCalibrationStatus(modal, message, kind = '') {
      if (!(modal instanceof Element) || !modal.isConnected) return;
      const node = modal.querySelector('[data-power-calibration-status]');
      if (node) { node.textContent = message; node.dataset.state = kind; }
    }
    function updatePowerCalibrationMeta(data, replace = false) {
      const defaultFactor = validPowerFactor(data?.default) ? data.default : null;
      const processor = typeof data?.processor === 'string' ? data.processor : null;
      if (replace || defaultFactor !== null) powerState.defaultFactor = defaultFactor;
      if (replace || processor !== null) powerState.processor = processor ?? '';
      if (typeof data?.known === 'boolean') powerState.known = data.known;
      else if (replace) powerState.known = null;
      if (typeof data?.overridden === 'boolean') powerState.overridden = data.overridden;
      else if (replace) powerState.overridden = null;
    }
    function confirmsProcessorPowerDefault(data) {
      return data?.overridden === false && validPowerFactor(data.factor) && data.factor === data.default;
    }
    function powerCalibrationSource(data) {
      if (data?.overridden === true) return 'Custom override';
      return confirmsProcessorPowerDefault(data) ? 'Processor default' : 'Unconfirmed';
    }
    function syncPowerCalibrationMeta(modal) {
      const processor = modal.querySelector('[data-power-processor]');
      const knownDefault = modal.querySelector('[data-power-default]');
      const reset = modal.querySelector('[data-power-factor-reset]');
      const defaultLabel = Number.isFinite(powerState.defaultFactor) ? `×${powerState.defaultFactor.toFixed(2)}` : '';
      if (processor) processor.textContent = powerState.processor || 'Unavailable';
      if (knownDefault) knownDefault.textContent = defaultLabel ? `Default ${defaultLabel}${powerState.known === false ? ' (no table entry)' : ''}` : 'Default —';
      if (reset) {
        reset.textContent = defaultLabel ? `Reset (${defaultLabel})` : 'Reset';
        reset.disabled = !headerState.isAdmin || !defaultLabel || powerResetPending;
      }
    }
    function syncPowerCalibrationControls(modal, factor = currentPowerFactor(), updateValue = true) {
      const number = modal?.querySelector('[data-power-factor-number]');
      if (number) {
        number.disabled = powerResetPending;
        number.min = String(powerRangeKnown() ? powerState.minimum : 0.1);
        number.max = String(powerRangeKnown() ? powerState.maximum : 10.0);
        if (updateValue) number.value = String(factor);
      }
      const save = modal?.querySelector('[data-power-save-cpu]');
      if (save) save.disabled = !headerState.isAdmin || powerResetPending || powerState.previewInvalid;
    }
    function wirePowerCalibrationControls(generation, modal) {
      if (!headerState.isAdmin || !modal) return;
      const number = modal.querySelector('[data-power-factor-number]');
      const reset = modal.querySelector('[data-power-factor-reset]');
      const save = modal.querySelector('[data-power-save-cpu]');
      syncPowerCalibrationControls(modal, powerState.calibrationFactor);
      number?.addEventListener('input', () => {
        if (!powerModalIsCurrent(generation, modal, true)) return;
        const factor = number.valueAsNumber;
        powerState.previewInvalid = !validPowerFactor(factor) || factor < 0.1 || factor > 10.0;
        powerState.previewFactor = powerState.previewInvalid ? null : factor;
        syncPowerCalibrationControls(modal, factor, false);
        setPowerCalibrationStatus(modal, powerState.previewInvalid ? powerFactorInvalidMessage() : '', powerState.previewInvalid ? 'invalid' : '');
      });
      reset?.addEventListener('click', () => void resetPowerCalibration(generation, modal));
      save?.addEventListener('click', () => {
        if (!powerModalIsCurrent(generation, modal, true) || powerResetPending || powerState.previewInvalid) return;
        const requested = number?.valueAsNumber;
        if (!validPowerFactor(requested) || requested < 0.1 || requested > 10.0) { setPowerCalibrationStatus(modal, powerFactorInvalidMessage(), 'invalid'); return; }
        powerState.previewFactor = requested;
        enqueuePowerCalibrationSave(requested, generation, modal);
      });
    }
    function calibrationReadSucceeded(response, data) {
      const factor = data?.factor;
      return response.ok && data?.ok === true && !readSignal(data, 'firstMissingSignal') && validPowerFactor(factor);
    }
    async function loadPowerCalibration(generation, modal) {
      if (powerResetPending || !powerModalIsCurrent(generation, modal, true)) return;
      const revision = powerCalibrationRevision;
      const isCurrent = () => powerModalIsCurrent(generation, modal, true) && revision === powerCalibrationRevision;
      const hasPreview = () => powerState.previewFactor !== null || powerState.previewInvalid;
      const preservePreviewStatus = message => {
        if (powerState.previewInvalid) setPowerCalibrationStatus(modal, powerFactorInvalidMessage() + ' ' + message, 'invalid');
        else if (powerState.previewFactor !== null) setPowerCalibrationStatus(modal, `Unsaved factor ×${powerState.previewFactor.toFixed(2)}. ${message}`, 'preview');
      };
      try {
        const response = await fetch('/api/status/power/calibration', { cache: 'no-store' });
        const data = await response.json().catch(() => ({}));
        if (!isCurrent()) return;
        powerState.minimum = response.ok && Number.isFinite(data?.minimum) ? data.minimum : null;
        powerState.maximum = response.ok && Number.isFinite(data?.maximum) ? data.maximum : null;
        if (!calibrationReadSucceeded(response, data)) {
          updatePowerCalibrationMeta(null, true);
          powerState.minimum = null;
          powerState.maximum = null;
          syncPowerCalibrationControls(modal, undefined, !hasPreview());
          powerState.calibrationSignal = readSignal(data, 'firstMissingSignal') || 'power-calibration-read-unavailable';
          const message = 'Saved calibration read unavailable: ' + powerState.calibrationSignal;
          if (hasPreview()) preservePreviewStatus(message);
          else setPowerCalibrationStatus(modal, message, 'error');
          return;
        }
        updatePowerCalibrationMeta(data, true);
        powerState.calibrationFactor = data.factor;
        powerState.calibrationReadbackConfirmed = true;
        powerState.calibrationSignal = '';
        const message = `Current saved factor ×${data.factor.toFixed(2)} (${powerCalibrationSource(data)}).`;
        if (hasPreview()) {
          syncPowerCalibrationControls(modal, undefined, false);
          preservePreviewStatus(message);
        } else {
          syncPowerCalibrationControls(modal, data.factor);
          setPowerCalibrationStatus(modal, message, 'current');
        }
        hydratePowerIndicator();
        renderPowerModal();
      } catch (_) {
        if (!isCurrent()) return;
        updatePowerCalibrationMeta(null, true);
        powerState.minimum = null;
        powerState.maximum = null;
        syncPowerCalibrationControls(modal, undefined, !hasPreview());
        powerState.calibrationSignal = 'power-calibration-read-failed';
        const message = 'Saved calibration read unavailable: ' + powerState.calibrationSignal;
        if (hasPreview()) preservePreviewStatus(message);
        else setPowerCalibrationStatus(modal, message, 'error');
      } finally {
        if (isCurrent()) syncPowerCalibrationMeta(modal);
      }
    }
    async function loadPowerUsage(generation, modal, expectedAdmin = headerState.isAdmin) {
      try {
        const response = await fetch('/api/status/power/usage', { cache: 'no-store' });
        const data = await response.json().catch(() => ({}));
        if (!powerModalIsCurrent(generation, modal, expectedAdmin)) return;
        if (routeReadWasRefused(response, data)) setPowerUsage(unavailablePowerUsage(data, 'power-usage-read-unavailable'));
        else if (data && typeof data === 'object') setPowerUsage(data);
        else setPowerUsage(unavailablePowerUsage(null, 'power-usage-read-invalid'));
      } catch (_) {
        if (!powerModalIsCurrent(generation, modal, expectedAdmin)) return;
        setPowerUsage(unavailablePowerUsage(null, 'power-usage-read-failed'));
      }
    }
    async function savePowerCalibration(requested, epoch, revision, generation, modal) {
      if (epoch !== powerSaveEpoch || !powerModalIsCurrent(generation, modal)) return;
      const controller = new AbortController();
      powerSaveController = controller;
      const isCurrent = () => epoch === powerSaveEpoch && revision === powerCalibrationRevision && powerModalIsCurrent(generation, modal, true);
      const signal = receipt => readSignal(receipt, 'firstMissingSignal', 'first_missing_signal');
      try {
        if (revision === powerCalibrationRevision) setPowerCalibrationStatus(modal, 'Saving calibration…', 'pending');
        const response = await fetch('/api/status/power/calibration', {
          method: 'POST', headers: { 'Content-Type': 'application/json' }, cache: 'no-store', signal: controller.signal,
          body: JSON.stringify({ factor: requested })
        });
        const receipt = await response.json().catch(() => ({}));
        const accepted = response.ok && (receipt?.ok === true || receipt?.accepted === true || receipt?.success === true) && receipt?.ok !== false && receipt?.accepted !== false && receipt?.success !== false && receipt?.refused !== true && !signal(receipt);
        if (!isCurrent()) return;
        if (!accepted) {
          const refusal = signal(receipt) || receipt?.error || receipt?.refusal || 'power-calibration-write-refused';
          setPowerCalibrationStatus(modal, 'Calibration not confirmed: ' + String(refusal), 'error');
          return;
        }
        if (typeof receipt?.factor !== 'number' || !Number.isFinite(receipt.factor)) {
          const refusal = 'power-calibration-readback-unavailable';
          powerState.calibrationSignal = refusal;
          setPowerCalibrationStatus(modal, 'Calibration not confirmed: ' + refusal, 'error');
          return;
        }
        const actual = receipt.factor;
        updatePowerCalibrationMeta(receipt);
        powerState.calibrationFactor = actual;
        powerState.calibrationReadbackConfirmed = true;
        powerState.calibrationSignal = '';
        const matches = Math.abs(actual - requested) <= 1e-9 * Math.max(1, Math.abs(requested));
        if (matches && powerState.previewFactor === requested) powerState.previewFactor = null;
        if (powerState.previewFactor === null) syncPowerCalibrationControls(modal, actual);
        const source = ` (${powerCalibrationSource(receipt)})`;
        setPowerCalibrationStatus(modal, matches ? `Saved factor ×${actual.toFixed(2)}${source}.` : `Saved factor read back as ×${actual.toFixed(2)}${source}; requested ×${requested.toFixed(2)}.`, matches ? 'saved' : 'mismatch');
        hydratePowerIndicator();
        renderPowerModal();
      } catch (error) {
        if (!isCurrent()) return;
        const refusal = error?.name === 'AbortError' ? 'power-calibration-request-cancelled' : 'power-calibration-write-failed';
        setPowerCalibrationStatus(modal, 'Calibration not confirmed: ' + refusal, 'error');
      } finally {
        if (powerSaveController === controller) powerSaveController = null;
        if (isCurrent()) syncPowerCalibrationMeta(modal);
      }
    }
    async function resetPowerCalibration(generation, modal) {
      const isCurrent = () => powerModalIsCurrent(generation, modal, true);
      if (!isCurrent() || powerResetPending || !Number.isFinite(powerState.defaultFactor)) return;
      powerResetPending = true;
      try {
        cancelPowerCalibrationEditing();
        syncPowerCalibrationControls(modal);
        syncPowerCalibrationMeta(modal);
        setPowerCalibrationStatus(modal, 'Resetting calibration…', 'pending');
        const response = await fetch('/api/status/power/calibration/reset', {
          method: 'POST', headers: { 'Content-Type': 'application/json' }, cache: 'no-store', body: JSON.stringify({})
        });
        const receipt = await response.json().catch(() => ({}));
        const signal = readSignal(receipt, 'firstMissingSignal', 'first_missing_signal');
        const actual = receipt?.factor;
        if (!response.ok || receipt?.ok !== true || signal || receipt?.accepted === false || receipt?.success === false || receipt?.refused === true || !confirmsProcessorPowerDefault(receipt)) {
          const refusal = signal || receipt?.error || 'power-calibration-reset-not-confirmed';
          if (isCurrent()) setPowerCalibrationStatus(modal, 'Reset not confirmed: ' + String(refusal), 'error');
          return;
        }
        updatePowerCalibrationMeta(receipt);
        powerState.calibrationFactor = actual;
        powerState.calibrationReadbackConfirmed = true;
        powerState.calibrationSignal = '';
        if (isCurrent()) setPowerCalibrationStatus(modal, `Reset to processor default ×${actual.toFixed(2)}.`, 'saved');
      } catch (_) {
        if (isCurrent()) setPowerCalibrationStatus(modal, 'Reset not confirmed: power-calibration-reset-failed', 'error');
      } finally {
        powerResetPending = false;
        if (isCurrent()) {
          syncPowerCalibrationControls(modal);
          syncPowerCalibrationMeta(modal);
        } else if (headerState.isAdmin && isInfoModalOpen()) {
          // A reopened power modal did not start a read during the reset.
          const reopened = infoBody.querySelector('[data-modal-kind-body="power-meter"]');
          if (reopened) {
            syncPowerCalibrationControls(reopened);
            void loadPowerCalibration(infoModalGeneration, reopened);
          }
        }
        hydratePowerIndicator();
        renderPowerModal();
      }
    }
    function enqueuePowerCalibrationSave(factor, generation, modal) {
      if (!powerModalIsCurrent(generation, modal, true) || powerResetPending || powerState.previewInvalid) return;
      if (!validPowerFactor(factor)) return;
      const revision = ++powerCalibrationRevision;
      powerSaveQueuedFactor = { factor, revision };
      if (powerSaveRunner) return;
      const epoch = powerSaveEpoch;
      const runner = (async () => {
        while (epoch === powerSaveEpoch && powerSaveQueuedFactor !== null && powerModalIsCurrent(generation, modal)) {
          const next = powerSaveQueuedFactor;
          powerSaveQueuedFactor = null;
          await savePowerCalibration(next.factor, epoch, next.revision, generation, modal);
        }
      })();
      powerSaveRunner = runner;
      void runner.finally(() => { if (powerSaveEpoch === epoch && powerSaveRunner === runner) powerSaveRunner = null; });
    }
    function cancelPowerCalibrationEditing() {
      powerSaveEpoch += 1;
      powerCalibrationRevision += 1;
      powerSaveQueuedFactor = null;
      powerSaveRunner = null;
      powerSaveController?.abort();
      powerSaveController = null;
      powerState.previewFactor = null;
      powerState.previewInvalid = false;
      hydratePowerIndicator();
      renderPowerModal();
    }
    function safeHttpUrl(value) {
      if (typeof value !== 'string' || !value.trim()) return null;
      try {
        const url = new URL(value.trim());
        return url.protocol === 'http:' || url.protocol === 'https:' ? url.href : null;
      } catch (_) { return null; }
    }
    let internetSpeedTestRevision = 0;
    let tailscaleActionBusy = false;
    const tailscaleDisabledByState = new WeakMap();
    const indicatorSwitchBusy = new WeakSet();
    const indicatorSwitchConfirmedValues = new WeakMap();
    const transmissionServiceOperations = new Set();
    function transmissionServiceBusy() {
      return transmissionServiceOperations.size > 0;
    }
    function beginTransmissionServiceOperation() {
      if (transmissionServiceBusy()) return null;
      const operation = Symbol('transmission-service-operation');
      transmissionServiceOperations.add(operation);
      transmissionServiceReadRevision += 1;
      return operation;
    }
    function finishTransmissionServiceOperation(operation) {
      if (!transmissionServiceOperations.delete(operation)) return false;
      transmissionServiceReadRevision += 1;
      return true;
    }
    function refreshCurrentTransmissionModal(attendance, includeSettings = false) {
      if (!headerState.isAdmin || attendance !== coronatioAttendanceRuntime.currentAttendance || !isInfoModalOpen()) return;
      const modal = infoBody.querySelector('[data-modal-kind-body="openvpn"]');
      if (modal) void hydrateTransmissionAdminReads(infoModalGeneration, modal, includeSettings);
    }
    function setTailscaleFeedback(modal, message) {
      const feedback = modal?.querySelector('[data-tailscale-feedback]');
      if (!feedback) return;
      const words = feedback.querySelector('.ui-result-line__words');
      if (words) words.textContent = message;
      feedback.hidden = !message;
    }
    function indicatorSwitchControl(seat) {
      if (!seat) return null;
      if (seat.matches('input[type="checkbox"], button[role="switch"], [role="switch"]')) return seat;
      return seat.querySelector('input[type="checkbox"], button[role="switch"], [role="switch"]') || seat;
    }
    function indicatorSwitchValue(control) {
      return control instanceof HTMLInputElement ? control.checked : control.getAttribute('aria-checked') === 'true';
    }
    function setIndicatorSwitchValue(control, value) {
      if (!control || typeof value !== 'boolean') return;
      if (control instanceof HTMLInputElement) control.checked = value;
      control.setAttribute('aria-checked', String(value));
    }
    function setIndicatorSwitchBusy(seat, busy) {
      const control = indicatorSwitchControl(seat);
      if (!seat || !control) return;
      if (busy) indicatorSwitchBusy.add(seat);
      else indicatorSwitchBusy.delete(seat);
      for (const node of new Set([seat, control])) {
        node.classList.toggle('pending-operation', busy);
        if (busy) node.setAttribute('aria-busy', 'true');
        else node.removeAttribute('aria-busy');
        if ('disabled' in node) node.disabled = busy;
      }
    }
    function syncIndicatorSwitch(modal, kind, name, value, available) {
      const seat = modal?.querySelector(`[data-${kind}-switch="${name}"]`);
      const control = indicatorSwitchControl(seat);
      if (!seat || !control) return;
      const busy = indicatorSwitchBusy.has(seat)
        || (kind === 'tailscale' && tailscaleActionBusy)
        || (kind === 'vpn' && transmissionServiceBusy());
      if (!busy && typeof value === 'boolean') {
        indicatorSwitchConfirmedValues.set(seat, value);
        setIndicatorSwitchValue(control, value);
      } else if (!available && !busy) {
        indicatorSwitchConfirmedValues.delete(seat);
      }
      const disabled = !headerState.isAdmin || !available || busy;
      if ('disabled' in control) control.disabled = disabled;
      control.setAttribute('aria-disabled', String(disabled));
      const row = control.closest('.ui-switch');
      row?.classList.toggle('ui-switch--disabled', disabled);
      control.closest('.ui-stat-tile__toggle')?.classList.toggle('ui-stat-tile__toggle--disabled', disabled);
      const description = row?.querySelector('.ui-switch__description');
      if (description) description.hidden = available;
    }
    function syncIndicatorSwitches(modal, kind) {
      modal?.querySelectorAll(`[data-${kind}-switch]`).forEach(seat => {
        const value = indicatorSwitchConfirmedValues.get(seat);
        syncIndicatorSwitch(modal, kind, seat.dataset[`${kind}Switch`], value, typeof value === 'boolean');
      });
    }
    function wireIndicatorSwitches(modal, kind, onChange) {
      modal?.querySelectorAll(`[data-${kind}-switch]`).forEach(seat => {
        const control = indicatorSwitchControl(seat);
        if (!control || control.dataset.indicatorSwitchBound === 'true') return;
        control.dataset.indicatorSwitchBound = 'true';
        if (control instanceof HTMLInputElement && control.type === 'checkbox') {
          control.addEventListener('change', () => { void onChange(seat, indicatorSwitchValue(control)); });
        } else {
          control.addEventListener('click', event => {
            if (control.disabled) return;
            event.preventDefault();
            const next = !indicatorSwitchValue(control);
            setIndicatorSwitchValue(control, next);
            void onChange(seat, next);
          });
        }
      });
    }
    function showTailscaleManagement(modal, visible) {
      modal.querySelectorAll('[data-tailscale-logged-in-controls]').forEach(el => { el.hidden = !visible; });
      const card = modal.querySelector('[data-tailscale-tailnet-card]');
      const rows = modal.querySelector('[data-tailscale-open-view="tailnet"]')?.closest('.ui-setting-rows');
      if (card) card.hidden = !visible;
      if (rows) rows.hidden = !visible;
    }
    function setTailscaleModalView(modal, view = 'overview') {
      const active = headerState.isAdmin ? view : 'overview';
      modal.querySelectorAll('[data-tailscale-view]').forEach(section => {
        section.hidden = section.dataset.tailscaleView !== active;
      });
      if (active === 'overview') {
        clearTransmissionSecrets(modal);
        const input = modal.querySelector('[data-tailscale-tailnet-input]');
        if (input) {
          delete input.dataset.userDirty;
          input.value = input.dataset.currentTailnet || '';
        }
      }
      updateTailscaleActionButtons(modal);
    }
    function tailscaleStatusClass(data) {
      const status = data?.status;
      if (status === 'stopped') return 'disconnected';
      return ['loading', 'connected', 'disconnected', 'needs-login'].includes(status) ? status : 'unavailable';
    }
    function tailscaleStatusText(status) {
      return ({ loading: 'Checking…', connected: 'Connected', disconnected: 'Off',
        'needs-login': 'Needs sign-in', unavailable: "Can't reach Tailscale" })[status] || "Can't reach Tailscale";
    }
    function updateTailscaleActionButtons(modal) {
      if (!modal) return;
      const disabledByState = tailscaleDisabledByState.get(modal);
      const input = modal.querySelector('[data-tailscale-tailnet-input]');
      const tailnetName = input?.value.trim();
      const keyPresent = Boolean(modal.querySelector('[data-authkey-input]')?.value.trim());
      modal.querySelectorAll('button[data-tailscale-action]').forEach(button => {
        const action = button.dataset.tailscaleAction;
        const missingInput = action === 'authkey' ? !keyPresent : action === 'update-tailnet' &&
          (!tailnetName || tailnetName === input?.dataset.currentTailnet);
        button.disabled = !headerState.isAdmin || tailscaleActionBusy || missingInput || disabledByState?.[action] === true;
      });
      syncIndicatorSwitches(modal, 'tailscale');
    }
    function hydrateTailscaleTailnet(modal, name, unavailable = false) {
      const value = modal.querySelector('[data-tailscale-tailnet]');
      const input = modal.querySelector('[data-tailscale-tailnet-input]');
      if (!value || !input || (unavailable && input.dataset.currentTailnet)) return;
      const current = typeof name === 'string' ? name.trim() : '';
      const display = current || (unavailable ? "Can't read it right now" : 'Not set yet');
      input.dataset.currentTailnet = current;
      value.textContent = display;
      const summary = modal.querySelector('[data-tailscale-tailnet-summary]');
      if (summary) summary.textContent = display;
      if (input.dataset.userDirty !== 'true') input.value = current;
      else if (input.value === current) delete input.dataset.userDirty;
      updateTailscaleActionButtons(modal);
    }
    function wireTailscaleInputs(modal) {
      for (const [selector, action] of [['[data-tailscale-tailnet-input]', 'update-tailnet'], ['[data-authkey-input]', 'authkey']]) {
        const input = modal.querySelector(selector);
        const submit = modal.querySelector(`[data-tailscale-action="${action}"]`);
        if (!input || !submit) continue;
        input.addEventListener('input', () => {
          if (action === 'update-tailnet') input.dataset.userDirty = 'true';
          updateTailscaleActionButtons(modal);
        });
        input.addEventListener('keydown', event => {
          if (event.key !== 'Enter' || event.isComposing) return;
          event.preventDefault();
          submit.click();
        });
      }
    }
    function setTailscaleIndicatorState(data) {
      const button = document.querySelector('[data-indicator="tailscale"]');
      if (!button) return;
      const status = tailscaleStatusClass(data);
      button.classList.remove('loading', 'ok', 'warn', 'error');
      const indicatorClass = status === 'connected' ? 'ok' : (status === 'needs-login' ? 'warn' : (status === 'loading' ? 'loading' : 'error'));
      button.classList.add(indicatorClass);
      button.dataset.tailscaleStatus = status;
      let title = {
        loading: 'Checking Tailscale status…',
        connected: 'Tailscale: connected',
        'needs-login': 'Tailscale: needs login - click to authenticate',
        disconnected: 'Tailscale: disconnected',
        unavailable: 'Tailscale: unavailable'
      }[status];
      if (headerState.isAdmin && status === 'connected') {
        if (typeof data?.ip === 'string' && data.ip) title += ` (${data.ip})`;
        if (typeof data?.tailnet === 'string' && data.tailnet) title += ` - Tailnet: ${data.tailnet}`;
      }
      button.title = title;
      button.setAttribute('aria-label', 'Tailscale Status ' + status);
    }
    function hydrateTailscaleModal(data) {
      setTailscaleIndicatorState(data);
      const modal = infoBody.querySelector('[data-modal-kind-body="tailscale"]');
      const statusNode = modal?.querySelector('[data-modal-status]');
      if (!modal || !statusNode) return;
      const status = tailscaleStatusClass(data);
      const statusKnown = ['connected', 'disconnected', 'needs-login'].includes(status);
      syncIndicatorSwitch(modal, 'tailscale', 'connected', headerState.isAdmin && statusKnown ? status === 'connected' : null, headerState.isAdmin && statusKnown);
      syncIndicatorSwitch(modal, 'tailscale', 'enabled', headerState.isAdmin && typeof data?.isEnabled === 'boolean' ? data.isEnabled : null, headerState.isAdmin && typeof data?.isEnabled === 'boolean');
      const loginLink = modal.querySelector('[data-tailscale-login-url]');
      // A guest-shaped pulse omits loginUrl; only a read that carries it can replace it.
      const loginUrl = data?.loginUrl === undefined ? loginLink?.getAttribute('href') : data.loginUrl;
      const login = headerState.isAdmin && status !== 'connected' && status !== 'loading' ? safeHttpUrl(loginUrl) : null;
      const needsLogin = headerState.isAdmin && (status === 'needs-login' || Boolean(login));
      statusNode.classList.remove('loading', 'connected', 'disconnected', 'needs-login', 'unavailable');
      statusNode.classList.add(status);
      statusNode.dataset.tailscaleStatus = status;
      const tones = {
        connected: ['good', 'success'], disconnected: ['idle', 'muted'],
        'needs-login': ['moving', 'warning'], unavailable: ['stopped', 'error'], loading: ['idle', 'muted']
      }[status];
      paintStatusMark(statusNode, tailscaleStatusText(status), tones[0], tones[1], '[data-tailscale-status-tile]');
      const guestDetail = modal.querySelector('[data-tailscale-guest-detail]');
      if (guestDetail) guestDetail.textContent = ({
        connected: 'Your phone and laptop can reach this HomeServer from anywhere.',
        disconnected: 'Remote access is turned off.',
        'needs-login': 'Sign in from Admin Mode to connect.',
        unavailable: 'Remote access status is unavailable.', loading: 'Checking remote access…'
      })[status];
      const serviceNode = modal.querySelector('[data-tailscale-service-state]');
      if (serviceNode) {
        serviceNode.textContent = data?.isEnabled === true
          ? 'Turns itself back on after a restart.'
          : (data?.isEnabled === false ? "You'll turn it on yourself after a restart." : 'Not available');
      }
      const bootTile = modal.querySelector('[data-tailscale-boot-tile]');
      if (bootTile) bootTile.dataset.tone = data?.isEnabled === true ? 'success' : 'muted';
      const tailnet = modal.querySelector('[data-tailscale-tailnet]');
      if (tailnet) {
        if (headerState.isAdmin && (typeof data?.tailnet === 'string' || data?.tailnet === null)) {
          hydrateTailscaleTailnet(modal, data.tailnet);
        }
      }
      if (headerState.isAdmin) tailscaleDisabledByState.set(modal, {
        connect: status === 'connected',
        disconnect: status === 'disconnected',
        enable: data?.isEnabled === true,
        disable: data?.isEnabled === false
      });
      showTailscaleManagement(modal, headerState.isAdmin && !needsLogin);
      const authkeySection = modal.querySelector('[data-tailscale-authkey-section]');
      if (authkeySection) {
        authkeySection.hidden = !needsLogin;
        if (authkeySection.hidden) clearTransmissionSecrets(authkeySection);
      }
      if (!headerState.isAdmin || status === 'connected' || login) setTailscaleActionLogin(modal, null);
      const loginSection = modal.querySelector('[data-tailscale-login-section]');
      const copyButton = modal.querySelector('[data-copy-login-url]');
      if (loginSection) loginSection.hidden = !login;
      if (loginLink) {
        loginLink.textContent = login || '';
        if (login) loginLink.href = login;
        else loginLink.removeAttribute('href');
      }
      if (copyButton) copyButton.hidden = !login;
      if (copyButton && copyButton.dataset.copyBound !== 'true') {
        copyButton.dataset.copyBound = 'true';
        copyButton.addEventListener('click', () => {
          const href = loginLink?.getAttribute('href');
          if (headerState.isAdmin && !copyButton.hidden && href) void navigator.clipboard?.writeText(href);
        });
      }
      if (needsLogin && modal.querySelector('[data-tailscale-view="tailnet"]:not([hidden])')) {
        setTailscaleModalView(modal, 'overview');
        infoBackdrop.querySelector('[data-info-modal-close]')?.focus();
      }
      updateTailscaleActionButtons(modal);
    }
    async function runTailscaleSwitchAction(modal, seat, desired) {
      const name = seat?.dataset.tailscaleSwitch;
      const action = name === 'connected' ? (desired ? 'connect' : 'disconnect')
        : (name === 'enabled' ? (desired ? 'enable' : 'disable') : '');
      const control = indicatorSwitchControl(seat);
      const previous = indicatorSwitchConfirmedValues.get(seat);
      const rollback = typeof previous === 'boolean' ? previous : !desired;
      if (!action || !control || !headerState.isAdmin || tailscaleActionBusy || !coronatioAttendanceRuntime.currentAttendance) {
        setIndicatorSwitchValue(control, rollback);
        return;
      }
      const generation = infoModalGeneration;
      const attendance = coronatioAttendanceRuntime.currentAttendance;
      const isCurrent = () => modalResponseIsCurrent(generation, modal, true)
        && attendance === coronatioAttendanceRuntime.currentAttendance;
      tailscaleActionBusy = true;
      setIndicatorSwitchBusy(seat, true);
      updateTailscaleActionButtons(modal);
      setTailscaleFeedback(modal, action === 'connect' ? 'Connecting…' : action === 'disconnect' ? 'Disconnecting…' : action === 'enable' ? 'Turning on…' : 'Turning off…');
      try {
        const response = await fetch(`/api/status/tailscale/${action}`, { method: 'POST', cache: 'no-store' });
        const receipt = await response.json().catch(() => ({}));
        if (!isCurrent()) return;
        const signal = readSignal(receipt, 'firstMissingSignal', 'first_missing_signal', 'error', 'refusal');
        const explicitSuccess = receipt?.ok === true || receipt?.accepted === true || receipt?.success === true;
        const success = response.ok && explicitSuccess && receipt?.ok !== false && receipt?.accepted !== false
          && receipt?.success !== false && receipt?.refused !== true && !signal;
        if (success) {
          indicatorSwitchConfirmedValues.set(seat, desired);
          setIndicatorSwitchValue(control, desired);
          const showLogin = action === 'connect' && setTailscaleActionLogin(modal, receipt?.loginUrl);
          setTailscaleFeedback(modal, showLogin ? 'Sign in to finish connecting.' : ({
            connect: 'Connection requested. Checking status…', disconnect: 'Disconnected.', enable: 'Tailscale will start by itself after a restart.', disable: 'Tailscale will stay off after a restart until you connect it here.'
          }[action]));
        } else {
          setIndicatorSwitchValue(control, rollback);
          setTailscaleFeedback(modal, "That didn't go through. Try again in a moment.");
        }
      } catch (_) {
        if (isCurrent()) {
          setIndicatorSwitchValue(control, rollback);
          setTailscaleFeedback(modal, "Couldn't reach HomeServer. Check your connection and try again.");
        }
      } finally {
        tailscaleActionBusy = false;
        setIndicatorSwitchBusy(seat, false);
        if (isCurrent()) {
          updateTailscaleActionButtons(modal);
          void hydrateModalRouteReads('tailscale');
        }
      }
    }
    async function runVpnServiceSwitchAction(modal, seat, desired) {
      const name = seat?.dataset.vpnSwitch;
      const property = name === 'connected' ? 'active' : (name === 'enabled' ? 'enabled' : '');
      const action = name === 'connected' ? (desired ? 'start' : 'stop')
        : (name === 'enabled' ? (desired ? 'enable' : 'disable') : '');
      const control = indicatorSwitchControl(seat);
      const current = transmissionServiceStates.get(modal) || {};
      const knownValue = indicatorSwitchConfirmedValues.get(seat);
      const previous = typeof knownValue === 'boolean' ? knownValue : current[property];
      const rollback = typeof previous === 'boolean' ? previous : !desired;
      const output = modal?.querySelector('[data-modal-output]');
      if (!property || !action || !control || !headerState.isAdmin || !coronatioAttendanceRuntime.currentAttendance) {
        setIndicatorSwitchValue(control, rollback);
        if (output) { output.hidden = false; output.textContent = 'Service action not confirmed.'; }
        return;
      }
      const operation = beginTransmissionServiceOperation();
      if (!operation) {
        setIndicatorSwitchValue(control, rollback);
        if (output) { output.hidden = false; output.textContent = 'Service action not confirmed.'; }
        return;
      }
      const generation = infoModalGeneration;
      const attendance = coronatioAttendanceRuntime.currentAttendance;
      const isCurrent = () => modalResponseIsCurrent(generation, modal, true)
        && attendance === coronatioAttendanceRuntime.currentAttendance;
      const pending = action === 'start' ? 'Starting VPN service…' : action === 'stop' ? 'Stopping VPN service…' : action === 'enable' ? 'Enabling VPN service…' : 'Disabling VPN service…';
      let serviceButtons = [];
      try {
        setIndicatorSwitchBusy(seat, true);
        syncIndicatorSwitches(modal, 'vpn');
        applyTransmissionServiceButtons(modal, transmissionServiceStates.get(modal) || {});
        serviceButtons = [...modal.querySelectorAll('button[data-service-action]')];
        serviceButtons.forEach(button => { button.classList.add('pending-operation'); button.disabled = true; });
        if (output) { output.hidden = false; output.textContent = pending; }
        const response = await fetch('/api/service/control', {
          method: 'POST', headers: { 'Content-Type': 'application/json' }, cache: 'no-store',
          body: JSON.stringify({ service: 'transmissionVPN', action })
        });
        const receipt = await response.json().catch(() => ({}));
        if (!isCurrent()) return;
        const signal = readSignal(receipt, 'firstMissingSignal', 'first_missing_signal');
        const success = !routeReadWasRefused(response, receipt) && receipt.accepted !== false && !signal
          && (receipt.ok === true || receipt.success === true);
        if (success) {
          const next = { ...(transmissionServiceStates.get(modal) || current), [property]: desired };
          transmissionServiceStates.set(modal, next);
          indicatorSwitchConfirmedValues.set(seat, desired);
          setIndicatorSwitchValue(control, desired);
          if (output) output.textContent = 'Service action completed.';
        } else {
          setIndicatorSwitchValue(control, rollback);
          if (output) output.textContent = 'Service action not confirmed.';
        }
      } catch (_) {
        if (isCurrent()) {
          setIndicatorSwitchValue(control, rollback);
          if (output) output.textContent = 'Service action not confirmed.';
        }
      } finally {
        finishTransmissionServiceOperation(operation);
        setIndicatorSwitchBusy(seat, false);
        serviceButtons.forEach(button => button.classList.remove('pending-operation'));
        if (isCurrent()) {
          const latest = transmissionServiceStates.get(modal) || {};
          renderTransmissionServiceStatus(modal, {
            ok: typeof latest.active === 'boolean' && typeof latest.enabled === 'boolean',
            active: latest.active,
            enabled: latest.enabled
          });
          applyTransmissionServiceButtons(modal, latest);
        }
        refreshCurrentTransmissionModal(attendance, true);
      }
    }
    const serviceStatusEmptyFallbacks = new WeakMap();
    function renderServiceStatusEmpty(list, modal, message) {
      let fragment = modal.querySelector('template[data-service-status-empty-template], template[data-service-status-empty]')?.content?.cloneNode(true);
      if (fragment?.childNodes.length) {
        const target = fragment.querySelector('[data-service-status-empty-message], .ui-empty-state__title') || fragment.firstElementChild;
        if (target) target.textContent = message;
        else fragment.textContent = message;
        list.replaceChildren(fragment);
        return;
      }
      let seed = serviceStatusEmptyFallbacks.get(list);
      if (!seed) {
        seed = list.firstElementChild?.cloneNode(true) || null;
        if (seed) serviceStatusEmptyFallbacks.set(list, seed);
      }
      if (seed) {
        const row = seed.cloneNode(true);
        const target = row.matches('[data-service-status-empty-message], .ui-empty-state__title') ? row : row.querySelector('[data-service-status-empty-message], .ui-empty-state__title');
        if (target) target.textContent = message;
        else row.textContent = message;
        row.classList.remove('up', 'down', 'partial', 'unknown');
        row.removeAttribute('aria-label');
        list.replaceChildren(row);
      } else list.replaceChildren();
    }
    function servicePortalDestination(service) {
      const local = typeof service?.localURL === 'string' ? service.localURL.trim() : '';
      if (!/^https?:\/\//i.test(local)) return '';
      const hostname = window.location.hostname.split(':')[0].trim();
      const normalizedHost = hostname.toLowerCase();
      const remote = normalizedHost.includes('.ts.net') ||
        (!normalizedHost.includes('.home.arpa') && normalizedHost !== 'home.arpa' && normalizedHost !== 'localhost' && normalizedHost !== '127.0.0.1' && normalizedHost !== '');
      if (!remote) return local;
      const parts = hostname.split('.');
      const tailnet = parts.length >= 4 && parts[0] === 'home' && parts[parts.length - 2] === 'ts' && parts[parts.length - 1] === 'net' ? parts[1] : null;
      let destination = '';
      if (service.type === 'link') {
        const canonicalHttp = local.startsWith('http://') || local.startsWith('https://');
        if (canonicalHttp && !local.includes('.home.arpa') && !local.includes('.ts.net')) destination = local;
        else if (hostname.includes('.ts.net') && tailnet !== null) {
          const afterScheme = local.split('://')[1] || local;
          const pathSource = canonicalHttp ? afterScheme : local.replace('https://', '');
          const slash = pathSource.indexOf('/');
          destination = `https://home.${tailnet}.ts.net${slash >= 0 ? pathSource.slice(slash) : '/'}`;
        } else destination = local;
      } else if (hostname.includes('.ts.net') && tailnet !== null && Number.isInteger(service.port)) {
        destination = `https://home.${tailnet}.ts.net:1${service.port}/`;
      }
      return /^https?:\/\//i.test(destination) ? destination : '';
    }
    function hydrateServicesModal(data) {
      const modal = infoBody.querySelector('[data-modal-kind-body="services"]');
      const signal = readSignal(data, 'firstMissingSignal');
      const successful = Boolean(data && (data.ok === true || data.success === true));
      const list = modal?.querySelector('.service-status-list');
      const services = Array.isArray(data?.services) ? data.services : [];
      if (list) {
        if (!serviceStatusEmptyFallbacks.has(list) && list.firstElementChild) {
          serviceStatusEmptyFallbacks.set(list, list.firstElementChild.cloneNode(true));
        }
        const templateNode = modal.querySelector('[data-service-status-item-template]');
        const itemTemplate = templateNode instanceof HTMLTemplateElement
          ? templateNode
          : templateNode?.querySelector('template');
        const templateRow = itemTemplate?.content?.firstElementChild;
        if (!successful || !services.length || !templateRow) {
          const message = !successful
            ? 'Services status unavailable: ' + (signal || 'services-status-unavailable')
            : (!services.length ? (data?.allHidden === true
              ? 'All services are hidden in guest view. Enter Admin Mode to view them.'
              : 'No service rows returned.') : 'Service rows unavailable: server template missing.');
          renderServiceStatusEmpty(list, modal, message);
        } else {
          const rows = services.map(service => {
            const item = templateRow.cloneNode(true);
            const serviceStatus = ['up', 'down', 'partial', 'unknown'].includes(service?.status) ? service.status : 'unknown';
            const serviceName = typeof service?.name === 'string' ? service.name : '';
            const serviceDescription = typeof service?.description === 'string' && service.description ? service.description : '';
            const destination = servicePortalDestination(service);
            const content = item.querySelector('.service-item-content');
            const enabled = typeof service?.enabled === 'boolean' ? service.enabled : service?.isEnabled;
            const showEnabled = headerState.isAdmin && typeof enabled === 'boolean';
            if (showEnabled) item.dataset.enabled = String(enabled);
            else delete item.dataset.enabled;
            const label = serviceName + (serviceDescription ? ', ' + serviceDescription : '') + ': ' + serviceStatus +
              (showEnabled ? ', ' + (enabled ? 'starts with the server' : "doesn't start on its own") : '') +
              (destination && content ? ', opens in a new tab' : '');
            item.setAttribute('aria-label', label);
            if (destination && content) {
              const link = document.createElement('a');
              link.className = 'service-item-content';
              link.setAttribute('href', destination);
              link.setAttribute('target', '_blank');
              link.setAttribute('rel', 'noopener noreferrer');
              link.append(...content.childNodes);
              const anchor = link.querySelector('.service-item-anchor');
              if (anchor) {
                const arrow = document.createElement('span');
                arrow.className = 'service-link-arrow';
                arrow.setAttribute('aria-hidden', 'true');
                arrow.textContent = '↗';
                anchor.append(arrow);
              }
              link.setAttribute('aria-label', label);
              link.setAttribute('title', label);
              content.replaceWith(link);
            } else if (content) content.setAttribute('title', label);
            item.classList.remove('up', 'down', 'partial', 'unknown');
            item.classList.add(serviceStatus);
            const name = item.querySelector('.service-name');
            if (name) name.textContent = serviceName;
            const description = item.querySelector('.service-description');
            const info = item.querySelector('.service-item-info');
            if (showEnabled && info) {
              const badge = document.createElement('span');
              badge.className = 'service-ed-badge';
              badge.dataset.enabled = String(enabled);
              badge.setAttribute('aria-hidden', 'true');
              badge.textContent = enabled ? 'E' : 'D';
              info.prepend(badge);
            }
            if (description) {
              const mark = description.querySelector('.ui-status-mark');
              const word = mark?.querySelector('.ui-status-mark__word');
              if (word) word.textContent = serviceDescription;
              if (mark) mark.dataset.tone = ({ up: 'good', down: 'stopped', partial: 'moving', unknown: 'idle' })[serviceStatus];
              description.hidden = !serviceDescription;
            }
            return item;
          });
          list.replaceChildren(...rows);
        }
      }
      setServicesIndicatorState(data);
    }
    function modalRequestBody(button) {
      const route = button.dataset.modalFetch || '';
      if (route.endsWith('/update-tailnet')) {
        const input = infoBody.querySelector('[data-tailscale-tailnet-input]');
        const tailnetName = (input?.value || '').trim();
        return JSON.stringify(tailnetName ? { tailnetName } : {});
      }
      if (route.endsWith('/authkey')) {
        const input = infoBody.querySelector('[data-authkey-input]');
        const key = input?.value || '';
        if (input) input.value = '';
        return JSON.stringify({ key });
      }
      if (route === '/api/service/control' && button.dataset.serviceAction) return JSON.stringify({ service: 'transmissionVPN', action: button.dataset.serviceAction });
      if (route === '/api/transmission/keys/replace') {
        const form = button.form;
        const service = button.dataset.transmissionService || form?.dataset.vpnLogin;
        const username = form?.querySelector('[data-transmission-username], input[name="username"]')?.value || '';
        const password = form?.querySelector('[data-transmission-password], input[name="password"]')?.value || '';
        clearTransmissionSecrets();
        return JSON.stringify({ service, username, password });
      }
      if (button.hasAttribute('data-vpn-settings-save')) {
        const protocol = button.form?.querySelector('[data-vpn-protocol]')?.value;
        if (vpnProtocolLabel(protocol)) return JSON.stringify({ vpn: { protocol } });
      }
      return undefined;
    }
    async function hydrateInternetIndicator() {
      try {
        const response = await fetch('/api/status', { cache: 'no-store' });
        const data = await response.json();
        setInternetIndicatorState(data);
      } catch (_) {
        setInternetIndicatorState({ status: 'disconnected' });
      }
    }
    async function requestVpnLook() {
      try {
        const response = await fetch('/api/status/vpn/look', { method: 'POST', cache: 'no-store' });
        if (!response.ok) return false;
        const receipt = await response.json();
        return receipt?.ok === true && receipt.attempt?.outcome === 'queued';
      } catch (_) {
        return false;
      }
    }
    async function refreshVpnModalAfterLook(look, initialReads, generation, modal, expectedAdmin) {
      const isCurrent = () => modalResponseIsCurrent(generation, modal, expectedAdmin);
      if (!(await look) || !isCurrent()) return;
      try {
        await Promise.all([initialReads, new Promise(resolve => window.setTimeout(resolve, 3000))]);
        if (!isCurrent()) return;
        const route = '/api/status/vpn/pia';
        const response = await fetch(route, { cache: 'no-store' });
        const data = await response.json();
        if (!isCurrent()) return;
        const readData = routeReadWasRefused(response, data) ? unavailableReadData(data, routeUnavailableSignal(route)) : data;
        hydrateTransmissionModal(readData, modal);
      } catch (_) {
        // A background transport failure leaves the last shown status alone.
      }
    }
    async function hydrateModalRouteReads(kind) {
      const generation = infoModalGeneration;
      const expectedModal = infoBody.querySelector('[data-modal-kind-body]');
      const expectedAdmin = headerState.isAdmin;
      const nodes = [...infoBody.querySelectorAll('[data-route-read]')];
      await Promise.all(nodes.map(async node => {
        const route = node.dataset.routeRead;
        try {
          const response = await fetch(route, { cache: 'no-store' });
          const data = await response.json();
          if (!modalResponseIsCurrent(generation, expectedModal, expectedAdmin) || !infoBody.contains(node)) return;
          const servicesRoute = kind === 'services' && route === '/api/status/services';
          const internetRoute = kind === 'internet' && route === '/api/status';
          const tailscaleStatusRoute = kind === 'tailscale' && route === '/api/status/tailscale';
          const tailscaleConfigRoute = kind === 'tailscale' && route === '/api/status/tailscale/config';

          const transmissionRoute = kind === 'openvpn' && route === '/api/status/vpn/pia';
          const powerRoute = kind === 'power-meter' && route === '/api/status/power/usage';
          const failed = routeReadWasRefused(response, data);
          const readData = failed ? unavailableReadData(data, routeUnavailableSignal(route)) : data;
          const powerData = failed ? unavailablePowerUsage(data, routeUnavailableSignal(route)) : data;
          if (tailscaleStatusRoute) hydrateTailscaleModal(readData);
          else if (tailscaleConfigRoute) hydrateTailscaleTailnet(expectedModal, readData?.tailnet, failed);
          else if (servicesRoute) hydrateServicesModal(readData);
          else if (transmissionRoute) hydrateTransmissionModal(readData, expectedModal);
          if (powerRoute) {
            setPowerUsage(powerData);
            renderPowerModal();
          }

          const labelData = powerRoute ? powerData : readData;
          const label = routeReadLabel(route, labelData);
          if (servicesRoute) {}
          else if (node.matches('ul')) node.innerHTML = `<li>${label}</li>`;
          else if (node.classList.contains('power-value')) {
            const statusNode = node.querySelector('[data-modal-status]');
            if (statusNode) statusNode.textContent = failed ? powerData.firstMissingSignal : label.replace('Power readback: ', '').replace('Power readback unavailable', 'unavailable');
          } else if (!internetRoute && !transmissionRoute && !tailscaleStatusRoute && !tailscaleConfigRoute) node.textContent = label;
          if (route === '/api/status') {
            node.classList.remove('loading', 'connected', 'disconnected', 'error', 'unavailable');
            node.classList.add(internetState.status || 'loading');
          }
          node.classList.remove('loading');
          node.dataset.hydrated = 'true';
        } catch (_) {
          if (!modalResponseIsCurrent(generation, expectedModal, expectedAdmin) || !infoBody.contains(node)) return;
          const signal = routeUnavailableSignal(route);
          const unavailable = unavailableReadData(null, signal);
          const fallback = 'Status unavailable: ' + route;
          const servicesRoute = kind === 'services' && route === '/api/status/services';
          const internetRoute = kind === 'internet' && route === '/api/status';
          const tailscaleStatusRoute = kind === 'tailscale' && route === '/api/status/tailscale';
          const transmissionRoute = kind === 'openvpn' && route === '/api/status/vpn/pia';
          const powerRoute = kind === 'power-meter' && route === '/api/status/power/usage';
          if (tailscaleStatusRoute) hydrateTailscaleModal(unavailable);
          else if (kind === 'tailscale' && route === '/api/status/tailscale/config') hydrateTailscaleTailnet(expectedModal, null, true);
          else if (servicesRoute) hydrateServicesModal(unavailable);
          else if (transmissionRoute) hydrateTransmissionModal(unavailable, expectedModal);
          else if (node.matches('ul')) node.innerHTML = `<li>${fallback}</li>`;
          else if (powerRoute || node.classList.contains('power-value')) {
            const powerUnavailable = unavailablePowerUsage(null, signal);
            setPowerUsage(powerUnavailable);
            renderPowerModal();
            const statusNode = node.querySelector('[data-modal-status]');
            if (statusNode) statusNode.textContent = powerUnavailable.firstMissingSignal;
          } else if (internetRoute) {
            setInternetIndicatorState(unavailable);
            node.classList.remove('loading', 'connected', 'disconnected', 'error');
            node.classList.add('unavailable');
          } else node.textContent = fallback;
          node.classList.remove('loading');
          node.dataset.hydrated = 'false';
        }
      }));
      if (kind === 'internet' && modalResponseIsCurrent(generation, expectedModal, expectedAdmin)) {
        const statusNode = infoBody.querySelector('[data-modal-status][data-route-read="/api/status"]');
        if (statusNode) statusNode.textContent = internetStatusModalText();
      }
    }
    function redactTailscaleAuthkeyReceipt(value, secret) {
      if (typeof value === 'string') return secret ? value.split(secret).join('[redacted]') : value;
      if (Array.isArray(value)) return value.map(item => redactTailscaleAuthkeyReceipt(item, secret));
      if (value && typeof value === 'object') {
        return Object.fromEntries(Object.entries(value).map(([name, item]) => [name, /^(auth.?key|key)$/i.test(name) ? '[redacted]' : redactTailscaleAuthkeyReceipt(item, secret)]));
      }
      return value;
    }
    function setTailscaleActionLogin(modal, value, secret = '') {
      const section = modal?.querySelector('[data-tailscale-action-login-section]');
      const link = modal?.querySelector('[data-tailscale-action-login-url]');
      const raw = typeof value === 'string' ? value : '';
      const safe = headerState.isAdmin && !(secret && raw.includes(secret)) ? safeHttpUrl(raw) : null;
      if (section) section.hidden = !safe;
      if (link) {
        link.textContent = safe ? 'Open Tailscale login' : '';
        if (safe) link.href = safe;
        else link.removeAttribute('href');
      }
      return Boolean(safe);
    }
    function wireModalFetches() {
      async function runAction(event, button) {
        if (event.type === 'submit') event.preventDefault();
        const vpnView = button.closest('[data-vpn-view]');
        if (button.disabled || vpnView?.hidden) return;
        const route = button.dataset.modalFetch || '';
        const isTailscaleAction = route.startsWith('/api/status/tailscale/') && route !== '/api/status/tailscale/config';
        const output = isTailscaleAction ? null : (vpnView || infoBody).querySelector('[data-modal-output]');
        const outputRevision = vpnModalViewRevision;
        const showOutput = message => {
          // A reply can update readback after Back, but cannot restore cleared output.
          if (!output || (vpnView && outputRevision !== vpnModalViewRevision)) return;
          output.textContent = message;
          if (vpnView) output.hidden = !message;
        };
        const requiresAdmin = Boolean(vpnView) || isTailscaleAction || Boolean(button.closest('[data-admin-only]')) || route.startsWith('/api/transmission/keys') || route === '/api/service/control';
        if (!headerState.isAdmin && requiresAdmin) { showOutput('Enter Admin Mode'); return; }
        if (isTailscaleAction && (tailscaleActionBusy || button.closest('[hidden]'))) return;
        const originalLabel = button.textContent;
        const isSpeedTest = button.hasAttribute('data-speed-test-button');
        if (isSpeedTest && internetState.isSpeedTesting) return;
        const speedTestRevision = isSpeedTest ? ++internetSpeedTestRevision : null;
        const isTransmissionKeysMutation = route === '/api/transmission/keys/replace';
        const isTransmissionServiceAction = route === '/api/service/control' && Boolean(vpnView);
        const isVpnSettingsSave = button.hasAttribute('data-vpn-settings-save');
        const isVpnMutation = isTransmissionServiceAction || isVpnSettingsSave;
        const protocol = isVpnSettingsSave ? button.form?.querySelector('[data-vpn-protocol]') : null;
        if (isVpnSettingsSave && !vpnProtocolLabel(protocol?.value)) return;
        const isVpnAction = isTransmissionKeysMutation || isTransmissionServiceAction || isVpnSettingsSave;
        const vpnUnconfirmedMessage = isVpnSettingsSave ? 'VPN settings not confirmed.' :
          (isTransmissionKeysMutation ? 'Key operation not confirmed.' : 'Service action not confirmed.');
        let requestSecret = '';
        const requestGeneration = infoModalGeneration;
        const requestModal = infoBody.querySelector('[data-modal-kind-body]');
        const feedback = isTailscaleAction ? requestModal?.querySelector('[data-tailscale-feedback]') : null;
        const expectedAdmin = headerState.isAdmin;
        const requestAttendance = isSpeedTest || isVpnMutation ? coronatioAttendanceRuntime.currentAttendance : null;
        const isCurrent = () => modalResponseIsCurrent(requestGeneration, requestModal, expectedAdmin)
          && (!isVpnMutation || requestAttendance === coronatioAttendanceRuntime.currentAttendance);
        if (isVpnMutation && !requestAttendance) { showOutput(vpnUnconfirmedMessage); return; }
        const vpnOperation = isVpnMutation ? beginTransmissionServiceOperation() : null;
        if (isVpnMutation && !vpnOperation) { showOutput(vpnUnconfirmedMessage); return; }
        const speedTestPanelIsCurrent = () => speedTestRevision === internetSpeedTestRevision && expectedAdmin && headerState.isAdmin && requestAttendance &&
          requestAttendance === coronatioAttendanceRuntime.currentAttendance && modalResponseIsCurrent(requestGeneration, requestModal, expectedAdmin) &&
          requestModal?.dataset.modalKindBody === 'internet';
        let requestBody;
        try {
          if (isSpeedTest) {
            internetState.isSpeedTesting = true;
            internetState.speedTestResults = null;
            internetState.speedTestError = null;
            renderInternetModalSeats(requestModal);
            button.textContent = 'Running Speed Test...';
            button.classList.add('ui-button--loading');
            button.setAttribute('aria-busy', 'true');
          } else if (button.dataset.operationLabel) button.textContent = button.dataset.operationLabel;
          button.classList.add('pending-operation');
          button.disabled = true;
          if (protocol) protocol.disabled = true;
          if (isVpnMutation) {
            applyTransmissionServiceButtons(requestModal, transmissionServiceStates.get(requestModal));
          }
          if (isTailscaleAction) {
            tailscaleActionBusy = true;
            updateTailscaleActionButtons(requestModal);
            setTailscaleActionLogin(requestModal, null);
            setTailscaleFeedback(requestModal, button.dataset.operationLabel || 'Working…');
          }
          showOutput(isVpnSettingsSave ? 'Saving VPN settings…' : isVpnAction
            ? (isTransmissionKeysMutation ? 'Submitting key operation…' : 'Submitting service action…')
            : ('Loading ' + route + '…'));
          if (route.endsWith('/authkey')) requestSecret = infoBody.querySelector('[data-authkey-input]')?.value || '';
          requestBody = modalRequestBody(button);
          const response = await fetch(route, { method: button.dataset.method || 'GET', headers: requestBody ? { 'Content-Type': 'application/json' } : undefined, body: requestBody });
          const text = await response.text();
          requestBody = undefined;
          let parsed = null;
          try { parsed = JSON.parse(text); } catch (_) {}
          if (isSpeedTest ? !speedTestPanelIsCurrent() : !isCurrent()) return;
          if (isSpeedTest) {
            const validMetric = value => typeof value === 'number' && Number.isFinite(value) && value >= 0;
            if (response.ok && parsed?.ok === true && !readSignal(parsed, 'firstMissingSignal', 'first_missing_signal') &&
                ['download', 'upload', 'latency'].every(key => validMetric(parsed[key]))) {
              internetState.speedTestResults = { download: parsed.download, upload: parsed.upload, latency: parsed.latency };
            } else {
              internetState.speedTestError = readSignal(parsed, 'firstMissingSignal', 'first_missing_signal') || 'Speed test result unavailable.';
            }
            internetState.isSpeedTesting = false;
            renderInternetModalSeats(requestModal);
            return;
          }
          if (isVpnSettingsSave) {
            const saved = !routeReadWasRefused(response, parsed) && parsed.ok === true &&
              !readSignal(parsed, 'firstMissingSignal', 'first_missing_signal') && parsed.vpn?.protocol === protocol.value;
            if (saved) renderTransmissionVpnSettings(requestModal, parsed);
            showOutput(saved ? 'VPN settings saved. They apply on the next start.' : vpnUnconfirmedMessage);
          } else if (isVpnAction) {
            const success = !routeReadWasRefused(response, parsed) && parsed.accepted !== false &&
              !readSignal(parsed, 'firstMissingSignal', 'first_missing_signal') &&
              (parsed.ok === true || (isTransmissionKeysMutation ? parsed.accepted === true : parsed.success === true));
            if (isTransmissionServiceAction) renderTransmissionServiceStatus(requestModal, success ? parsed : null);
            showOutput(success
              ? (isTransmissionKeysMutation ? 'Key operation accepted.' : 'Service action completed.')
              : vpnUnconfirmedMessage);
            if (expectedAdmin && isTransmissionKeysMutation && success) {
              void hydrateTransmissionAdminReads(requestGeneration, requestModal, false);
            }
          } else if (isTailscaleAction) {
            const refusalSignal = readSignal(parsed, 'firstMissingSignal', 'first_missing_signal');
            const explicitSuccess = parsed?.ok === true || parsed?.accepted === true || parsed?.success === true;
            const success = response.ok && explicitSuccess && parsed?.ok !== false && parsed?.accepted !== false && parsed?.success !== false && parsed?.refused !== true && !refusalSignal;
            const action = route.split('/').pop() || 'action';
            const safeReceipt = redactTailscaleAuthkeyReceipt(parsed, requestSecret);
            if (feedback && !feedback.hidden) {
              const showLogin = success && action === 'connect' && setTailscaleActionLogin(requestModal, safeReceipt?.loginUrl, requestSecret);
              const completed = {
                connect: showLogin ? 'Sign in to finish connecting.' : 'Connection requested. Checking status…',
                disconnect: 'Disconnected.',
                enable: 'Tailscale will start by itself after a restart.',
                disable: 'Tailscale will stay off after a restart until you connect it here.',
                'update-tailnet': "Saved. HomeServer is restarting; refresh this page once it's back.",
                authkey: 'Authenticated.'
              }[action];
              setTailscaleFeedback(requestModal, success ? (completed || 'Action completed.') : "That didn't go through. Try again in a moment.");
            }
          } else if (output) {
            showOutput(parsed ? JSON.stringify(parsed, null, 2) : text);
          }
        } catch (error) {
          if (isSpeedTest ? !speedTestPanelIsCurrent() : !isCurrent()) return;
          if (isSpeedTest) {
            internetState.speedTestError = error?.message || 'Speed test failed unexpectedly.';
            internetState.isSpeedTesting = false;
            renderInternetModalSeats(requestModal);
            return;
          }
          if (feedback && !feedback.hidden) setTailscaleFeedback(requestModal, "Couldn't reach HomeServer. Check your connection and try again.");
          showOutput(isVpnAction ? vpnUnconfirmedMessage : ('fetch failed: ' + (error?.message || 'request-failed')));
        } finally {
          requestBody = undefined;
          requestSecret = '';
          if (isSpeedTest && speedTestRevision === internetSpeedTestRevision) {
            internetState.isSpeedTesting = false;
            const currentButton = speedTestPanelIsCurrent() ? requestModal.querySelector('[data-speed-test-button]') : null;
            if (currentButton) {
              currentButton.textContent = 'Run Speed Test';
              currentButton.disabled = false;
              currentButton.classList.remove('pending-operation');
              currentButton.classList.remove('ui-button--loading');
              currentButton.removeAttribute('aria-busy');
            }
          }
          if (vpnOperation) finishTransmissionServiceOperation(vpnOperation);
          if (isCurrent()) {
            button.textContent = originalLabel;
            button.classList.remove('pending-operation');
            if (protocol) protocol.disabled = false;
            if (isTransmissionServiceAction) {
              applyTransmissionServiceButtons(requestModal, transmissionServiceStates.get(requestModal));
            } else if (!isTailscaleAction) {
              button.disabled = isVpnSettingsSave && !vpnProtocolLabel(protocol?.value);
            }
          }
          if (vpnOperation) refreshCurrentTransmissionModal(requestAttendance, true);
          if (isTailscaleAction) {
            try {
              if (headerState.isAdmin && isInfoModalOpen() && infoBody.querySelector('[data-modal-kind-body="tailscale"]')) {
                await hydrateModalRouteReads('tailscale');
              }
            } finally {
              tailscaleActionBusy = false;
              updateTailscaleActionButtons(infoBody.querySelector('[data-modal-kind-body="tailscale"]'));
            }
          }
        }
      }
      infoBody.querySelectorAll('[data-vpn-view] button[data-service-action]').forEach(button => {
        button.dataset.method = 'POST';
        button.dataset.modalFetch = '/api/service/control';
      });
      infoBody.querySelectorAll('[data-modal-fetch]').forEach(button => {
        button.addEventListener('click', event => runAction(event, button));
      });
      const tailscaleModal = infoBody.querySelector('[data-modal-kind-body="tailscale"]');
      wireIndicatorSwitches(tailscaleModal, 'tailscale', (seat, desired) => runTailscaleSwitchAction(tailscaleModal, seat, desired));
      const vpnModal = infoBody.querySelector('[data-modal-kind-body="openvpn"]');
      wireIndicatorSwitches(vpnModal, 'vpn', (seat, desired) => runVpnServiceSwitchAction(vpnModal, seat, desired));
      vpnModal?.querySelectorAll('[data-vpn-manage-keys]').forEach(button => {
        if (button.dataset.vpnManageKeysBound === 'true') return;
        button.dataset.vpnManageKeysBound = 'true';
        button.addEventListener('click', event => {
          event.preventDefault();
          if (!headerState.isAdmin) return;
          closeInfoModal();
          void (async () => {
            try {
              await showPane('admin');
              if (!headerState.isAdmin) return;
              const opener = document.querySelector('[data-pane-panel="admin"] button[data-crown-dialog-open="admin-user-keys"]');
              if (opener instanceof HTMLButtonElement && !opener.disabled) opener.click();
              else showCoronatioToast('Your Keys are unavailable.', 'error');
            } catch (_) {
              showCoronatioToast('Your Keys are unavailable.', 'error');
            }
          })();
        });
      });
      // At this kit pin, the form owns the seats for its unseated submit button.
      infoBody.querySelectorAll('form[data-vpn-submit-to]').forEach(form => {
        const button = form.querySelector('button');
        if (!button) return;
        button.dataset.method = 'POST';
        button.dataset.modalFetch = form.dataset.vpnSubmitTo;
        if (form.dataset.vpnLogin) button.dataset.transmissionService = form.dataset.vpnLogin;
        const protocol = form.querySelector('[data-vpn-protocol]');
        if (protocol) {
          button.dataset.vpnSettingsSave = '';
          protocol.addEventListener('change', () => { button.disabled = transmissionServiceBusy() || !vpnProtocolLabel(protocol.value); });
        }
        form.addEventListener('submit', event => runAction(event, button));
      });
    }
    function openInfoModal(title, kind = 'status', opener = document.activeElement) {
      const newVpnOpening = kind === 'openvpn' &&
        !(isInfoModalOpen() && infoBody.querySelector('[data-modal-kind-body="openvpn"]'));
      if (infoBody.querySelector('[data-modal-kind-body="power-meter"]')) cancelPowerCalibrationEditing();
      infoModalGeneration += 1;
      clearTransmissionSecrets();
      infoTitle.textContent = title;
      infoBackdrop.dataset.size = kind === 'services' ? 'large' : 'medium';
      resetInfoSave(kind);
      infoBody.innerHTML = modalTemplate(kind);
      if (kind === 'internet') renderInternetModalSeats(infoBody.querySelector('[data-modal-kind-body="internet"]'));
      const tailscaleModal = kind === 'tailscale' && infoBody.querySelector('[data-modal-kind-body="tailscale"]');
      if (tailscaleModal) {
        showTailscaleManagement(tailscaleModal, false);
        setTailscaleModalView(tailscaleModal);
        const feedback = tailscaleModal.querySelector('[data-tailscale-feedback]');
        if (feedback) setTailscaleFeedback(tailscaleModal, '');
        wireTailscaleInputs(tailscaleModal);
      }
      if (window.htmx) window.htmx.process(infoBody);
      if (!isInfoModalOpen()) {
        // The browser restores the element focused before showModal().
        if (opener instanceof HTMLElement) opener.focus();
        infoBackdrop.showModal();
        document.body.classList.add('crown-dialog-open');
      }
      wireModalFetches();
      const look = newVpnOpening ? requestVpnLook() : null;
      const initialReads = hydrateModalRouteReads(kind);
      if (look) {
        void refreshVpnModalAfterLook(look, initialReads, infoModalGeneration,
          infoBody.querySelector('[data-modal-kind-body="openvpn"]'), headerState.isAdmin);
      }

      const transmissionModal = kind === 'openvpn' && infoBody.querySelector('[data-modal-kind-body="openvpn"]');
      if (transmissionModal) {
        setVpnModalView(transmissionModal);
        if (headerState.isAdmin) void hydrateTransmissionAdminReads(infoModalGeneration, transmissionModal);
      }
      if (kind === 'power-meter') {
        const generation = infoModalGeneration;
        const modal = infoBody.querySelector('[data-modal-kind-body="power-meter"]');
        setPowerModalView(modal);
        wirePowerCalibrationControls(generation, modal);
        void loadPowerUsage(generation, modal, headerState.isAdmin);
        if (headerState.isAdmin) void loadPowerCalibration(generation, modal);
        renderPowerModal();
      }
    }
    function closeInfoModal() {
      if (isInfoModalOpen()) infoBackdrop.close();
    }
    // Escape, cancel and backdrop policy belong to the shared Crown dismissal rule.
    infoBackdrop.addEventListener('close', () => {
      // A queued close event must not reset a dialog reopened in the meantime.
      if (isInfoModalOpen()) return;
      infoBackdrop.dataset.size = 'medium';
      const powerModal = infoBody.querySelector('[data-modal-kind-body="power-meter"]');
      if (powerModal) setPowerModalView(powerModal);
      infoModalGeneration += 1;
      const vpnModal = infoBody.querySelector('[data-modal-kind-body="openvpn"]');
      const tailscaleModal = infoBody.querySelector('[data-modal-kind-body="tailscale"]');
      if (vpnModal) setVpnModalView(vpnModal);
      else if (tailscaleModal) setTailscaleModalView(tailscaleModal);
      else clearTransmissionSecrets();
      resetInfoSave('');
      if (!document.querySelector('dialog.crown-dialog:modal')) document.body.classList.remove('crown-dialog-open');
    });

    infoBody.addEventListener('click', event => {
      if (!headerState.isAdmin || !isInfoModalOpen() || !(event.target instanceof Element)) return;
      const button = event.target.closest('[data-power-open-view], [data-power-back]');
      const modal = button?.closest('[data-modal-kind-body="power-meter"]');
      const from = button?.closest('[data-power-view]');
      if (!modal || !from || from.hidden) return;
      const back = button.hasAttribute('data-power-back');
      const active = setPowerModalView(modal, back ? 'overview' : button.dataset.powerOpenView);
      active?.querySelector(back ? '[data-power-open-view="settings"]' : '[data-power-back]')?.focus();
    });
    infoBody.addEventListener('click', event => {
      if (!headerState.isAdmin || !isInfoModalOpen() || !(event.target instanceof Element)) return;
      const button = event.target.closest('[data-tailscale-open-view="tailnet"], [data-tailscale-back]');
      const modal = button?.closest('[data-modal-kind-body="tailscale"]');
      if (!modal || button.closest('[hidden]')) return;
      const back = button.hasAttribute('data-tailscale-back');
      setTailscaleModalView(modal, back ? 'overview' : 'tailnet');
      modal.querySelector(back ? '[data-tailscale-open-view="tailnet"]' : '[data-tailscale-back]')?.focus();
    });
    infoBody.addEventListener('click', event => {
      if (!headerState.isAdmin || !isInfoModalOpen() || !(event.target instanceof Element)) return;
      const button = event.target.closest('[data-vpn-open-view], [data-vpn-back]');
      const modal = button?.closest('[data-modal-kind-body="openvpn"]');
      const from = button?.closest('[data-vpn-view]');
      if (!modal || !from || from.hidden) return;
      if (button.hasAttribute('data-vpn-back')) {
        const parent = setVpnModalView(modal, button.dataset.vpnBack || 'overview');
        parent?.querySelector(`[data-vpn-open-view="${from.dataset.vpnView}"]`)?.focus();
      } else {
        setVpnModalView(modal, button.dataset.vpnOpenView)?.querySelector('[data-vpn-back]')?.focus();
      }
    });
    infoBackdrop.querySelectorAll('[data-info-modal-close]').forEach(button => button.addEventListener('click', closeInfoModal));
    document.querySelectorAll('[data-indicator]').forEach(button => button.addEventListener('click', () => openInfoModal(button.dataset.modalTitle, button.dataset.modalKind, button)));
    adminButton?.addEventListener('click', async event => {
      if (headerState.isAdmin) await clearAdminMode();
      else openPinModal('enter', event.currentTarget);
    });
    changePinButton?.addEventListener('click', event => openPinModal('change', event.currentTarget));
    modalBackdrop?.querySelectorAll('[data-pin-cancel]').forEach(button => button.addEventListener('click', () => closePinModal()));
    function attendancePinFailureMessage(response, result, jsonValid) {
      if (!response || response.status === 503) return "Crown can't reach Caduceus";
      if (response.status === 401) return 'Invalid PIN';
      if (!jsonValid) return "Crown can't reach Caduceus";
      if (!response.ok) {
        return typeof result?.firstMissingSignal === 'string' && result.firstMissingSignal
          ? result.firstMissingSignal
          : 'PIN check unavailable';
      }
      return null;
    }
    function adminScreenLoadFailureMessage() {
      return 'Admin screen failed to load. Reload the page.';
    }
    async function invalidatePinAttendanceProof(attendance, documentIncarnation) {
      if (!attendance || !documentIncarnation) return;
      try {
        await fetch('/api/v1/attendance/invalidate', {
          method: 'POST',
          headers: {
            'X-Caduceus-Document': documentIncarnation,
            'X-Caduceus-Attendance': attendance,
          },
          cache: 'no-store',
        });
      } catch (_) {
        // The local projection still becomes guest if invalidation is unavailable.
      }
    }
    function discardFailedAdminAdmission() {
      coronatioAttendanceRuntime.currentAttendance = null;
      try {
        document.querySelectorAll('[data-admin-document-patch-owned], [data-admin-document-patch="true"]').forEach(node => {
          try { node.remove(); } catch (_) {}
        });
      } catch (_) {}
      try {
        const reset = setAdminMode(false);
        Promise.resolve(reset).catch(() => {});
      } catch (_) { headerState.isAdmin = false; }
      try { removeAdminDocumentPatch(); } catch (_) {}
      coronatioAttendanceRuntime.currentAttendance = null;
    }
    async function failAdminAdmission(attendance, documentIncarnation, isCurrent) {
      if (isCurrent() || (attendance && coronatioAttendanceRuntime.currentAttendance === attendance)) {
        discardFailedAdminAdmission();
        if (isCurrent()) modalMessage.textContent = adminScreenLoadFailureMessage();
      }
      // Keep submissions serialized until the abandoned proof is retired. The fetch
      // decorator would replace the explicit proof if another attendance were active.
      if (!coronatioAttendanceRuntime.currentAttendance) {
        await invalidatePinAttendanceProof(attendance, documentIncarnation);
      }
    }
    let pinSubmissionPending = false;
    async function submitPin() {
      if (pinSubmissionPending || !modalBackdrop?.open) return;
      pinSubmissionPending = true;
      const confirmButton = document.querySelector('[data-pin-confirm-button]');
      if (confirmButton) confirmButton.disabled = true;
      try {
      if (modalMode === 'change') {
        if (!changeCurrentPinInput.value || !newPinInput.value || !confirmPinInput.value) { modalMessage.textContent = 'Please fill in all fields'; return; }
        if (newPinInput.value !== confirmPinInput.value) { modalMessage.textContent = 'New PINs do not match'; return; }
        try { const response = await fetch('/api/v1/attendance/change-pin', { method: 'POST', headers: { 'Content-Type': 'application/json' }, cache: 'no-store', body: JSON.stringify({ currentPin: changeCurrentPinInput.value, newPin: newPinInput.value }) }); const result = await response.json().catch(() => ({}));
          if (!response.ok || result.ok !== true) { const returnedError = result?.error || result?.message || (result?.firstMissingSignal !== 'none' ? result?.firstMissingSignal : ''); modalMessage.textContent = returnedError || 'Failed to change PIN'; return; }
        } catch (_) { modalMessage.textContent = 'Failed to change PIN'; return; }
        closePinModal();
        showCoronatioToast('Admin PIN changed.', 'success');
        return;
      }
      if (modalMode === 'enter' && !currentPinInput.value) { modalMessage.textContent = 'Enter PIN'; return; }
      if (modalMode !== 'enter') return;
      const dialog = modalBackdrop;
      const generation = pinDialogGeneration;
      const admissionDocument = coronatioAttendanceRuntime.documentIncarnation;
      const isCurrent = () => dialog.isConnected && dialog.open && modalMode === 'enter'
        && generation === pinDialogGeneration && admissionDocument === coronatioAttendanceRuntime.documentIncarnation
        && !coronatioAttendanceRuntime.inactivityHeadless;
      let response;
      try {
        response = await fetch('/api/v1/attendance/open', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ pin: currentPinInput.value }) });
      } catch (_) {
        if (isCurrent()) modalMessage.textContent = attendancePinFailureMessage(null, null, false);
        return;
      }
      let result = null;
      let jsonValid = true;
      try { result = await response.json(); } catch (_) { jsonValid = false; }
      const openedAttendance = typeof result?.attendance === 'string' ? result.attendance : null;
      if (!isCurrent()) {
        await failAdminAdmission(openedAttendance, admissionDocument, isCurrent);
        return;
      }
      const failure = attendancePinFailureMessage(response, result, jsonValid);
      if (failure) { modalMessage.textContent = failure; return; }
      if (response.status !== 200) {
        await failAdminAdmission(openedAttendance, admissionDocument, isCurrent);
        return;
      }
      // His word 2026-11-08: admin-in clobbers every other attempt until it settles.
      const hold = immortalFloor.holdForAdminAdmission();
      tabBarDroppedDuringAdmission = false;
      let admitted = false;
      try {
        if (result?.admin !== true || !openedAttendance
            || typeof result.adminPatch !== 'string' || !result.adminPatch
            || typeof result.adminTabs !== 'string' || !result.adminTabs) throw new Error('attendance admin projection contract missing');
        modalMessage.textContent = '✓ Admin access confirmed. Loading…';
        if (!(await installAdminDocumentPatch(result.adminPatch, result.adminTabs, openedAttendance, isCurrent))) throw new Error('admin document patch was not installed');
        await new Promise(resolve => requestAnimationFrame(resolve));
        if (isCurrent() && coronatioAttendanceRuntime.currentAttendance === openedAttendance) {
          admitted = await setAdminMode(true, { admission: true, hold }) === true;
        }
      } catch (_) {
        admitted = false;
      } finally {
        immortalFloor.releaseAdminAdmission(hold);
      }
      if (!admitted || !isCurrent() || coronatioAttendanceRuntime.currentAttendance !== openedAttendance) {
        await failAdminAdmission(openedAttendance, admissionDocument, isCurrent);
        return;
      }
      closePinModal();
      if (tabBarDroppedDuringAdmission) {
        tabBarDroppedDuringAdmission = false;
        refreshTabBar(currentActiveTabId()).catch(() => {});
      }
      } finally {
        pinSubmissionPending = false;
        if (confirmButton) confirmButton.disabled = false;
      }
    }
    const pinConfirmButton = document.querySelector('[data-pin-confirm-button]');
    pinConfirmButton?.addEventListener('click', event => { event.preventDefault(); void submitPin(); });
    for (const [formSelector, inputSelector] of [
      ['[data-pin-enter-form]', '[data-pin-current]'],
      ['[data-pin-change-form]', '[data-pin-change-current], [data-pin-new], [data-pin-confirm]']
    ]) {
      const form = modalBackdrop?.querySelector(formSelector);
      form?.addEventListener('submit', event => { event.preventDefault(); void submitPin(); });
      form?.querySelectorAll(inputSelector).forEach(input => input.addEventListener('keydown', event => {
        if (event.key !== 'Enter' || event.isComposing) return;
        event.preventDefault();
        void submitPin();
      }));
    }
    async function enterInactivityHeadless() {
      if (coronatioAttendanceRuntime.inactivityHeadless) return;
      coronatioAttendanceRuntime.inactivityHeadless = true;
      try {
        if (coronatioAttendanceRuntime.currentAttendance) await fetch('/api/v1/attendance/invalidate', { method: 'POST', cache: 'no-store' });
      } catch (_) { /* Browser projection still becomes guest when invalidation is unavailable. */ }
      coronatioAttendanceRuntime.currentAttendance = null;
      closeAllCoronatioModals();
      removeAdminDocumentPatch();
      if (headerState.isAdmin) { headerState.isAdmin = false; applyAdminDomState(); }
      [pulseStream, coreStream].forEach(stream => { try { stream?.close(); } catch (_) {} });
      pulseStream = null; pulseStreamId = null; coreStream = null; coreStreamId = null;
      document.documentElement.dataset.connectionState = 'headless';
      showPane('headless');
    }
    if (!coronatioAttendanceRuntime.recordEligibleActivity) {
      const ATTENDANCE_TOUCH_THROTTLE_MS = 60 * 1000;
      coronatioAttendanceRuntime.recordEligibleActivity = () => { const now = Date.now(); coronatioAttendanceRuntime.lastEligibleActivity = now; if (!coronatioAttendanceRuntime.currentAttendance || coronatioAttendanceRuntime.inactivityHeadless || now - coronatioAttendanceRuntime.lastAttendanceTouch < ATTENDANCE_TOUCH_THROTTLE_MS) return; coronatioAttendanceRuntime.lastAttendanceTouch = now; void fetch('/api/v1/attendance/touch', { method: 'POST', cache: 'no-store' }).catch(() => {}); };
      const activityCensusListener = event => { if (event.isTrusted === false) return; coronatioAttendanceRuntime.recordEligibleActivity(); };
      ['click', 'pointerdown', 'touchstart', 'keydown', 'input', 'scroll'].forEach(type => document.addEventListener(type, activityCensusListener, { capture: true, passive: true }));
      coronatioAttendanceRuntime.inactivitySeconds = null;
      coronatioAttendanceRuntime.inactivityLimitPending = false;
      const readInactivityLimit = async () => {
        if (coronatioAttendanceRuntime.inactivitySeconds !== null || coronatioAttendanceRuntime.inactivityLimitPending) return;
        coronatioAttendanceRuntime.inactivityLimitPending = true;
        try {
          const response = await fetch('/api/status/attendance/limit', { cache: 'no-store' });
          if (!response.ok) return;
          const result = await response.json();
          if (result?.ok === true && Number.isSafeInteger(result.seconds) && result.seconds > 0) {
            coronatioAttendanceRuntime.inactivitySeconds = result.seconds;
          }
        } catch (_) { /* Retry on the next tick. */ }
        finally { coronatioAttendanceRuntime.inactivityLimitPending = false; }
      };
      void readInactivityLimit();
      coronatioAttendanceRuntime.inactivityInterval = window.setInterval(() => {
        if (coronatioAttendanceRuntime.inactivitySeconds === null) void readInactivityLimit();
        else if (Date.now() - coronatioAttendanceRuntime.lastEligibleActivity >= coronatioAttendanceRuntime.inactivitySeconds * 1000) enterInactivityHeadless();
      }, 60 * 1000);
      coronatioAttendanceRuntime.activityCensusInstallCount++;
    }
    let pulseStream = null;
    let pulseRenewTimer = null;
    let pulseStreamId = null;
    let pulseStaleTimer = null;
    let pulseLastActivityAt = 0;
    let coreStream = null;
    let coreRenewTimer = null;
    let coreStreamId = null;
    const sseReconnectBaseDelayMs = 1000;
    const sseReconnectMaxDelayMs = 30000;
    let coreReconnectDelayMs = sseReconnectBaseDelayMs;
    let pulseReconnectDelayMs = sseReconnectBaseDelayMs;
    const pulseStaleTimeoutMs = 20000;
    async function setStreamMembership(family, streamId, action) {
      if (!streamId) return null;
      return fetch(`/api/${family}/pulse/${action}?streamId=${encodeURIComponent(streamId)}`, { method: 'POST', cache: 'no-store' });
    }
    async function upgradeOpenStreams() {
      const requests = [];
      if (pulseStreamId) requests.push(setStreamMembership('stats', pulseStreamId, 'upgrade'));
      if (coreStreamId) requests.push(setStreamMembership('core', coreStreamId, 'upgrade'));
      return Promise.all(requests);
    }
    async function downgradeOpenStreams() {
      const requests = [];
      if (pulseStreamId) requests.push(setStreamMembership('stats', pulseStreamId, 'downgrade'));
      if (coreStreamId) requests.push(setStreamMembership('core', coreStreamId, 'downgrade'));
      return Promise.all(requests);
    }
    const crownStore = (() => {
      const snapshots = new Map();
      const subscribers = new Map();
      const latest = topicId => snapshots.get(topicId);
      function subscribe(topicId, fn) {
        if (!subscribers.has(topicId)) subscribers.set(topicId, new Set());
        const listeners = subscribers.get(topicId);
        listeners.add(fn);
        fn(latest(topicId));
        return () => listeners.delete(fn);
      }
      function set(topicId, snapshot) {
        if (snapshot === latest(topicId)) return;
        if (snapshot === undefined) snapshots.delete(topicId);
        else snapshots.set(topicId, snapshot);
        subscribers.get(topicId)?.forEach(fn => fn(snapshot));
      }
      function clear() { snapshots.forEach((_, topicId) => set(topicId, undefined)); }
      return Object.freeze({ latest, subscribe, set, clear });
    })();
    window.addEventListener('coronatio:privileged-state-retired', crownStore.clear);
    const coreTopicIds = indicatorTopicIds;
    function applyCoreTopic(topicId, envelope) {
      const snapshotData = envelope?.snapshot;
      const snapshot = envelope?.status === 'snapshot' && snapshotData && typeof snapshotData === 'object' && !Array.isArray(snapshotData);
      const fallbackSignal = ({
        'internet.status': 'internet-status-unavailable',
        'tailscale.status': 'tailscale-status-unavailable',
        'vpn.status': 'vpn-status-unavailable',
        'services.status': 'services-status-unavailable',
        'power.status': 'power-usage-unavailable'
      })[topicId] || 'core-status-unavailable';
      const firstMissingSignal = readSignal(envelope, 'firstMissingSignal', 'first_missing_signal') || readSignal(snapshotData, 'firstMissingSignal', 'first_missing_signal') || fallbackSignal;
      const data = snapshot
        ? snapshotData
        : { ok: false, success: false, status: 'unavailable', firstMissingSignal };
      // The core stream can replay a cached sample after a newer action read.
      if (topicId === 'services.status' && Number.isFinite(data.ts) && data.ts < crownStore.latest(topicId)?.ts) return;
      crownStore.set(topicId, data);
      if (window.htmx) window.htmx.trigger(document.body, topicId);
      if (topicId === 'vpn.status') {
        if (isInfoModalOpen()) hydrateTransmissionModal(data);
        setVpnIndicatorState(data, snapshot ? envelope?.indicatorState : null);
      }
      if (topicId === 'internet.status') setInternetIndicatorState(data);
      if (topicId === 'tailscale.status') {
        if (isInfoModalOpen() && infoBody.querySelector('[data-modal-kind-body="tailscale"]')) hydrateTailscaleModal(data);
        else setTailscaleIndicatorState(data);
      }
      if (topicId === 'services.status') {
        setServicesIndicatorState(data);
        if (isInfoModalOpen() && infoBody.querySelector('[data-modal-kind-body="services"]')) hydrateServicesModal(data);
      }
      if (topicId === 'power.status') {
        const powerData = snapshot ? data : unavailablePowerUsage(snapshotData, fallbackSignal, firstMissingSignal);
        setPowerUsage(powerData);
      }
    }
    function scheduleCoreRenewal(route) {
      if (coreRenewTimer) window.clearTimeout(coreRenewTimer);
      if (!route) return;
      coreRenewTimer = window.setTimeout(async () => {
        try { await fetch(route, { method: 'POST', cache: 'no-store' }); } catch (_) {}
        if (coreStream && coreStream.readyState !== EventSource.CLOSED) scheduleCoreRenewal(route);
      }, 15000);
    }
    function connectCoreStream() {
      if (coronatioAttendanceRuntime.inactivityHeadless || !window.EventSource || coreStream) return;
      coreStream = new EventSource('/api/core/pulse');
      coreStream.addEventListener('core.open', event => {
        let data = {};
        try { data = JSON.parse(event.data || '{}'); } catch (_) {}
        coreStreamId = data.streamId || event.lastEventId || null;
        coreReconnectDelayMs = sseReconnectBaseDelayMs;
        scheduleCoreRenewal(data.renewRoute);
        if (headerState.isAdmin) void setStreamMembership('core', coreStreamId, 'upgrade');
      });
      coreTopicIds.forEach(topicId => coreStream.addEventListener(topicId, event => {
        try { applyCoreTopic(topicId, JSON.parse(event.data || '{}')); } catch (_) {}
      }));
      coreStream.addEventListener('core.expired', () => {
        coreStream.close(); coreStream = null; coreStreamId = null;
        const delayMs = coreReconnectDelayMs;
        coreReconnectDelayMs = Math.min(coreReconnectDelayMs * 2, sseReconnectMaxDelayMs);
        window.setTimeout(connectCoreStream, delayMs);
      });
    }
    bootstrapAdminMode();
    void requestVpnLook();
    connectCoreStream();
    function eligibleRegularTabs() { return tabs.filter(tab => tab.dataset.visibility !== 'hidden' && tab.dataset.adminOnly !== 'true'); }
    function visibleTabs() { return headerState.isAdmin ? tabs.filter(tab => tab.dataset.pane !== fallbackTab) : eligibleRegularTabs(); }
    function firstVisibleTab() { return eligibleRegularTabs()[0]?.dataset.pane || fallbackTab; }
    function currentActiveTabId() { if (coronatioAttendanceRuntime.inactivityHeadless) return 'headless'; return tabs.find(tab => tab.getAttribute('aria-selected') === 'true')?.dataset.pane || fallbackTab; }
    function canStarTab(id) { return eligibleRegularTabs().some(tab => tab.dataset.pane === id); }
    function sessionLawfulTab(id) {
      const tab = tabs.find(candidate => candidate.dataset.pane === id);
      return Boolean(tab && (headerState.isAdmin || (tab.dataset.visibility !== 'hidden' && tab.dataset.adminOnly !== 'true')));
    }
    function lawfulPaneCandidate(id) {
      if (coronatioAttendanceRuntime.inactivityHeadless) return 'headless';
      return sessionLawfulTab(id) ? id : firstVisibleTab();
    }
    function applyTabBarVisibility() {
      if (!tabBar) return;
      const selected = currentActiveTabId();
      const bareFloor = immortalFloorShell?.dataset.immortalFloorState === 'BareFloor';
      const hidden = coronatioAttendanceRuntime.inactivityHeadless
        || (!bareFloor && !headerState.isAdmin && (selected === fallbackTab || eligibleRegularTabs().length <= 1));
      tabBar.classList.toggle('hidden', hidden);
      tabBar.dataset.hidden = String(hidden);
    }
    function paintStarredTab(id) {
      tabs.forEach(tab => {
        const starred = tab.dataset.pane === id;
        const button = tab.querySelector('[data-tab-star]');
        if (button) {
          button.classList.toggle('fas', starred);
          button.classList.toggle('far', !starred);
          button.setAttribute('aria-pressed', String(starred));
          button.title = starred ? tab.querySelector('.tab-name').textContent + ' tab is starred' : 'Star ' + tab.querySelector('.tab-name').textContent + ' tab';
        }
      });
    }
    function setStarredTab(id) {
      if (!canStarTab(id)) return;
      tabState.starredTab = id;
      saveTabState(tabState);
      paintStarredTab(id);
    }
    function browserFavoriteTab() {
      try { const saved = JSON.parse(localStorage.getItem(storageKey) || '{}'); return typeof saved.starredTab === 'string' ? saved.starredTab : null; }
      catch (_) { return null; }
    }
    function renderedApplianceFavoriteTab() { return tabs.find(tab => tab.querySelector('[data-tab-star][aria-pressed="true"]'))?.dataset.pane || null; }
    function paintEffectiveFavoriteTab(applianceFavorite = renderedApplianceFavoriteTab()) {
      const browserFavorite = browserFavoriteTab();
      const effective = canStarTab(browserFavorite) ? browserFavorite : (canStarTab(applianceFavorite) ? applianceFavorite : null);
      if (effective) paintStarredTab(effective);
      return effective;
    }
    let tabBarDroppedDuringAdmission = false;
    async function refreshTabBar(activeTabId = currentActiveTabId()) {
      if (!tabBar) return;
      const requestedAttendance = coronatioAttendanceRuntime.currentAttendance;
      const activeParam = activeTabId ? '?active=' + encodeURIComponent(activeTabId) : '';
      const response = await fetch('/api/tab-bar' + activeParam);
      if (!response.ok) return null;
      const html = await response.text();
      // A tab-bar body paints only under the attendance it was asked under, and never across an admin admission.
      if (window.immortalFloor?.adminAdmissionHeld) { tabBarDroppedDuringAdmission = true; return null; }
      if (requestedAttendance !== coronatioAttendanceRuntime.currentAttendance) return null;
      replaceTabBar(html);
      return currentActiveTabId();
    }
    function reconcileAdmittedPaneHosts() { if (!immortalFloorGuestSlot) return; const declaredPaneIds = new Set(tabs.map(tab => tab.dataset.pane).filter(Boolean));
      panes.filter(pane => pane.dataset.admittedPaneHost === 'true' && !declaredPaneIds.has(pane.dataset.panePanel)).forEach(pane => pane.remove()); for (const tab of tabs) { const id = tab.dataset.pane; if (!id || panes.some(pane => pane.dataset.panePanel === id)) continue;
        const pane = document.createElement('section'); pane.className = 'pane'; pane.id = 'pane-' + id;
        pane.dataset.panePanel = id; pane.dataset.viewPanel = id; pane.dataset.admittedPaneHost = 'true'; pane.dataset.immortalFloorLayer = '2';
        pane.setAttribute('role', 'tabpanel'); pane.setAttribute('aria-label', tab.querySelector('.tab-name')?.textContent?.trim() || id); pane.setAttribute('aria-hidden', 'true'); immortalFloorGuestSlot.appendChild(pane); }
      panes = [...document.querySelectorAll('[data-pane-panel]')]; }
    function replaceTabBar(html) { if (!tabBar) return;
      const previouslyActive = currentActiveTabId();
      tabBar.innerHTML = html;
      tabs = [...document.querySelectorAll('[data-pane]')];
      if (sessionLawfulTab(previouslyActive)) {
        tabs.forEach(tab => { const active = tab.dataset.pane === previouslyActive; tab.setAttribute('aria-selected', String(active)); tab.classList.toggle('active', active); });
      }
      reconcileAdmittedPaneHosts();
      if (window.htmx) window.htmx.process(tabBar);
      bindTabControls();
      paintEffectiveFavoriteTab();
      applyTabBarVisibility();
    }
    function clearPulseRenewal() {
      if (pulseRenewTimer) window.clearTimeout(pulseRenewTimer);
      pulseRenewTimer = null;
    }
    function viewportFamilyAdmitted(id) {
      return Boolean(
        document.querySelector(`[data-pane-panel="${id}"]`) &&
        window.getImmortalFloorState?.() === 'Seated' &&
        document.visibilityState === 'visible' &&
        currentActiveTabId() === id
      );
    }
__PANE_STRUCTURE_OWNER__
__NATIVE_HTMX_OWNER__
    document.addEventListener('visibilitychange', () => {
      const changed = window.immortalFloor?.visibilityChanged?.();
      if (changed && document.visibilityState !== 'visible') cancelXeniaColdRetries(null);
      if (changed) reconcileViewportStreamFamily();
    });
    function pullHeldElementFragments() {
      const activePane = lawfulPaneCandidate(currentActiveTabId());
      if ((activePane === 'portals' || activePane === 'stats') && viewportFamilyAdmitted(activePane)) {
        return (elementsChangedConsumers.get(activePane)?.() || Promise.resolve(false)).then(() => activePane);
      }
      return Promise.resolve(activePane);
    }
    function closeViewportStreamFamily(preserveDiskSnapshot = false) {
      if (!preserveDiskSnapshot) retireAdminDiskSnapshot();
      clearPulseRenewal();
      if (pulseStaleTimer) window.clearTimeout(pulseStaleTimer);
      pulseStaleTimer = null;
      if (pulseStream) pulseStream.close();
      pulseStream = null;
      pulseStreamId = null;
    }
    function resumeIncompleteNativeReads(active) {
      if (!window.htmx) return;
      const pane = document.querySelector(`[data-pane-panel="${CSS.escape(active)}"]`);
      if (!pane) return;
      if (active === 'admin') pane.querySelectorAll('[data-service-card]').forEach(card => {
        const label = card.querySelector('.toggle-label');
        if (label && (/^Loading/i.test(label.textContent.trim()) || /^admin is still loading/i.test(label.textContent.trim()))) {
          window.htmx.process(card); window.htmx.trigger(card, 'admin-ready');
        }
      });
      if (active === 'portals') {
        const grid = pane.querySelector('[data-portals-grid]');
        const skeleton = grid?.querySelector(':scope > .ui-skeleton, [data-portals-loading]');
        const loading = grid?.querySelector('[data-portals-loading] p');
        if (grid && (skeleton || (loading && (/^Loading/i.test(loading.textContent.trim()) || /^portals is still loading/i.test(loading.textContent.trim()))))) {
          window.htmx.process(grid); window.htmx.trigger(grid, 'portals-admitted');
        }
      }
      if (active === 'upload') {
        const treeRead = pane.querySelector('[data-upload-tree-read-status]');
        if (treeRead && (/^Directory contents load after/i.test(treeRead.textContent.trim()) || /^upload is still loading/i.test(treeRead.textContent.trim()))) {
          window.htmx.process(treeRead); window.htmx.trigger(treeRead, 'upload-tree-admitted');
        }
      }
      if (active === 'linker') {
        const readback = pane.querySelector('[data-linker-readback]');
        const status = readback?.querySelector('[data-linker-read-status]');
        if (readback && status && (/loads after this view is admitted/i.test(status.textContent) || /^linker is still loading/i.test(status.textContent.trim()))) {
          window.htmx.process(readback); window.htmx.trigger(readback, 'linker-readback');
        }
      }
    }
    function reconcileViewportStreamFamily() {
      closeViewportStreamFamily(true);
      if (document.visibilityState !== 'visible') {
        const hiddenGuest = window.immortalFloor?.activeGuest;
        if (hiddenGuest) scaffoldRegistry.retire(hiddenGuest, 'Document hidden');
        return;
      }
      if (window.getImmortalFloorState?.() !== 'Seated') return;
      const active = currentActiveTabId();
      if (!viewportFamilyAdmitted(active)) return;
      let binding = scaffoldRegistry.capture(active);
      if (!binding) binding = scaffoldRegistry.bind(active);
      const activePane = panes.find(pane => pane.dataset.panePanel === active);
      if (binding && activePane) window.startGuestScaffoldSlots?.(active, activePane, binding);
      resumeIncompleteNativeReads(active);
      if (active === 'stats') { hydrateStats(); connectPulseStream(); }
      if (active === 'upload') hydrateUploadPolicy();
      if (active === 'test') hydrateTestNetworkCatalog();
      if (active === 'devices' && headerState.isAdmin) adminClients?.hydrateDevices();
      if (active === 'backblaze' && headerState.isAdmin) adminClients?.hydrateBackblaze();
      if (active === 'portals') connectPulseStream();
      if (active === 'admin') {
        if (adminDocumentPatchPendingHydration && window.htmx) adminDocumentPatchPendingHydration = false;
        reconcileAdminDiskSnapshot();
      }
    }
    function schedulePulseRenewal(renewRoute) {
      clearPulseRenewal();
      if (!renewRoute) return;
      pulseRenewTimer = window.setTimeout(async () => {
        try { await fetch(renewRoute, { method: 'POST', cache: 'no-store' }); }
        catch (_) {}
        if (pulseStream && pulseStream.readyState !== EventSource.CLOSED) schedulePulseRenewal(renewRoute);
      }, 15000);
    }
    function setStatsPulseStaleSignal(stale) {
      const root = document.querySelector('[data-scaffold-root][data-guest-id="stats"]');
      if (!root) return;
      root.dataset.pulseState = stale ? 'stale' : 'live';
      let status = root.querySelector('[data-stats-pulse-status]');
      if (!stale) { status?.remove(); return; }
      if (!status) {
        status = document.createElement('div');
        status.dataset.statsPulseStatus = 'stale';
        status.className = 'stats-pulse-status';
        status.setAttribute('role', 'status');
        root.prepend(status);
      }
      status.textContent = 'Live stats connection is stale. Reconnecting…';
    }
    function armPulseStaleWatchdog() {
      if (pulseStaleTimer) window.clearTimeout(pulseStaleTimer);
      pulseLastActivityAt = Date.now();
      pulseStaleTimer = window.setTimeout(() => {
        if (!pulseStream) return;
        const quietFor = Date.now() - pulseLastActivityAt;
        if (quietFor >= pulseStaleTimeoutMs) {
          setStatsPulseStaleSignal(true);
          reconnectPulseStream();
        } else armPulseStaleWatchdog();
      }, pulseStaleTimeoutMs);
    }
    function markPulseLiveness() {
      pulseLastActivityAt = Date.now();
      setStatsPulseStaleSignal(false);
      armPulseStaleWatchdog();
    }
    function reconnectPulseStream() {
      closeViewportStreamFamily();
      const delayMs = pulseReconnectDelayMs;
      pulseReconnectDelayMs = Math.min(pulseReconnectDelayMs * 2, sseReconnectMaxDelayMs);
      if (viewportFamilyAdmitted('stats') || viewportFamilyAdmitted('portals')) window.setTimeout(() => {
        if (viewportFamilyAdmitted('stats') || viewportFamilyAdmitted('portals')) connectPulseStream();
      }, delayMs);
    }
    function connectPulseStream() {
      if (!window.EventSource || !(viewportFamilyAdmitted('stats') || viewportFamilyAdmitted('portals'))) return;
      clearPulseRenewal();
      if (pulseStream) pulseStream.close();
      pulseStream = new EventSource('/api/stats/pulse');
      armPulseStaleWatchdog();
      pulseStream.addEventListener('pulse.open', event => {
        markPulseLiveness();
        let data = {};
        try { data = JSON.parse(event.data || '{}'); } catch (_) {}
        pulseStreamId = data.streamId || event.lastEventId || null;
        pulseReconnectDelayMs = sseReconnectBaseDelayMs;
        schedulePulseRenewal(data.renewRoute || (pulseStreamId ? '/api/stats/pulse/renew?streamId=' + encodeURIComponent(pulseStreamId) : null));
        if (headerState.isAdmin) void setStreamMembership('stats', pulseStreamId, 'upgrade');
      });
      pulseStream.addEventListener('tabs.changed', () => {
        const active = currentActiveTabId();
        refreshTabBar(active).then(selected => { if (selected) showPane(selected); }).catch(() => {});
      });
      pulseStream.addEventListener('elements.changed', () => {
        pullHeldElementFragments().catch(() => {});
      });
      pulseStream.addEventListener('stats.tick', () => {
        markPulseLiveness();
        hydrateStats().catch(() => {});
      });
      pulseStream.addEventListener('pulse.expired', reconnectPulseStream);
      pulseStream.addEventListener('error', () => {
        if (pulseStream && pulseStream.readyState === EventSource.CLOSED) {
          setStatsPulseStaleSignal(true);
          reconnectPulseStream();
        }
      });
    }
__IMMORTAL_FLOOR_OWNER__
    async function AdminChromeProjection(previousActive, hold) {
      const selectedGuest = lawfulPaneCandidate(previousActive);
      const activePane = panes.find(pane => pane.dataset.panePanel === selectedGuest && pane.classList.contains('active'));
      const keepSeatedIframe = selectedGuest === previousActive
        && immortalFloor.hasHealthySeatedGuest(selectedGuest)
        && Boolean(activePane?.querySelector(':scope > .cartridge-viewport > iframe, :scope > iframe'));
      try {
        await showPane(selectedGuest, { refresh: !keepSeatedIframe, adminAdmission: hold });
      } catch (error) {
        console.warn('[coronatio] admin admission projection fault', error?.message || error);
      }
      return immortalFloor.hasHealthySeatedGuest(selectedGuest) && currentActiveTabId() === selectedGuest;
    }
    async function runFavoriteLadder({ startAt = 1, useHash = false } = {}) {
      const regular = eligibleRegularTabs().map(tab => tab.dataset.pane).filter(Boolean);
      if (regular.length === 0) return showPane(fallbackTab, { detail: 'This device is locked down.' });
      let selected = null;
      if (useHash && startAt <= 0) { const requested = location.hash.slice(1); if (requested && sessionLawfulTab(requested)) { selected = requested; history.replaceState(history.state, document.title, location.pathname + location.search); } }
      const browserFavorite = browserFavoriteTab();
      if (!selected && startAt <= 1 && canStarTab(browserFavorite)) selected = browserFavorite;
      let applianceFavorite = renderedApplianceFavoriteTab();
      if (!selected && startAt <= 2) { try { const favorite = await fetch('/api/favorites', { cache: 'no-store' }).then(response => response.ok ? response.json() : null); if (favorite?.starredTab) { applianceFavorite = favorite.starredTab; if (canStarTab(applianceFavorite)) selected = applianceFavorite; } } catch (_) {} }
      selected = selected || (canStarTab(applianceFavorite) ? applianceFavorite : regular[0]);
      paintEffectiveFavoriteTab(applianceFavorite);
      for (const candidate of [selected, ...regular.filter(id => id !== selected)]) {
        const visibilityEpoch = window.immortalFloor?.visibilityEpoch;
        if (await showPane(candidate)) return true;
        if (document.visibilityState !== 'visible' || (visibilityEpoch !== undefined && window.immortalFloor?.visibilityEpoch !== visibilityEpoch)) return false;
        if (window.getImmortalFloorState?.() === 'BareFloor') return false;
      }
      return showPane(fallbackTab);
    }
    function bindTabControls() {
      tabs.forEach(tab => {
        if (tab.dataset.immortalFloorBound === 'true') return;
        tab.dataset.immortalFloorBound = 'true';
        tab.addEventListener('click', event => {
          if (event.target.closest('button')) return;
          event.preventDefault();
          if (sessionLawfulTab(tab.dataset.pane)) showPane(tab.dataset.pane);
        });
        tab.addEventListener('keydown', event => { if (event.key === 'Enter' || event.key === ' ') { event.preventDefault(); showPane(tab.dataset.pane); } });
      });
      document.querySelectorAll('[data-tab-star]').forEach(button => button.addEventListener('click', event => {
        event.stopPropagation();
        if (canStarTab(button.dataset.tabStar)) setStarredTab(button.dataset.tabStar);
      }));
      document.querySelectorAll('[data-tab-visibility-toggle]').forEach(button => button.addEventListener('click', async event => {
        event.stopPropagation();
        const id = button.dataset.tabVisibilityToggle;
        const visible = button.dataset.visible !== 'true';
        try {
          const response = await fetch('/api/tabs/visibility', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ tab: id, visible }) });
          const body = await response.text();
          if (!response.ok) {
            let message = body.trim() || `Failed to toggle visibility for ${id}`;
            let signals = [message];
            try {
              const error = JSON.parse(body);
              signals = [error.firstMissingSignal, error.error, error.message].filter(value => typeof value === 'string' && value && value !== 'none');
              message = signals[0] || `Failed to toggle visibility for ${id}`;
            } catch (_) {
              const parsed = new DOMParser().parseFromString(body, 'text/html');
              const signal = parsed.querySelector('[data-first-missing-signal]')?.dataset.firstMissingSignal;
              message = signal || parsed.body.textContent.trim() || message;
              signals = [signal, message];
            }
            if (signals.includes('admin-session-required')) { showCoronatioToast('Admin session expired — re-enter PIN', 'error'); setAdminMode(false); openPinModal('enter'); return; }
            showCoronatioToast(message, 'error'); return;
          }
          if (tabBar) replaceTabBar(body);
          await refreshElementFragment(id);
        } catch (_) { showCoronatioToast(`Failed to toggle visibility for ${id}`, 'error'); return; }
        const active = tabs.find(tab => tab.getAttribute('aria-selected') === 'true');
        if (!active || !sessionLawfulTab(active.dataset.pane)) showPane(firstVisibleTab());
      }));
    }
    reconcileAdmittedPaneHosts();
    bindTabControls();
    document.querySelector('[data-crown-headless-reload]')?.addEventListener('click', () => window.location.reload());
    document.querySelector('[data-immortal-floor-refresh]')?.addEventListener('click', () => window.location.reload());
    async function fetchInto(route, target, method = 'GET') {
      const el = document.getElementById(target);