(() => {
  const script = document.currentScript;
  const factories = script.coronatioFactories;
  delete script.coronatioFactories;

  window.initializeCoronatioFace = window.initializeCoronatioFace || function () {
    if (globalThis[Symbol.for('coronatio.face.initialized.v1')] || !document.querySelector('[data-product="Coronatio"]')) return false;
    globalThis[Symbol.for('coronatio.face.initialized.v1')] = true;

    var coronatioAttendanceRuntimeKey = Symbol.for('coronatio.attendance.runtime.v1');
    var coronatioAttendanceRuntime = globalThis[coronatioAttendanceRuntimeKey];
    if (!coronatioAttendanceRuntime) {
      const nativeFetch = window.fetch.bind(window);
      coronatioAttendanceRuntime = {
        documentIncarnation: (globalThis.crypto?.randomUUID?.() || `${Date.now()}-${Math.random()}`).replace(/[^a-zA-Z0-9._-]/g, ''),
        inactivityHeadless: false,
        currentAttendance: null,
        lastEligibleActivity: Date.now(),
        lastAttendanceTouch: 0,
        fetchDecorationCount: 1,
        htmxHandlerInstallCount: 0,
        activityCensusInstallCount: 0,
      };
      const decoratedFetch = (input, init = {}) => {
        const headers = new Headers(init.headers || (input instanceof Request ? input.headers : {}));
        headers.set('X-Caduceus-Document', coronatioAttendanceRuntime.documentIncarnation);
        if (coronatioAttendanceRuntime.currentAttendance) headers.set('X-Caduceus-Attendance', coronatioAttendanceRuntime.currentAttendance);
        const sentAttendance = headers.get('X-Caduceus-Attendance');
        const pathname = new URL(input instanceof Request ? input.url : input, location.href).pathname;
        return nativeFetch(input, { ...init, headers, credentials: 'same-origin' }).then(response => {
          if (sentAttendance && response.status === 401 && pathname !== '/api/v1/attendance/open' && pathname !== '/api/v1/attendance/change-pin') {
            coronatioAttendanceRuntime.onExpiredAttendance?.(sentAttendance);
          }
          return response;
        });
      };
      Object.defineProperty(decoratedFetch, '__coronatioAttendanceDecoratorDepth', { value: 1 });
      coronatioAttendanceRuntime.decoratedFetch = decoratedFetch;
      Object.defineProperty(globalThis, coronatioAttendanceRuntimeKey, { value: coronatioAttendanceRuntime, configurable: false });
      window.fetch = decoratedFetch;
    }
    if (!coronatioAttendanceRuntime.htmxConfigRequestHandler) {
      coronatioAttendanceRuntime.htmxConfigRequestHandler = event => {
        event.detail.headers['X-Caduceus-Document'] = coronatioAttendanceRuntime.documentIncarnation;
        if (coronatioAttendanceRuntime.currentAttendance) event.detail.headers['X-Caduceus-Attendance'] = coronatioAttendanceRuntime.currentAttendance;
      };
      document.addEventListener('htmx:configRequest', coronatioAttendanceRuntime.htmxConfigRequestHandler);
      coronatioAttendanceRuntime.htmxHandlerInstallCount++;
    }
    if (!coronatioAttendanceRuntime.htmxExpiryRequests) {
      coronatioAttendanceRuntime.htmxExpiryRequests = new WeakMap();
      document.addEventListener('htmx:beforeOnLoad', event => {
        const xhr = event.detail?.xhr;
        if (Number(xhr?.status || 0) !== 401 || !String(xhr.getResponseHeader('HX-Trigger') || '').includes('coronatio:attendance-expired')) return;
        const record = { token: event.detail?.requestConfig?.headers?.['X-Caduceus-Attendance'] || null };
        coronatioAttendanceRuntime.htmxExpiryRequests.set(event.target, record);
        queueMicrotask(() => {
          if (coronatioAttendanceRuntime.htmxExpiryRequests.get(event.target) === record) coronatioAttendanceRuntime.htmxExpiryRequests.delete(event.target);
        });
      });
    }
    const appRoot = document.querySelector('[data-product="Coronatio"]');
    const tabBar = document.querySelector('[role="tablist"]');
    let tabs = [...document.querySelectorAll('[data-pane]')];
    let panes = [...document.querySelectorAll('[data-pane-panel]')];
    const immortalFloorShell = document.querySelector('[data-immortal-floor-shell]');
    const immortalFloorGuestSlot = document.querySelector('[data-immortal-floor-layer="2"]');
    panes.forEach(pane => pane.dataset.immortalFloorLayer = '2');
    const htmxOrgan = window.htmx;
    if (htmxOrgan && htmxOrgan.config) {
      htmxOrgan.config.allowScriptTags = false;
      htmxOrgan.config.selfRequestsOnly = true;
      htmxOrgan.config.includeIndicatorStyles = false;
    }
    function serviceCardFromHtmxEvent(event) {
      const detail = event.detail || {};
      for (const candidate of [detail.target, detail.elt, event.target]) {
        if (!(candidate instanceof Element)) continue;
        const card = candidate.closest('[data-service-card]');
        if (card instanceof HTMLElement) return card;
      }
      return null;
    }
    function panelFromHtmxEvent(event) {
      if (serviceCardFromHtmxEvent(event)) return null;
      const detail = event.detail || {};
      const candidate = detail.target || detail.elt || event.target;
      return candidate instanceof Element ? candidate.closest('[data-view-panel]') : null;
    }
    function faultKindFromResponse(event, fallback) {
      const text = event.detail?.xhr?.responseText || '';
      if (!text.includes('data-cartridge-fault-kind')) return fallback;
      const template = document.createElement('template');
      template.innerHTML = text;
      const fault = template.content.querySelector('[data-cartridge-fault-kind]');
      return fault instanceof HTMLElement && fault.dataset.cartridgeFaultKind ? fault.dataset.cartridgeFaultKind : fallback;
    }
    function presentCartridgeFault(kind, event) {
      const xhr = event.detail?.xhr || null;
      const floor = window.immortalFloor;
      const admission = floor?.admissionOwner(xhr);
      if (!admission) return;
      const panel = panelFromHtmxEvent(event);
      if (!(panel instanceof HTMLElement) || panel !== admission.pane) return;
      const panelId = admission.guest;
      // A structure failure belongs to this admission request; the floor's
      // admission owner decides whether an outgoing healthy view survives.
      document.documentElement.dataset.cartridgeFaultReceipt = 'typed';
      document.documentElement.dataset.cartridgeFaultLast = kind;
      showCoronatioToast(`Pane could not be loaded (${kind}).`, 'error');
      const coldFault = floor.failAdmission(xhr, kind) === true;
      if (coldFault && panelId) {
        xeniaRetryIntent = panelId;
        scheduleXeniaColdRetry(panelId);
      }
    }
    function presentServiceCardFault(kind, event) {
      const card = serviceCardFromHtmxEvent(event);
      if (!(card instanceof HTMLElement)) return false;
      const id = card.dataset.serviceCard || '';
      const existing = card.querySelector('[data-admin-toggle-card]');
      if (!(existing instanceof HTMLElement)) return false;
      // Clone the kit-rendered pill so even transport failures keep its builder-owned markup.
      const status = existing.cloneNode(true);
      status.dataset.adminToggleCard = id || 'service';
      status.dataset.serviceCardFaultKind = String(kind || 'service-card-unavailable');
      status.dataset.realState = 'Unavailable';
      delete status.dataset.realStateSource;
      status.querySelector('[data-admin-toggle-spinner]')?.remove();
      const control = status.querySelector('.ui-toggle');
      if (control instanceof HTMLElement) control.hidden = false;
      const input = status.querySelector('input[type="checkbox"]');
      if (input instanceof HTMLInputElement) {
        input.checked = false;
        input.disabled = true;
        input.setAttribute('aria-label', `${status.querySelector('.ui-informed-boolean__label')?.textContent || 'Service'} — state unavailable`);
        ['hx-post', 'hx-target', 'hx-swap', 'hx-disabled-elt', 'data-state-source'].forEach(name => input.removeAttribute(name));
      }
      const label = document.createElement('span');
      label.className = 'admin-service-unavailable';
      label.textContent = 'Unavailable';
      // The native read owner owns its retry node; keep it across fault projection.
      const readStatus = card.querySelector('[data-native-read-status]');
      card.replaceChildren(status, label, ...(readStatus ? [readStatus] : []));
      card.removeAttribute('aria-busy');
      card.dataset.serviceCardFaultKind = String(kind || 'service-card-unavailable');
      return true;
    }
    function presentHtmxFault(kind, event) {
      if (serviceCardFromHtmxEvent(event)) {
        // Other listeners still need the original input for mutation feedback.
        queueMicrotask(() => presentServiceCardFault(kind, event));
      } else {
        presentCartridgeFault(kind, event);
      }
    }
    document.body.addEventListener('htmx:timeout', event => presentHtmxFault('timeout', event));
    document.body.addEventListener('htmx:responseError', event => presentHtmxFault(faultKindFromResponse(event, 'upstream-error'), event));
    document.body.addEventListener('htmx:sendError', event => presentHtmxFault('proxy-unreachable', event));
    const xeniaColdRetries = new Map();
    const xeniaRetryDelays = [5000, 15000, 30000];
    let xeniaRetryIntent = null;
    function cancelXeniaColdRetries(nextIntent = null) {
      for (const [id, retry] of xeniaColdRetries) {
        if (retry.timer !== null) window.clearTimeout(retry.timer);
        retry.timer = null;
        if (!retry.inFlight) xeniaColdRetries.delete(id);
      }
      xeniaRetryIntent = nextIntent;
    }
    function scheduleXeniaColdRetry(id) {
      if (!id || xeniaRetryIntent !== id) return;
      let retry = xeniaColdRetries.get(id);
      if (!retry) {
        retry = { attempt: 0, timer: null, inFlight: false };
        xeniaColdRetries.set(id, retry);
      }
      if (retry.timer !== null || retry.inFlight) return;
      const delay = xeniaRetryDelays[Math.min(retry.attempt, xeniaRetryDelays.length - 1)];
      retry.timer = window.setTimeout(async () => {
        retry.timer = null;
        if (xeniaRetryIntent !== id || xeniaColdRetries.get(id) !== retry || window.getImmortalFloorState?.() === 'Seated') {
          xeniaColdRetries.delete(id);
          return;
        }
        retry.inFlight = true;
        retry.attempt += 1;
        try {
          const seated = await showPane(id, { refresh: true });
          const panel = panes.find(candidate => candidate.dataset.panePanel === id);
          if (seated === true && window.getImmortalFloorState?.() === 'Seated' && panel?.classList.contains('active')) {
            retry.inFlight = false;
            cancelXeniaColdRetries(null);
            return;
          }
        } catch (_) {}
        retry.inFlight = false;
        if (xeniaRetryIntent === id && xeniaColdRetries.get(id) === retry) scheduleXeniaColdRetry(id);
        else xeniaColdRetries.delete(id);
      }, delay);
    }
    document.body.addEventListener('click', event => {
      const tab = event.target instanceof Element ? event.target.closest('[data-pane]') : null;
      if (tab?.dataset.pane && !event.target.closest('button')) cancelXeniaColdRetries(tab.dataset.pane);
    }, true);
    document.body.addEventListener('keydown', event => {
      const tab = event.target instanceof Element ? event.target.closest('[data-pane]') : null;
      if (tab?.dataset.pane && !event.target.closest('button') && (event.key === 'Enter' || event.key === ' ')) cancelXeniaColdRetries(tab.dataset.pane);
    }, true);
    let statsHydrationInFlight = false;
    document.body.addEventListener('htmx:afterSwap', event => {
      const card = serviceCardFromHtmxEvent(event);
      if (card instanceof HTMLElement) {
        const fault = card.querySelector('[data-service-card-fault-kind]');
        if (fault instanceof HTMLElement && fault.dataset.serviceCardFaultKind) {
          card.dataset.serviceCardFaultKind = fault.dataset.serviceCardFaultKind;
        } else {
          delete card.dataset.serviceCardFaultKind;
        }
        return;
      }
      const panel = panelFromHtmxEvent(event);
      if (!(panel instanceof HTMLElement)) return;
      const xhr = event.detail?.xhr || null;
      if (window.immortalFloor?.isAdmissionRequest(xhr) && window.immortalFloor?.admissionOwner(xhr)?.pane === panel) panel.dataset.viewportFaulted = 'false';
    });
    const fallbackTab = 'admin';
    const storageKey = 'coronatio.flask-react-tabbar.v1';
    const loadTabState = () => {
      try { return JSON.parse(localStorage.getItem(storageKey) || '{}'); }
      catch (_) { return {}; }
    };
    const saveTabState = state => localStorage.setItem(storageKey, JSON.stringify(state));
    const tabState = Object.assign({ starredTab: 'stats' }, loadTabState());
    const headerState = { isAdmin: false };
    const adminButton = document.querySelector('[data-admin-button]');
    const changePinButton = document.querySelector('[data-change-pin-button]');
    const modalBackdrop = document.querySelector('[data-pin-modal-backdrop]');
    const modalTitle = document.getElementById('pin-modal-title');
    const modalMessage = document.querySelector('[data-pin-modal-message]');
    const infoBackdrop = document.querySelector('[data-info-modal-backdrop]');
    const infoTitle = infoBackdrop.querySelector('[data-info-modal-title]');
    const infoBody = infoBackdrop.querySelector('[data-info-modal-body]');
    const currentPinInput = document.querySelector('[data-pin-current]');
    const changeCurrentPinInput = document.querySelector('[data-pin-change-current]');
    const newPinInput = document.querySelector('[data-pin-new]');
    const confirmPinInput = document.querySelector('[data-pin-confirm]');
    const internetIndicator = document.querySelector('[data-internet-status-indicator]');
    const internetState = { status: 'loading', publicIp: undefined, speedTestResults: null, speedTestError: null, isSpeedTesting: false };
    let modalMode = 'enter';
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
        adminClients?.retireAdminDiskSnapshot();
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
              caduceusReceiptMatchesPath, canonicalNetworkNoteMac,
              closeCrownDialog, currentAttendance: () => coronatioAttendanceRuntime.currentAttendance,
              headerState: { get isAdmin() { return headerState.isAdmin; } }, morphLivePane,
              identityLastActivityView, immortalFloorGuestSlot, networkRosterPrivacy, networkRosterValue,
              openCrownDialog, openOwnedCrownDialog, scaffoldReadProjectionAllowed, scaffoldRegistry,
              sessionLawfulTab, showCoronatioToast,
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
      adminClients?.retireAdminDiskSnapshot();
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
    const { indicatorModalTemplates, indicatorTopicIds } = factories.indicatorRegistry({ headerState, indicatorAdminSection });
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
    const structure = factories.paneStructure({ applyAdminDomState, sessionLawfulTab, viewportFamilyAdmitted });
    const { elementsChangedConsumers, morphLivePane, scaffoldReadProjectionAllowed, scaffoldRegistry } = structure;
    const getAdminClients = () => adminClients;
    const { isExpiredAttendanceResponse } = factories.nativeHtmx({
      applyAdminDomState, bindPortalFragmentControls, closeCrownDialog, coronatioAttendanceRuntime,
      getAdminClients, headerState, sessionLawfulTab, showCoronatioToast, syncUploadTreeSelection,
    }, structure);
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
      if (!preserveDiskSnapshot) adminClients?.retireAdminDiskSnapshot();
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
        adminClients?.reconcileAdminDiskSnapshot();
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
    const { immortalFloor, showPane } = factories.immortalFloor({
      applyAdminDomState, applyTabBarVisibility, closeAllCoronatioModals, closeViewportStreamFamily,
      coronatioAttendanceRuntime, getAdminClients, getPanes: () => panes, getTabs: () => tabs,
      headerState, immortalFloorGuestSlot, immortalFloorShell, isExpiredAttendanceResponse,
      lawfulPaneCandidate, panelFromHtmxEvent, reconcileViewportStreamFamily, renderTestMonthlyCalendar, tabBar,
      takePendingAdminHydration() {
        if (!adminDocumentPatchPendingHydration) return false;
        adminDocumentPatchPendingHydration = false;
        return true;
      },
    }, structure);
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
      if (!el) return;
      el.textContent = 'Loading ' + route + '…'; try {
        const response = await fetch(route, { method }); const text = await response.text();
        try { el.textContent = JSON.stringify(JSON.parse(text), null, 2); }
        catch (_) { el.textContent = text; }
      } catch (error) { el.textContent = 'fetch failed: ' + error; }
    }
    document.querySelectorAll('[data-fetch]').forEach(button => button.addEventListener('click', () => fetchInto(button.dataset.fetch, button.dataset.target, button.dataset.method || 'GET'))); const uploadState = { currentPath: '/mnt/nas', selectedFiles: [], activeUploads: new Map(), pinRequired: false, clobber: false, clobberRevision: 0, clobberSaving: false, policyReady: false, policyStale: false, binding: null, uploading: false, blacklist: [], blacklistReady: false, blacklistStale: false, history: [], historyReady: false, historyStale: false };
    const uploadFileInput = () => document.querySelector('[data-upload-file]'); const uploadSubmit = () => document.querySelector('[data-upload-submit]');
    const uploadProgressList = () => document.querySelector('[data-upload-progress-list]'); const uploadBreadcrumbs = () => document.querySelector('[data-upload-breadcrumbs]');
    const uploadReadout = () => document.getElementById('upload-readout'); function uploadFormatSize(bytes) {
      const units = ['B', 'KB', 'MB', 'GB']; let size = Number(bytes || 0);
      let unit = 0; while (size >= 1024 && unit < units.length - 1) { size /= 1024; unit += 1; }
      return size.toFixed(1) + ' ' + units[unit]; }
    function uploadCurrent(binding = uploadState.binding) { return Boolean(binding && uploadState.binding === binding && viewportFamilyAdmitted('upload') && scaffoldRegistry.current(binding)); }
    function uploadBinding() {
      const binding = viewportFamilyAdmitted('upload') ? scaffoldRegistry.capture('upload') : null;
      if (!binding) return null;
      if (uploadState.binding !== binding) {
        uploadState.binding = binding; uploadState.policyReady = false; uploadState.policyStale = false; uploadState.historyReady = false; uploadState.historyStale = false; uploadState.blacklistReady = false; uploadState.blacklistStale = false;
        paintUploadPinHint(binding.root);
        binding.root.querySelectorAll('[data-upload-submit], [data-upload-pin-toggle] input[type="checkbox"], [data-upload-clobber-toggle] input[type="checkbox"]').forEach(node => { node.disabled = true; });
        scaffoldRegistry.onRetire(binding, () => {
          if (uploadState.binding !== binding) return;
          if (uploadState.batch) uploadState.batch.pin = null;
          uploadState.batch = null; uploadState.resumeIndex = 0; uploadState.batchTally = null;
          uploadState.binding = null; uploadState.policyReady = false; uploadState.policyStale = true;
          paintUploadPinHint(binding.root);
          uploadState.history = []; uploadState.historyReady = false; uploadState.historyStale = true; uploadState.blacklist = []; uploadState.blacklistReady = false; uploadState.blacklistStale = true;
          const root = binding.root; root?.querySelectorAll('[data-upload-submit], [data-upload-pin-toggle] input[type="checkbox"], [data-upload-clobber-toggle] input[type="checkbox"]').forEach(node => { node.disabled = true; });
          root?.querySelectorAll('[data-upload-history-backdrop], [data-upload-blacklist-backdrop], [data-upload-pin-backdrop]')
            .forEach(dialog => closeUploadModal(dialog, { restoreFocus: false }));
          root?.querySelectorAll('[data-upload-history-list], [data-upload-blacklist-entries]').forEach(node => node.replaceChildren());
        });
      }
      return binding;
    }
    window.addEventListener('coronatio:native-pane-reset', event => {
      const detail = event.detail || {}, pane = detail.pane, binding = uploadState.binding;
      if (detail.id !== 'upload' || !(pane instanceof Element) || !pane.isConnected || document.querySelector('[data-pane-panel="upload"]') !== pane) return;
      if (binding && (binding.guest !== detail.id || scaffoldRegistry.current(binding))) return;
      if (uploadState.batch) uploadState.batch.pin = null;
      uploadState.batch = null; uploadState.resumeIndex = 0; uploadState.batchTally = null;
      uploadState.activeUploads.forEach(upload => { upload.removed = true; upload.xhr?.abort(); });
      uploadState.activeUploads.clear(); uploadState.currentPath = '/mnt/nas'; uploadState.selectedFiles = []; uploadState.uploading = false;
      uploadState.pinRequired = false; uploadState.clobber = false; uploadState.clobberRevision += 1; uploadState.policyReady = false; uploadState.policyStale = false; uploadState.binding = null;
      uploadState.blacklist = []; uploadState.blacklistReady = false; uploadState.blacklistStale = false;
      uploadState.history = []; uploadState.historyReady = false; uploadState.historyStale = false;
    });
    function uploadReadStatus(container, key, message, state = 'stale', retry = false) {
      if (!container) return;
      let node = container.querySelector(':scope > [data-upload-read-status]');
      if (!message) { node?.remove(); return; }
      if (!node) { node = document.createElement('p'); node.dataset.uploadReadStatus = key; node.setAttribute('role', 'status'); container.prepend(node); }
      node.replaceChildren(document.createTextNode(message)); node.dataset.state = state;
      if (retry) { const button = document.querySelector('[data-upload-retry-template]')?.content.firstElementChild?.cloneNode(true); if (button) { button.dataset.uploadReadRetry = key; node.append(document.createTextNode(' '), button); } }
    }
    function uploadStatusIcon(status) {
      if (status === 'pending') return '⏳'; if (status === 'uploading') return '📤';
      if (status === 'completed') return '✅'; if (status === 'error') return '❌';
      return '❓'; }
    function renderUploadProgress() {
      const progressList = uploadProgressList();
      const templateRow = document.querySelector('[data-upload-progress-template]')?.content.firstElementChild;
      if (!progressList || !templateRow) return;
      const rows = document.createDocumentFragment();
      for (const upload of uploadState.activeUploads.values()) {
        const { filename, status } = upload;
        const row = templateRow.cloneNode(true);
        row.classList.add(status);
        row.dataset.uploadProgress = filename;
        row.querySelector('.status-icon').textContent = uploadStatusIcon(status);
        row.querySelector('.filename').textContent = status === 'completed' && upload.renamed && upload.landedFilename
          ? `${filename} → ${upload.landedFilename}`
          : status === 'completed' && upload.replaced ? `${filename} (replaced)` : filename;
        row.querySelector('[data-upload-remove]').dataset.uploadRemove = filename;
        const progress = row.querySelector('[role="progressbar"]');
        const percent = upload.progress.toFixed(1);
        progress.setAttribute('aria-label', `${filename}: ${status}`);
        progress.setAttribute('aria-valuenow', percent);
        progress.querySelector('.progress-bar').style.width = `${upload.progress}%`;
        progress.querySelector('.progress-text').textContent = `${percent}%`;
        row.querySelector('.size').textContent = `${uploadFormatSize(upload.uploaded)} / ${uploadFormatSize(upload.total)}`;
        row.querySelector('.speed').textContent = upload.speed ? uploadFormatSize(upload.speed) + '/s' : status;
        const error = row.querySelector('.error-message');
        if (upload.error) error.textContent = upload.error;
        else error.remove();
        rows.append(row);
      }
      progressList.replaceChildren(rows);
      progressList.hidden = uploadState.activeUploads.size === 0;
    }
    function setUpload(filename, update, binding = uploadState.binding) {
      if (!uploadCurrent(binding)) return;
      const current = uploadState.activeUploads.get(filename) || { filename, progress: 0, speed: 0, uploaded: 0, total: 0, status: 'pending' };
      uploadState.activeUploads.set(filename, Object.assign(current, update));
      renderUploadProgress();
    }
    function setUploadSelection(newSelection = false, readInput = true) {
      if (newSelection) { uploadState.resumeIndex = 0; uploadState.batchTally = null; }
      if (readInput) uploadState.selectedFiles = Array.from(uploadFileInput()?.files || []);
      const submit = uploadSubmit();
      if (submit) submit.disabled = uploadState.selectedFiles.length === 0 || uploadState.uploading || !uploadState.policyReady || uploadState.policyStale || !uploadCurrent();
      const display = document.querySelector('[data-upload-file-display]');
      if (display) {
        const label = uploadState.selectedFiles.length ? uploadState.selectedFiles.map(file => file.name).join(', ') : 'No files selected';
        display.value = label;
        display.setAttribute('aria-label', 'Selected files: ' + label);
      }
    }
    function removeCompletedUploadSelection(file) {
      const index = uploadState.selectedFiles.indexOf(file);
      if (index < 0) return;
      uploadState.selectedFiles.splice(index, 1); // Remove only this completed file.
      const input = uploadFileInput();
      if (input) {
        const transfer = new DataTransfer();
        uploadState.selectedFiles.forEach(selected => transfer.items.add(selected));
        input.files = transfer.files;
      }
      setUploadSelection(false, false);
    }
    function uploadCurrentPath() {
      return document.querySelector('[data-upload-current-path]')?.value || uploadState.currentPath || '/mnt/nas';
    }
    function renderUploadBreadcrumbs(path) {
      const breadcrumbs = uploadBreadcrumbs();
      if (!breadcrumbs) return;
      const selectedPath = String(path || '/mnt/nas').replace(/\/+$/, '') || '/mnt/nas';
      const nasRoot = '/mnt/nas'; const treeRoot = document.querySelector('[data-upload-root-path]')?.value || nasRoot; const selectedRoot = selectedPath.startsWith(nasRoot) ? nasRoot : treeRoot;
      const crumbs = [{ name: 'nas', path: selectedRoot }]; let current = selectedRoot;
      selectedPath.slice(selectedRoot.length).split('/').filter(Boolean).forEach(part => { current += '/' + part; crumbs.push({ name: part, path: current }); });
      const defaultPath = document.querySelector('[data-upload-default-path]')?.value;
      breadcrumbs.replaceChildren();
      crumbs.forEach((crumb, index) => {
        const button = document.querySelector('[data-upload-breadcrumb-template]')?.content.firstElementChild?.cloneNode(true); if (!button) return;
        button.classList.add('breadcrumb-item');
        button.classList.toggle('current', crumb.path === selectedPath); button.dataset.uploadBreadcrumbPath = crumb.path;
        button.setAttribute('aria-current', crumb.path === selectedPath ? 'page' : 'false'); button.textContent = crumb.name;
        breadcrumbs.append(button);
        if (crumb.path === defaultPath) { const badge = document.querySelector('[data-upload-default-badge-template]')?.content.cloneNode(true); if (badge) breadcrumbs.append(badge); }
        if (index < crumbs.length - 1) { const separator = document.createElement('span'); separator.className = 'breadcrumb-separator'; separator.setAttribute('aria-hidden', 'true'); separator.textContent = ' / '; breadcrumbs.append(separator); }
      });
    }
    function syncUploadTreeSelection() {
      const binding = uploadBinding(); if (!binding || !uploadCurrent(binding)) return;
      const activeUploadTree = binding.root.querySelector('[data-upload-tree]');
      const defaultPath = activeUploadTree?.querySelector('[data-upload-default-path]')?.value;
      activeUploadTree?.querySelectorAll('.directory-entry').forEach(row => {
        if (row.dataset.directoryPath !== defaultPath || row.querySelector('[data-upload-default-badge]')) return;
        const badge = document.querySelector('[data-upload-default-badge-template]')?.content.firstElementChild?.cloneNode(true);
        if (badge) { badge.dataset.uploadDefaultBadge = ''; row.append(badge); }
      });
      const selected = activeUploadTree?.querySelector('.directory-entry[aria-selected="true"]')?.dataset.directoryPath || uploadCurrentPath();
      uploadState.currentPath = selected || '/mnt/nas';
      const field = binding.root.querySelector('[data-upload-current-path]');
      if (field) field.value = uploadState.currentPath;
      renderUploadBreadcrumbs(uploadState.currentPath);
    }
    function setUploadDirectoryError(message) {
      const error = document.querySelector('[data-upload-directory-error]');
      if (error) { error.hidden = false; error.textContent = message || '⚠️ NAS Storage Unavailable'; }
      syncUploadTreeSelection();
    }
    document.body.addEventListener('htmx:beforeCleanupElement', event => {
      const removed = event.detail?.elt;
      if (!(removed instanceof Element)) return;
      document.querySelectorAll('dialog.crown-dialog:modal').forEach(dialog => {
        if (removed === dialog || removed.contains(dialog)) closeRetiringCrownDialog(dialog, { restoreFocus: true });
      });
    });
    document.body.addEventListener('htmx:afterSwap', event => {
      if (!document.querySelector('dialog.crown-dialog:modal')) document.body.classList.remove('crown-dialog-open');
      const target = event.detail?.target;
      if (target instanceof Element && (target.matches('[data-upload-tree]') || target.closest('[data-upload-tree]'))) syncUploadTreeSelection();
      if (target instanceof Element && (target.matches('[data-portals-grid]') || target.closest('[data-portals-grid]'))) {
        const grid = target.matches('[data-portals-grid]') ? target : target.closest('[data-portals-grid]');
        if (grid) bindPortalFragmentControls(grid);
      }
      applyAdminDomState();
    });
    async function uploadOneFile(file, batch = null, binding = uploadState.binding) {
      if (!uploadCurrent(binding) || !uploadState.policyReady || uploadState.policyStale) throw new Error('Upload view is not current');
      const CHUNK_SIZE = 4194304;
      setUpload(file.name, { filename: file.name, progress: 0, speed: 0, uploaded: 0, total: file.size, status: 'pending', uploadId: null, xhr: null, removed: false, error: '', landedFilename: null, renamed: false, replaced: false }, binding);
      const uploadHeaders = () => {
        const headers = { 'X-Caduceus-Document': coronatioAttendanceRuntime.documentIncarnation };
        if (coronatioAttendanceRuntime.currentAttendance) headers['X-Caduceus-Attendance'] = coronatioAttendanceRuntime.currentAttendance;
        return headers;
      };
      const uploadFailure = (status, text, start = false) => {
        let msg = 'Upload failed with status ' + status; let signal = '';
        try { const payload = JSON.parse(text || '{}'); signal = payload.firstMissingSignal || ''; if (payload.error) msg = payload.error; } catch (_) {}
        const error = new Error(msg);
        if (start && ['exousia-pin-required', 'exousia-pin-wrong', 'exousia-pin-not-yet-provisioned'].includes(signal)) error.uploadPinSignal = signal;
        return error;
      };
      const uploadRecord = uploadState.activeUploads.get(file.name);
      const removed = () => uploadRecord?.removed === true;
      const startUpload = await new Promise((resolve, reject) => {
        const xhr = new XMLHttpRequest(); const current = uploadState.activeUploads.get(file.name); if (current) current.xhr = xhr;
        xhr.onload = () => {
          if (removed()) { reject(Object.assign(new Error('Upload removed'), { uploadRemoved: true })); return; }
          if (xhr.status < 200 || xhr.status >= 300) { reject(uploadFailure(xhr.status, xhr.responseText, true)); return; }
          let result = {}; try { result = JSON.parse(xhr.responseText || '{}'); } catch (_) {}
          const uploadId = result.upload_id || result.uploadId || result.id;
          if (!uploadId) { reject(new Error('Upload start response did not include an upload ID')); return; }
          resolve(String(uploadId));
        };
        xhr.onerror = () => { if (removed()) reject(Object.assign(new Error('Upload removed'), { uploadRemoved: true })); else reject(new Error('Network error occurred during upload')); };
        xhr.onabort = () => reject(Object.assign(new Error('Upload removed'), { uploadRemoved: true }));
        xhr.open('POST', '/api/files/upload/start');
        xhr.setRequestHeader('Content-Type', 'application/json'); const startHeaders = uploadHeaders(); Object.keys(startHeaders).forEach(name => xhr.setRequestHeader(name, startHeaders[name]));
        const startBody = { filename: file.name, total_size: file.size, target_dir: uploadCurrentPath(), chunk_size: CHUNK_SIZE };
        if (batch?.pin) startBody.flags = { exousia: { pin: batch.pin } };
        xhr.send(JSON.stringify(startBody));
      });
      if (removed()) throw Object.assign(new Error('Upload removed'), { uploadRemoved: true });
      setUpload(file.name, { uploadId: startUpload, status: 'uploading', xhr: null, uploaded: 0, total: file.size }, binding);
      const startedAt = Date.now(); let index = 0; let uploaded = 0;
      while (uploaded < file.size) {
        const offset = uploaded; const end = Math.min(file.size, offset + CHUNK_SIZE); const chunk = file.slice(offset, end);
        await new Promise((resolve, reject) => {
          const xhr = new XMLHttpRequest(); const current = uploadState.activeUploads.get(file.name); if (current) current.xhr = xhr;
          xhr.upload.onprogress = event => {
            if (!event.lengthComputable) return;
            const cumulative = Math.min(file.size, offset + event.loaded); const elapsed = Math.max(1, Date.now() - startedAt) / 1000;
            if (removed()) return;
            setUpload(file.name, { progress: file.size ? (cumulative / file.size) * 100 : 0, speed: cumulative / elapsed, uploaded: cumulative, total: file.size, status: 'uploading', uploadId: startUpload, xhr }, binding);
          };
          xhr.onload = () => {
            if (removed()) { reject(Object.assign(new Error('Upload removed'), { uploadRemoved: true })); return; }
            if (xhr.status < 200 || xhr.status >= 300) reject(uploadFailure(xhr.status, xhr.responseText)); else resolve();
          };
          xhr.onerror = () => { if (removed()) reject(Object.assign(new Error('Upload removed'), { uploadRemoved: true })); else reject(new Error('Network error occurred during upload')); };
          xhr.onabort = () => reject(Object.assign(new Error('Upload removed'), { uploadRemoved: true }));
          xhr.open('POST', '/api/files/upload/' + encodeURIComponent(startUpload) + '/chunk/' + index);
          const chunkHeaders = uploadHeaders(); Object.keys(chunkHeaders).forEach(name => xhr.setRequestHeader(name, chunkHeaders[name]));
          xhr.setRequestHeader('Content-Type', 'application/octet-stream');
          xhr.send(chunk);
        });
        if (removed()) throw Object.assign(new Error('Upload removed'), { uploadRemoved: true });
        uploaded = end; index += 1;
        const elapsed = Math.max(1, Date.now() - startedAt) / 1000;
        setUpload(file.name, { progress: file.size ? (uploaded / file.size) * 100 : 0, speed: uploaded / elapsed, uploaded, total: file.size, status: 'uploading', uploadId: startUpload }, binding);
      }
      const complete = await fetch('/api/files/upload/' + encodeURIComponent(startUpload) + '/complete', { method: 'POST', headers: uploadHeaders(), cache: 'no-store' });
      const completeText = await complete.text();
      if (removed()) throw Object.assign(new Error('Upload removed'), { uploadRemoved: true });
      if (!complete.ok) throw uploadFailure(complete.status, completeText);
      if (removed()) throw Object.assign(new Error('Upload removed'), { uploadRemoved: true });
      let payload = {}; try { payload = JSON.parse(completeText || '{}') || {}; } catch (_) {}
      const landedPath = typeof payload.path === 'string' ? payload.path : typeof payload.target === 'string' ? payload.target : '';
      const landedFilename = typeof payload.filename === 'string' && payload.filename ? payload.filename : landedPath.split('/').pop() || null;
      const renamed = Boolean(payload.renamed) || (Boolean(landedFilename) && landedFilename !== file.name);
      const replaced = Boolean(payload.replaced);
      setUpload(file.name, { progress: 100, uploaded: file.size, total: file.size, speed: file.size / Math.max(1, Date.now() - startedAt) * 1000, status: 'completed', uploadId: startUpload, xhr: null, landedFilename, renamed, replaced }, binding);
      const readout = uploadCurrent(binding) ? uploadReadout() : null; if (readout) readout.textContent = completeText;
      return { removed: false };
    }
    async function uploadSelectedFiles(batch = null, binding = uploadBinding()) {
      if (!binding || !uploadCurrent(binding) || !uploadState.policyReady || uploadState.policyStale) { if (batch) batch.pin = null; return; }
      if (!uploadState.selectedFiles.length) { if (batch) batch.pin = null; showCoronatioToast('No files selected for upload', 'error'); return; }
      if (uploadState.pinRequired && !headerState.isAdmin && !batch?.pin) {
        openUploadModal(binding.root.querySelector('[data-upload-pin-modal]'));
        binding.root.querySelector('[data-upload-pin-input]')?.focus();
        return;
      }
      uploadState.batch = batch;
      uploadState.uploading = true;
      const submit = uploadSubmit();
      if (submit) { submit.disabled = true; submit.textContent = 'Uploading...'; }
      const tally = uploadState.batchTally || (uploadState.batchTally = { success: 0, failed: 0 });
      const files = uploadState.selectedFiles.slice(); let pinSignal = '';
      try {
        for (const [index, file] of files.entries()) {
          if (index < (uploadState.resumeIndex || 0)) continue;
          if (!uploadCurrent(binding)) break;
          try {
            const outcome = await uploadOneFile(file, batch, binding);
            if (!outcome?.removed && uploadCurrent(binding)) { tally.success += 1; removeCompletedUploadSelection(file); }
          }
          catch (error) {
            if (!uploadCurrent(binding)) break;
            if (error?.uploadRemoved) continue;
            if (error?.uploadPinSignal) { pinSignal = error.uploadPinSignal; uploadState.resumeIndex = Math.max(0, uploadState.selectedFiles.indexOf(file)); setUpload(file.name, { status: 'pending', error: '' }, binding); break; }
            tally.failed += 1; setUpload(file.name, { status: 'error', error: error?.message || String(error) }, binding); showCoronatioToast(`Failed to upload ${file.name}: ${error?.message || error}`, 'error');
          }
        }
      } finally {
        if (batch) batch.pin = null;
        if (uploadState.batch === batch) uploadState.batch = null;
        if (uploadState.binding === binding) uploadState.uploading = false;
      }
      if (!uploadCurrent(binding)) return;
      const submitAfterUpload = uploadSubmit();
      if (submitAfterUpload) { submitAfterUpload.textContent = 'Upload Selected Files'; submitAfterUpload.disabled = uploadState.selectedFiles.length === 0 || !uploadState.policyReady || uploadState.policyStale; }
      if (pinSignal) {
        openUploadModal(binding.root.querySelector('[data-upload-pin-modal]'));
        const message = binding.root.querySelector('[data-upload-pin-message]');
        if (message) message.textContent = pinSignal === 'exousia-pin-wrong' ? "That PIN isn't right." : pinSignal === 'exousia-pin-not-yet-provisioned' ? 'This house has no PIN set yet' : '';
        binding.root.querySelector('[data-upload-pin-input]')?.focus(); return;
      }
      uploadState.resumeIndex = 0;
      const { success, failed } = tally; uploadState.batchTally = null;
      const summary = failed ? `Uploaded ${success} file(s), ${failed} failed` : `Successfully uploaded ${success} file(s)`;
      const readout = uploadReadout();
      if (readout) readout.textContent = summary;
      if (success && failed) showCoronatioToast(summary, 'warning'); else if (success) showCoronatioToast(summary, 'success'); else if (failed) showCoronatioToast(summary, 'error');
    }
    function uploadAdminHeaders(json = false) { return json ? { 'content-type': 'application/json' } : {}; }
    async function hydrateUploadClobber(binding, fallback = false) {
      if (!uploadCurrent(binding) || uploadState.clobberSaving) return;
      const input = binding.root.querySelector('[data-upload-clobber-toggle] input[type="checkbox"]');
      const revision = ++uploadState.clobberRevision;
      if (input) input.disabled = true;
      let clobber = fallback;
      try {
        const response = await fetch('/api/upload/clobber-status', { headers: uploadAdminHeaders(), cache: 'no-store', signal: AbortSignal.timeout(8000) });
        const policy = await response.json();
        if (response.ok && policy?.ok === true && typeof policy.clobber === 'boolean') clobber = policy.clobber;
      } catch (_) {}
      if (!uploadCurrent(binding) || uploadState.clobberRevision !== revision || uploadState.clobberSaving) return;
      uploadState.clobber = clobber;
      if (input) { input.checked = clobber; input.disabled = !headerState.isAdmin; }
    }
    function paintUploadPinHint(root) {
      const hint = root?.querySelector('[data-upload-pin-hint]');
      if (!hint) return;
      const show = !headerState.isAdmin && uploadState.policyReady && !uploadState.policyStale && uploadState.pinRequired;
      hint.textContent = show ? 'PIN required to upload' : '';
      hint.hidden = !show;
    }
    async function hydrateUploadPolicy(binding = uploadBinding()) {
      if (!binding || !uploadCurrent(binding)) return false;
      const host = binding.root.querySelector('[data-upload-viewport]') || binding.root;
      return scaffoldRegistry.run(binding, 'upload-policy', async context => {
        const data = await context.fetchJson('/api/upload/pin-required-status', { headers: uploadAdminHeaders() });
        if (!context.current() || !uploadCurrent(binding)) return false;
        if (!data || typeof data !== 'object' || Array.isArray(data) || data.ok === false || typeof data.isPinRequired !== 'boolean') throw new Error('Upload policy response is incomplete');
        uploadState.pinRequired = data.isPinRequired; uploadState.policyReady = true; uploadState.policyStale = false;
        paintUploadPinHint(binding.root);
        const input = binding.root.querySelector('[data-upload-pin-toggle] input[type="checkbox"]');
        if (input) { input.checked = uploadState.pinRequired; input.disabled = !headerState.isAdmin || uploadState.policyStale; input.setAttribute('aria-label', `Toggle PIN requirement (currently ${uploadState.pinRequired ? 'enabled' : 'disabled'})`); }
        uploadReadStatus(host, 'upload-policy', '', 'ready');
        setUploadSelection();
        void hydrateUploadClobber(binding);
        return true;
      }, {
        slots: [], timeoutMs: 8000, slowMs: 750,
        onFailure: ({ current, reason }) => {
          if (!current() || !uploadCurrent(binding)) return;
          uploadState.policyStale = true;
          paintUploadPinHint(binding.root);
          binding.root.querySelector('[data-upload-pin-toggle] input[type="checkbox"]')?.setAttribute('disabled', '');
          uploadReadStatus(host, 'upload-policy', `Upload policy unavailable: ${reason || 'Read failed'}. ${uploadState.policyReady ? 'Showing last known policy.' : 'Uploads remain disabled.'}`, 'stale', true);
          setUploadSelection();
        }
      });
    }
    function openUploadModal(dialog, opener) {
      openOwnedCrownDialog(dialog, options => closeUploadModal(dialog, options), opener);
    }
    function closeUploadModal(dialog, { resumeUpload = false, restoreFocus = true } = {}) {
      if (!(dialog instanceof HTMLDialogElement) || !dialog.open) return;
      if (dialog.matches('[data-upload-pin-modal]')) {
        if (!resumeUpload) {
          if (uploadState.batch) uploadState.batch.pin = null;
          uploadState.batch = null;
          uploadState.resumeIndex = 0;
          uploadState.batchTally = null;
        }
        const input = dialog.querySelector('[data-upload-pin-input]');
        const message = dialog.querySelector('[data-upload-pin-message]');
        if (input) input.value = '';
        if (message) message.textContent = '';
      }
      closeCrownDialog(dialog, { restoreFocus });
    }
    function paintUploadHistoryEntry(entry, index) {
      const time = Date.parse(entry.at);
      const when = Number.isFinite(time) ? new Date(time).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'medium' }) : 'Time not recorded';
      const line = `${entry.name} — ${entry.size} — ${entry.folder} — ${when}`;
      return `<div class="history-item ${entry.success === true ? 'success' : 'error'}" data-upload-history-row="${index}">${escapeHtml(line)}</div>`;
    }
    async function refreshUploadHistory(binding = uploadBinding(), afterClear = false) {
      const modal = binding?.root?.querySelector('[data-upload-history-modal]');
      if (!binding || !uploadCurrent(binding) || !headerState.isAdmin || !modal) return false;
      const list = modal.querySelector('[data-upload-history-list]'), empty = modal.querySelector('[data-upload-history-empty]');
      const clear = modal.querySelector('[data-upload-clear-history]'), status = modal.querySelector('.crown-dialog__actions');
      return scaffoldRegistry.run(binding, 'upload-history', async context => {
        clear.disabled = true;
        if (!uploadState.historyReady) {
          list.hidden = empty.hidden = true;
          uploadReadStatus(status, 'upload-history', 'Loading upload history…', 'pending');
        }
        const data = await context.fetchJson('/api/upload/history', { headers: uploadAdminHeaders() });
        if (!context.current() || !uploadCurrent(binding) || !headerState.isAdmin) return false;
        if (data?.ok !== true || !Array.isArray(data.history)) throw new Error('Upload history response is incomplete');
        morphLivePane(list, data.history.map(paintUploadHistoryEntry).join(''));
        uploadState.history = data.history; uploadState.historyReady = true; uploadState.historyStale = false;
        list.hidden = data.history.length === 0;
        empty.hidden = !list.hidden;
        clear.disabled = list.hidden || clear.hasAttribute('aria-busy');
        uploadReadStatus(status, 'upload-history', '', 'ready');
        return true;
      }, { slots: [], timeoutMs: 8000, slowMs: 750, supersede: true, onFailure: ({ current }) => {
        if (!current() || !uploadCurrent(binding) || !headerState.isAdmin) return;
        uploadState.historyStale = true;
        clear.disabled = true;
        const message = afterClear ? 'Upload history was cleared, but the updated list could not be loaded.' : 'Could not load upload history.';
        uploadReadStatus(status, 'upload-history', message + (uploadState.historyReady ? ' Showing the last known history.' : ''), 'stale', true);
      } });
    }
    async function clearUploadHistory(binding, clear) {
      if (clear.disabled || !headerState.isAdmin || !uploadState.historyReady || uploadState.historyStale) return;
      const modal = clear.closest('[data-upload-history-modal]');
      const status = modal.querySelector('.crown-dialog__actions');
      const current = () => uploadCurrent(binding) && headerState.isAdmin;
      clear.disabled = true;
      clear.setAttribute('aria-busy', 'true');
      clear.classList.add('ui-button--loading');
      uploadReadStatus(status, 'upload-history', 'Clearing upload history…', 'pending');
      const fallback = 'Could not clear upload history. Try again.';
      try {
        const response = await fetch('/api/upload/history/clear', { method: 'POST', headers: uploadAdminHeaders() });
        const data = await response.json().catch(() => null);
        if (!current()) return;
        if (!response.ok || data?.ok !== true) {
          const message = data?.schema === 'coronatio.upload.history.clear.v1' && typeof data.message === 'string' ? data.message : fallback;
          uploadReadStatus(status, 'upload-history', message, 'stale');
          return;
        }
        showCoronatioToast('Upload history cleared.', 'success');
        await refreshUploadHistory(binding, true);
      } catch (_) {
        if (current()) uploadReadStatus(status, 'upload-history', fallback, 'stale');
      } finally {
        clear.removeAttribute('aria-busy');
        clear.classList.remove('ui-button--loading');
        if (current()) clear.disabled = uploadState.historyStale || uploadState.history.length === 0;
      }
    }
    async function refreshUploadBlacklist(binding = uploadBinding()) {
      const modal = binding?.root.querySelector('[data-upload-blacklist-modal]');
      if (!binding || !uploadCurrent(binding) || !headerState.isAdmin || !modal) return false;
      return scaffoldRegistry.run(binding, 'upload-blacklist', async context => {
        const data = await context.fetchJson('/api/upload/blacklist/list', { headers: uploadAdminHeaders() });
        if (!context.current() || !uploadCurrent(binding) || !headerState.isAdmin) return false;
        if (!data || typeof data !== 'object' || Array.isArray(data) || data.ok === false || !Array.isArray(data.blacklist) || data.blacklist.some(entry => typeof entry !== 'string')) throw new Error('Upload blacklist response is incomplete');
        uploadState.blacklist = data.blacklist.slice(); uploadState.blacklistReady = true; uploadState.blacklistStale = false;
        if (!context.current() || !uploadCurrent(binding)) return false;
        refreshUploadBlacklistDomOnly(binding);
        uploadReadStatus(modal.querySelector('.crown-dialog__body'), 'upload-blacklist', '', 'ready');
        return true;
      }, { slots: [], timeoutMs: 8000, slowMs: 750, onFailure: ({ current, reason }) => {
        if (!current() || !uploadCurrent(binding) || !headerState.isAdmin) return;
        uploadState.blacklistStale = true;
        refreshUploadBlacklistDomOnly(binding);
        uploadReadStatus(modal.querySelector('.crown-dialog__body'), 'upload-blacklist', `Blacklist refresh unavailable: ${reason || 'Read failed'}. ${uploadState.blacklistReady ? 'Showing last known entries.' : ''}`, 'stale', true);
      } });
    }
    function refreshUploadBlacklistDomOnly(binding = uploadState.binding) {
      if (!uploadCurrent(binding) || !headerState.isAdmin) return;
      const modal = binding.root.querySelector('[data-upload-blacklist-modal]');
      const entries = modal?.querySelector('[data-upload-blacklist-entries]');
      const template = modal?.querySelector('[data-upload-blacklist-entry-template]');
      if (entries && template) {
        const rows = document.createDocumentFragment();
        uploadState.blacklist.forEach((entry, index) => {
          const row = template.content.cloneNode(true);
          row.querySelector('[data-blacklist-entry]').dataset.blacklistEntry = entry;
          row.querySelector('.entry-path').textContent = entry;
          const remove = row.querySelector('[data-blacklist-remove]');
          remove.dataset.blacklistRemove = String(index);
          remove.disabled = uploadState.blacklistStale;
          rows.append(row);
        });
        if (!rows.hasChildNodes()) rows.append(modal.querySelector('[data-upload-blacklist-empty-template]').content.cloneNode(true));
        morphLivePane(entries, rows);
      }
      modal?.querySelectorAll('[data-upload-blacklist-add], [data-upload-blacklist-submit]').forEach(node => { node.disabled = uploadState.blacklistStale; });
    }
    async function verifyUploadPin(binding = uploadBinding()) {
      if (!binding || !uploadCurrent(binding) || !uploadState.policyReady || uploadState.batch) return;
      const modal = binding.root.querySelector('[data-upload-pin-modal]'), input = modal?.querySelector('[data-upload-pin-input]'), message = modal?.querySelector('[data-upload-pin-message]');
      if (!modal?.open) return;
      const batch = { pin: input?.value?.trim() || '' };
      if (!batch.pin) { if (message) message.textContent = 'Admin PIN is required.'; input?.focus(); return; }
      uploadState.batch = batch;
      try {
        const response = await fetch('/api/v1/exousia/verify', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ pin: batch.pin }) });
        const result = await response.json().catch(() => null);
        if (!uploadCurrent(binding) || !batch.pin) return;
        if (result?.unavailable || !result || typeof result.verified !== 'boolean') {
          if (message) message.textContent = 'The PIN check isn\'t available right now.'; input?.focus(); return;
        }
        if (result.verified === false) {
          if (message) message.textContent = result.firstMissingSignal === 'exousia-pin-not-yet-provisioned' ? 'This house has no PIN set yet' : "That PIN isn't right."; input?.focus(); return;
        }
        showCoronatioToast('PIN Verified.', 'success');
        closeUploadModal(modal, { resumeUpload: true });
        await uploadSelectedFiles(batch, binding);
      } catch (_) {
        if (uploadCurrent(binding) && modal.open && batch.pin) { if (message) message.textContent = 'The PIN check isn\'t available right now.'; input?.focus(); }
      } finally {
        batch.pin = null;
        if (uploadState.batch === batch) uploadState.batch = null;
      }
    }
    function refreshUploadTree(path = uploadCurrentPath()) { const binding = uploadBinding(), tree = binding?.root.querySelector('[data-upload-tree][data-scaffold-slot="upload-tree"]'); if (!binding || !uploadCurrent(binding) || !tree) return false; return window.htmx?.ajax('GET', '/admit/upload/tree?path=%2Fmnt%2Fnas&depth=0&selected=' + encodeURIComponent(path), { source: tree, target: tree, swap: 'innerHTML' }); }
    async function postUploadDirectoryAction(url, successMessage) { const binding = uploadBinding(); if (!binding || !uploadCurrent(binding) || !headerState.isAdmin) return null; try { const response = await fetch(url, { method: 'POST', headers: uploadAdminHeaders(true), body: JSON.stringify({ directory: uploadState.currentPath }) }); const data = await response.json().catch(() => ({})); if (!uploadCurrent(binding)) return null; if (!response.ok || !(data.success ?? data.ok)) throw new Error(data.message || data.error || data.firstMissingSignal || `Request failed with status ${response.status}`); showCoronatioToast(successMessage, 'success'); return data; } catch (error) { if (uploadCurrent(binding)) showCoronatioToast(error?.message || 'Request failed', 'error'); return null; } }
    async function toggleUploadPin(input) {
      const binding = uploadBinding(), previous = uploadState.pinRequired;
      if (!binding || !uploadCurrent(binding) || !headerState.isAdmin || !uploadState.policyReady || uploadState.policyStale) { input.checked = previous; return; }
      const next = input.checked, wrapper = input.closest('[data-upload-pin-toggle]'), spinner = wrapper?.querySelector('[data-upload-pin-spinner]');
      input.disabled = true; wrapper?.setAttribute('aria-busy', 'true'); if (spinner) spinner.hidden = false;
      try {
        const response = await fetch('/api/upload/pin-required-status', { method: 'POST', headers: uploadAdminHeaders(true), body: JSON.stringify({ isPinRequired: next }) });
        if (!uploadCurrent(binding)) return;
        if (!response.ok) throw new Error(`Request failed (${response.status})`);
        uploadState.pinRequired = next;
        input.setAttribute('aria-label', `Toggle PIN requirement (currently ${next ? 'enabled' : 'disabled'})`);
      } catch (_) {
        if (uploadCurrent(binding)) { uploadState.pinRequired = previous; input.checked = previous; }
      } finally {
        wrapper?.removeAttribute('aria-busy'); if (spinner) spinner.hidden = true;
        if (uploadCurrent(binding)) input.disabled = !headerState.isAdmin || uploadState.policyStale;
      }
    }
    document.body.addEventListener('change', async event => {
      const target = event.target instanceof Element ? event.target : null; const binding = uploadBinding();
      if (!target || !binding || !binding.root.contains(target) || !uploadCurrent(binding)) return;
      if (target.matches('[data-upload-file]')) { setUploadSelection(true); return; }
      if (target.matches('input[type="checkbox"]') && target.closest('[data-upload-pin-toggle]')) { await toggleUploadPin(target); return; }
      if (!target.matches('input[type="checkbox"]') || !target.closest('[data-upload-clobber-toggle]')) return;
      const previous = uploadState.clobber;
      if (!headerState.isAdmin || uploadState.clobberSaving) { target.checked = previous; return; }
      const next = target.checked; ++uploadState.clobberRevision; uploadState.clobberSaving = true; target.disabled = true;
      let saved = false;
      try {
        const response = await fetch('/api/upload/clobber-status', { method: 'POST', headers: uploadAdminHeaders(true), body: JSON.stringify({ clobber: next }) });
        const data = await response.json();
        if (!response.ok || data.ok !== true || data.clobber !== next) throw new Error(data.firstMissingSignal || `Request failed (${response.status})`);
        saved = true;
        if (uploadCurrent(binding)) uploadState.clobber = next;
      } catch (error) {
        if (uploadCurrent(binding)) { target.checked = previous; showCoronatioToast(error?.message || 'Could not save overwrite setting', 'error'); }
      } finally {
        uploadState.clobberSaving = false;
        const current = uploadState.binding;
        if (current && uploadCurrent(current)) {
          if (!saved || current !== binding) void hydrateUploadClobber(current, uploadState.clobber);
          else target.disabled = !headerState.isAdmin;
        }
      }
    });
    document.body.addEventListener('submit', event => { const target = event.target instanceof Element ? event.target : null; const binding = uploadBinding(); if (!target || !binding || !binding.root.contains(target) || !uploadCurrent(binding)) return; if (target.matches('[data-upload-pin-form]')) { event.preventDefault(); verifyUploadPin(binding); } if (target.matches('[data-upload-blacklist-form]')) { event.preventDefault(); if (!headerState.isAdmin || !uploadState.blacklistReady || uploadState.blacklistStale) return; const input = target.querySelector('[data-upload-blacklist-input]'); const next = input?.value?.trim(); if (next && !uploadState.blacklist.includes(next)) uploadState.blacklist.push(next); if (input) input.value = ''; refreshUploadBlacklistDomOnly(binding); } });
    document.body.addEventListener('click', async event => { const target = event.target instanceof Element ? event.target : null; if (!target) return;
      const retry = target.closest('[data-upload-read-retry]');
      if (retry) { const binding = uploadBinding(); if (!binding || !uploadCurrent(binding) || !headerState.isAdmin) return; event.preventDefault(); retry.disabled = true; scaffoldRegistry.retry(binding, retry.dataset.uploadReadRetry).finally(() => { if (retry.isConnected) retry.disabled = false; }); return; }

      const control = target.closest('[data-upload-remove], [data-blacklist-remove], [data-upload-breadcrumb-path], [data-upload-modal-close], [data-upload-pin-cancel], [data-upload-submit], [data-upload-pin-confirm], [data-upload-refresh], [data-upload-set-default], [data-upload-history], [data-upload-blacklist], [data-upload-blacklist-submit], [data-upload-clear-history]'); if (!control) return;
      if (control.matches('[data-upload-modal-close], [data-upload-pin-cancel]')) {
        closeUploadModal(control.closest('[data-upload-history-backdrop], [data-upload-blacklist-backdrop], [data-upload-pin-backdrop]'));
        return;
      }
      const binding = uploadBinding(); if (!binding || !binding.root.contains(control) || !uploadCurrent(binding)) return;
      if (control.matches('[data-upload-remove]')) {
        const filename = control.dataset.uploadRemove; const upload = uploadState.activeUploads.get(filename);
        let cleanup = null;
        if (upload && (upload.status === 'pending' || upload.status === 'uploading')) {
          upload.removed = true; upload.xhr?.abort();
          if (upload.uploadId) {
            const headers = { 'X-Caduceus-Document': coronatioAttendanceRuntime.documentIncarnation };
            const attendance = upload.attendance || coronatioAttendanceRuntime.currentAttendance; if (attendance) headers['X-Caduceus-Attendance'] = attendance;
            cleanup = fetch('/api/files/upload/' + encodeURIComponent(upload.uploadId), { method: 'DELETE', headers, cache: 'no-store' }).catch(() => {});
          }
        }
        uploadState.activeUploads.delete(filename); renderUploadProgress(); if (cleanup) await cleanup; return;
      }
      if (control.matches('[data-blacklist-remove]')) { if (!headerState.isAdmin || !uploadState.blacklistReady || uploadState.blacklistStale) return; uploadState.blacklist.splice(Number(control.dataset.blacklistRemove), 1); refreshUploadBlacklistDomOnly(binding); return; }
      if (control.matches('[data-upload-breadcrumb-path]')) { uploadState.currentPath = control.dataset.uploadBreadcrumbPath || '/mnt/nas'; const field = document.querySelector('[data-upload-current-path]'); if (field) field.value = uploadState.currentPath; renderUploadBreadcrumbs(uploadState.currentPath); refreshUploadTree(uploadState.currentPath); return; }
      if (control.matches('[data-upload-submit]')) { await uploadSelectedFiles(null, binding); return; }
      if (control.matches('[data-upload-pin-confirm]')) { await verifyUploadPin(binding); return; }
      if (control.matches('[data-upload-refresh]')) { refreshUploadTree(); return; }
      if (control.matches('[data-upload-set-default]')) { if (await postUploadDirectoryAction('/api/upload/default-directory', 'Default directory updated successfully')) refreshUploadTree(); return; }
      if (control.matches('[data-upload-history]')) {
        if (!headerState.isAdmin) return;
        openUploadModal(binding.root.querySelector('[data-upload-history-modal]'), control);
        await refreshUploadHistory(binding);
        return;
      }
      if (control.matches('[data-upload-blacklist]')) { if (!headerState.isAdmin) return; openUploadModal(binding.root.querySelector('[data-upload-blacklist-modal]'), control); await refreshUploadBlacklist(binding); return; }

      if (control.matches('[data-upload-blacklist-submit]')) {
        if (!headerState.isAdmin || !uploadState.blacklistReady || uploadState.blacklistStale || control.disabled) return;
        const modal = control.closest('[data-upload-blacklist-modal]');
        const input = modal?.querySelector('[data-upload-blacklist-input]');
        const draft = input?.value.trim();
        const blacklist = [...uploadState.blacklist]; if (draft && !blacklist.includes(draft)) blacklist.push(draft);
        control.disabled = true; control.classList.add('ui-button--loading'); control.setAttribute('aria-busy', 'true');
        try {
          const response = await fetch('/api/upload/blacklist/update', { method: 'PUT', headers: uploadAdminHeaders(true), body: JSON.stringify({ blacklist }) });
          const result = await response.json().catch(() => null);
          if (!response.ok || result?.ok !== true) throw new Error(result?.message || 'Could not save blacklist.');
          if (!uploadCurrent(binding)) return;
          uploadState.blacklist = blacklist; if (input) input.value = '';
          closeUploadModal(modal); showCoronatioToast('Blacklist saved.', 'success'); refreshUploadTree();
        } catch (error) { if (uploadCurrent(binding)) showCoronatioToast(error?.message || 'Could not save blacklist.', 'error'); }
        finally { control.disabled = false; control.classList.remove('ui-button--loading'); control.removeAttribute('aria-busy'); }
        return;
      }
      if (control.matches('[data-upload-clear-history]')) { await clearUploadHistory(binding, control); return; }
    });
    syncUploadTreeSelection();
    let uptimeBaseSeconds = null; let uptimeBaseStamp = 0; function secondsFromUptimeText(text) {
      const raw = String(text || '');
      const days = Number((raw.match(/(\d+)d/) || [0, 0])[1]); const hours = Number((raw.match(/(\d+)h/) || [0, 0])[1]);
      const minutes = Number((raw.match(/(\d+)m/) || [0, 0])[1]); const seconds = Number((raw.match(/(\d+)s/) || [0, 0])[1]);
      const total = days * 86400 + hours * 3600 + minutes * 60 + seconds;
      return total > 0 ? total : null;
    }
    function formatUptimeSeconds(total) {
      total = Math.max(0, Math.floor(Number(total) || 0));
      const days = Math.floor(total / 86400);
      const hours = Math.floor((total % 86400) / 3600);
      const minutes = Math.floor((total % 3600) / 60);
      const seconds = total % 60;
      const parts = [];
      if (days > 0) parts.push(days + 'd');
      if (hours > 0) parts.push(hours + 'h');
      if (minutes > 0) parts.push(minutes + 'm');
      parts.push(seconds + 's');
      return parts.join(' ');
    }
    function tickUptime() { const uptime = document.querySelector('[data-uptime-indicator]');
      if (!uptime || uptimeBaseSeconds === null) return;
      const elapsed = Math.floor((Date.now() - uptimeBaseStamp) / 1000);
      uptime.textContent = formatUptimeSeconds(uptimeBaseSeconds + elapsed);
      uptime.dataset.uptimeIncludesSeconds = 'true';
    }
    async function hydrateUptime() { const uptime = document.querySelector('[data-uptime-indicator]');
      if (!uptime) return;
      try {
        const data = await fetch('/api/uptime').then(r => r.json()).catch(() => null);
        const seconds = Number(data?.uptimeSeconds ?? data?.seconds ?? NaN);
        uptimeBaseSeconds = Number.isFinite(seconds) ? seconds : secondsFromUptimeText(data?.uptime);
        uptimeBaseStamp = Date.now();
        if (uptimeBaseSeconds !== null) tickUptime();
        else uptime.textContent = 'uptime unavailable';
        uptime.dataset.uptimeLoaded = data?.ok ? 'true' : 'false';
      } catch (_) { uptime.textContent = navigator.onLine ? 'uptime unavailable' : 'disconnected'; uptime.dataset.uptimeLoaded = 'false'; }
    }
    function fmtBytes(value) {
      if (value === null || value === undefined) return '—';
      const units = ['B', 'KB', 'MB', 'GB', 'TB'];
      let next = Number(value);
      let unit = 0;
      while (next >= 1024 && unit < units.length - 1) { next = next / 1024; unit += 1; }
      return next.toFixed(next >= 10 || unit === 0 ? 0 : 1) + ' ' + units[unit];
    }
    function formatChartTime(value = Date.now()) {
      const date = value instanceof Date ? value : new Date(value);
      return date.getMinutes() + ':' + date.getSeconds().toString().padStart(2, '0');
    }
    function metricPercent(value) { return value === null || value === undefined ? '—' : Number(value).toFixed(1) + '%'; }
    function loadToPercent(load) {
      if (load === null || load === undefined || !Number.isFinite(Number(load))) return null;
      const cores = navigator.hardwareConcurrency || 4;
      return Math.max(0, Math.min(100, (Number(load) / cores) * 100));
    }
    const statsChartState = { points: [], labels: [], cpu: [], temp: [], upload: [], download: [], lastRx: null, lastTx: null, lastIo: {}, lastStamp: null, ioSeries: {}, ioDevices: [] };
    function optionalNumber(value) { return value === null || value === undefined || value === '' || !Number.isFinite(Number(value)) ? null : Number(value); }
    function statsNetworkTotals(data) {
      const network = data.network || {};
      const directRx = optionalNumber(network.receivedBytes), directTx = optionalNumber(network.sentBytes);
      const interfaces = Array.isArray(network.interfaces) ? network.interfaces : [];
      return {
        rx: directRx !== null ? directRx : interfaces.reduce((sum, iface) => { const value = optionalNumber(iface.rxBytes); return value === null ? sum : (sum === null ? value : sum + value); }, null),
        tx: directTx !== null ? directTx : interfaces.reduce((sum, iface) => { const value = optionalNumber(iface.txBytes); return value === null ? sum : (sum === null ? value : sum + value); }, null)
      };
    }
    function holdLastValue(values) {
      let last = null;
      return values.map(value => value === null || value === undefined ? last : (last = value));
    }
    function rebuildStatsChartSeries() {
      const points = statsChartState.points;
      statsChartState.labels = points.map(point => formatChartTime(point.timestamp));
      statsChartState.cpu = holdLastValue(points.map(point => point.cpu));
      statsChartState.temp = holdLastValue(points.map(point => point.temp));
      statsChartState.download = holdLastValue(points.map(point => point.download));
      statsChartState.upload = holdLastValue(points.map(point => point.upload));
      const keys = new Set(points.flatMap(point => Object.keys(point.io || {})));
      statsChartState.ioSeries = Object.fromEntries([...keys].map(key => [key, {
        read: holdLastValue(points.map(point => point.io?.[key]?.read ?? null)),
        write: holdLastValue(points.map(point => point.io?.[key]?.write ?? null)), label: key
      }]));
    }
    function statsTimestamp(value) {
      const numeric = optionalNumber(value);
      if (numeric !== null) return numeric > 100000000000 ? numeric : numeric * 1000;
      const parsed = Date.parse(String(value || ''));
      return Number.isFinite(parsed) ? parsed : Date.now();
    }
    function statsSourceStale(data) {
      const stale = data?.telemetry?.sectionStale;
      return ['cpu', 'memory', 'network', 'storage', 'io', 'processes'].some(section => stale?.[section] === true);
    }
    function statsSectionStale(data, section) { return data?.telemetry?.sectionStale?.[section] === true; }
    function setStatsRendererLoading(elementId, loading, root = document) {
      const header = root.querySelector(`[data-stat-element-id="${elementId}"] .stat-header`);
      if (header) header.classList.toggle('stats-renderer-loading', Boolean(loading));
    }
    function statsRendererPresent(data, section, elementId, contentPresent) {
      const stale = statsSectionStale(data, section);
      setStatsRendererLoading(elementId, stale);
      if (stale) {
        const age = section === 'keaLeases' ? data?.telemetry?.rosterSampleAgeMs : data?.telemetry?.sampleAgeMs;
        if (age === null || age === undefined) return false;
      }
      return Boolean(contentPresent);
    }
    function pushChartPoint(data, timestamp = Date.now()) {
      if (statsSourceStale(data)) return false;
      const totals = statsNetworkTotals(data);
      const previousStamp = statsChartState.lastStamp;
      if (previousStamp !== null && timestamp < previousStamp) return false;
      const seconds = previousStamp === null || timestamp <= previousStamp ? null : Math.max(0.001, (timestamp - previousStamp) / 1000);
      const download = statsChartState.lastRx === null || totals.rx === null || seconds === null ? null : Math.max(0, (totals.rx - statsChartState.lastRx) / seconds);
      const upload = statsChartState.lastTx === null || totals.tx === null || seconds === null ? null : Math.max(0, (totals.tx - statsChartState.lastTx) / seconds);
      const io = {}, devices = Array.isArray(data.io?.devices) ? data.io.devices : [];
      devices.forEach(device => {
        const key = device.device || device.mount; if (!key) return;
        const previous = statsChartState.lastIo[key], readBytes = optionalNumber(device.readBytes), writeBytes = optionalNumber(device.writeBytes);
        io[key] = {
          read: previous && previous.readBytes !== null && readBytes !== null && seconds !== null ? Math.max(0, (readBytes - previous.readBytes) / seconds) : null,
          write: previous && previous.writeBytes !== null && writeBytes !== null && seconds !== null ? Math.max(0, (writeBytes - previous.writeBytes) / seconds) : null
        };
        if (readBytes !== null || writeBytes !== null) statsChartState.lastIo[key] = { readBytes: readBytes ?? previous?.readBytes ?? null, writeBytes: writeBytes ?? previous?.writeBytes ?? null };
      });
      if (previousStamp === null || timestamp > previousStamp) {
        if (totals.rx !== null) statsChartState.lastRx = totals.rx;
        if (totals.tx !== null) statsChartState.lastTx = totals.tx;
        statsChartState.lastStamp = timestamp;
      }
      const point = { timestamp, cpu: loadToPercent(data.resources?.load?.one), temp: optionalNumber(data.resources?.load?.cpuTemperatureCelsius), download, upload, io };
      const existing = statsChartState.points.findIndex(candidate => candidate.timestamp === timestamp);
      if (existing >= 0) statsChartState.points[existing] = point;
      else statsChartState.points.push(point);
      statsChartState.points.sort((left, right) => left.timestamp - right.timestamp);
      if (statsChartState.points.length > 60) statsChartState.points.splice(0, statsChartState.points.length - 60);
      rebuildStatsChartSeries();
      return true;
    }
    const statsCharts = { cpu: null, network: null, io: null };
    function destroyStatsChart(key) { if (statsCharts[key]) { statsCharts[key].destroy(); statsCharts[key] = null; } }
    function resetStatsChartState() {
      statsChartState.points = []; statsChartState.labels = []; statsChartState.cpu = []; statsChartState.temp = [];
      statsChartState.upload = []; statsChartState.download = []; statsChartState.lastRx = null; statsChartState.lastTx = null;
      statsChartState.lastIo = {}; statsChartState.lastStamp = null; statsChartState.ioSeries = {};
    }
    function themeCssColor(token, fallback) { const value = getComputedStyle(document.documentElement).getPropertyValue(token).trim(); return value || fallback; }
    function chartTicks(tokenOrColor, callback) { const color = tokenOrColor.startsWith('--') ? themeCssColor(tokenOrColor, '#4A5568') : tokenOrColor; return { color, maxTicksLimit: 10, autoSkip: true, callback }; }
    function chartGrid() { return { color: themeCssColor('--border', '#1E293B'), borderDash: [3, 3] }; }
    function chartTooltip(labelFormatter) { return { enabled: true, mode: 'index', intersect: false, callbacks: { label: labelFormatter } }; }
    function chartCommonOptions() { return { responsive: true, maintainAspectRatio: false, interaction: { mode: 'index', intersect: false }, layout: { padding: { left: 10, right: 10, top: 20, bottom: 20 } }, animation: { duration: 250 } }; }
    function lineDataset(label, data, color, yAxisID) { return { label, data, borderColor: color, backgroundColor: color, borderWidth: 2, fill: false, pointRadius: 0, pointHoverRadius: 0, tension: 0.4, yAxisID }; }
    function createCPUChart(ctx, labels, cpuData, tempData) {
      if (statsCharts.cpu) return statsCharts.cpu;
      statsCharts.cpu = new Chart(ctx, {
        type: 'line',
        data: { labels, datasets: [
          lineDataset('CPU Usage', cpuData, themeCssColor('--secondary', '#4A5568'), 'y-cpu'),
          lineDataset('Temperature', tempData, themeCssColor('--accent', '#90cff3'), 'y-temp')
        ] },
        options: Object.assign(chartCommonOptions(), {
          plugins: { tooltip: chartTooltip(context => context.dataset.label + ': ' + (context.parsed.y === null || context.parsed.y === undefined ? '—' : Number(context.parsed.y).toFixed(1)) + (context.dataset.yAxisID === 'y-temp' ? '°C' : '%')), legend: { position: 'bottom', align: 'center', labels: { usePointStyle: true, pointStyle: 'circle', boxWidth: 8, boxHeight: 8 } } },
          scales: {
            x: { ticks: chartTicks('--hiddenTabText', value => labels[value] || value), grid: { display: false } },
            'y-cpu': { type: 'linear', display: true, position: 'left', beginAtZero: true, max: 100, ticks: chartTicks('--hiddenTabText', value => Number(value).toFixed(0) + '%'), grid: chartGrid() },
            'y-temp': { type: 'linear', display: true, position: 'right', beginAtZero: true, max: 100, ticks: chartTicks('--hiddenTabText', value => Number(value).toFixed(0) + '°C'), grid: { display: false } }
          }
        })
      });
      return statsCharts.cpu;
    }
    function createNetworkChart(ctx, labels, downloadData, uploadData) {
      if (statsCharts.network) return statsCharts.network;
      const networkMax = Math.max(1, ...downloadData, ...uploadData) * 1.1;
      const networkTicks = { color: themeCssColor('--hiddenTabText', '#4A5568'), maxTicksLimit: 10, autoSkip: true, callback: value => fmtBytes(value) + '/s' };
      statsCharts.network = new Chart(ctx, {
        type: 'line',
        data: { labels, datasets: [
          lineDataset('Download Speed', downloadData, themeCssColor('--secondary', '#4A5568'), 'y'),
          lineDataset('Upload Speed', uploadData, themeCssColor('--accent', '#90cff3'), 'y-right')
        ] },
        options: Object.assign(chartCommonOptions(), {
          plugins: { tooltip: chartTooltip(context => context.dataset.label + ': ' + fmtBytes(context.parsed.y) + '/s'), legend: { position: 'bottom', align: 'center', labels: { usePointStyle: true, pointStyle: 'circle', boxWidth: 8, boxHeight: 8 } } },
          scales: {
            x: { ticks: chartTicks('--hiddenTabText', value => labels[value] || value), grid: { display: false } },
            y: { beginAtZero: true, suggestedMin: 0, max: networkMax, ticks: networkTicks, grid: chartGrid() },
            'y-right': { beginAtZero: true, suggestedMin: 0, max: networkMax, position: 'right', ticks: networkTicks, grid: { display: false } }
          }
        })
      });
      return statsCharts.network;
    }
    function diskDisplayName(device) {
      const mount = device.mount || '';
      if (mount === '/mnt/nas') return 'nas';
      if (mount === '/mnt/nasbackup') return 'nasbackup';
      if ((device.device || '').includes('sda6')) return 'sda6';
      return mount.replace(/^\/mnt\//, '') || device.device || 'disk';
    }
    function createIOChart(ctx, labels, datasets) {
      if (statsCharts.io) return statsCharts.io;
      statsCharts.io = new Chart(ctx, {
        type: 'line',
        data: { labels, datasets },
        options: Object.assign(chartCommonOptions(), {
          plugins: { legend: { display: false }, tooltip: chartTooltip(context => context.dataset.label + ': ' + fmtBytes(context.parsed.y) + '/s') },
          scales: {
            x: { ticks: chartTicks('--hiddenTabText', value => labels[value] || value), grid: { display: false } },
            y: { beginAtZero: true, suggestedMin: 0, suggestedMax: Math.max(1, ...datasets.flatMap(dataset => dataset.data)) * 1.1, ticks: chartTicks('--hiddenTabText', value => fmtBytes(value) + '/s'), grid: chartGrid() }
          }
        })
      });
      return statsCharts.io;
    }
    function renderCpuChart(data) {
      const stale=statsSectionStale(data,'cpu'); setStatsRendererLoading('cpu-chart',stale);
      const ctx = document.getElementById('cpuChart');
      if (ctx && window.Chart) {
        if (statsCharts.cpu && statsCharts.cpu.canvas !== ctx) destroyStatsChart('cpu');
        const existing = statsCharts.cpu;
        const chart = createCPUChart(ctx, statsChartState.labels, statsChartState.cpu, statsChartState.temp);
        if (existing) {
          chart.data.labels = statsChartState.labels;
          chart.data.datasets[0].data = statsChartState.cpu;
          chart.data.datasets[1].data = statsChartState.temp;
          chart.update();
        }
      }
      document.getElementById('load-1min').textContent = metricPercent(loadToPercent(data.resources?.load?.one));
      document.getElementById('load-5min').textContent = metricPercent(loadToPercent(data.resources?.load?.five));
      document.getElementById('load-15min').textContent = metricPercent(loadToPercent(data.resources?.load?.fifteen));
    }
    function interfaceLabel(name) {
      if (name === 'lan0') return 'LAN';
      if (name.startsWith('wl')) return 'Wi-Fi';
      if (name.startsWith('en')) return 'Ethernet';
      if (name.startsWith('veth')) return 'Service';
      return name;
    }
    function meaningfulInterface(iface) {
      const name = iface.name || '';
      if (!name || name === 'lo' || name === 'docker0' || name.startsWith('br-') || name.startsWith('virbr') || name.startsWith('vnet')) return false;
      if (!iface.rxBytes && !iface.txBytes) return false;
      return true;
    }
    function statsDomKey(value, fallback = 'item') {
      const raw = String(value ?? fallback);
      return encodeURIComponent(raw).replace(/[^A-Za-z0-9_-]/g, '_') || fallback;
    }
    function renderNetwork(data) {
      const stale=statsSectionStale(data,'network'); setStatsRendererLoading('network-chart',stale);
      const ctx = document.getElementById('networkChart');
      if (ctx && window.Chart) {
        if (statsCharts.network && statsCharts.network.canvas !== ctx) destroyStatsChart('network');
        const existing = statsCharts.network;
        const chart = createNetworkChart(ctx, statsChartState.labels, statsChartState.download, statsChartState.upload);
        if (existing) {
          const networkMax = Math.max(1, ...statsChartState.download, ...statsChartState.upload) * 1.1;
          chart.data.labels = statsChartState.labels;
          chart.data.datasets[0].data = statsChartState.download;
          chart.data.datasets[1].data = statsChartState.upload;
          chart.options.scales.y.max = networkMax;
          chart.options.scales['y-right'].max = networkMax;
          chart.update();
        }
      }
      const tbody = document.querySelector('[data-network-interfaces]');
      if (!tbody) return;
      const interfaces = data.network?.interfaces;
      if (Array.isArray(interfaces)) {
        const rows = interfaces.filter(meaningfulInterface).map(iface => {
          const label = interfaceLabel(iface.name);
          const suffix = label === iface.name ? '' : `<span class="interface-label"> (${escapeHtml(iface.name)})</span>`;
          return `<tr id="network-interface-${statsDomKey(iface.name)}" data-stats-key="${escapeHtml(iface.name)}"><td><span class="interface-name">${escapeHtml(label)}</span>${suffix}</td><td class="data-cell">${fmtBytes(iface.rxBytes)}</td><td class="data-cell">${fmtBytes(iface.txBytes)}</td></tr>`;
        }).join('') || '<tr id="network-interface-empty"><td colspan="3">No network interfaces reported.</td></tr>';
        morphLivePane(tbody, rows);
      } else {
        const totals = statsNetworkTotals(data);
        morphLivePane(tbody, `<tr id="network-interface-total" data-stats-key="total"><td><span class="interface-name">Network</span></td><td class="data-cell">${fmtBytes(totals.rx)}</td><td class="data-cell">${fmtBytes(totals.tx)}</td></tr>`);
      }
    }
    function renderDiskIo(data) {
      const stale=statsSectionStale(data,'io'); setStatsRendererLoading('io-section',stale);
      const controls = document.querySelector('[data-device-controls]'), checked = new Map(Array.from(controls?.querySelectorAll('input[type="checkbox"]') || []).map(input => [input.name, input.checked])), devices = data.io?.devices || [];
      if (controls) morphLivePane(controls, devices.map(device => {
        const name = diskDisplayName(device), readName = `read-${name}`, writeName = `write-${name}`, readChecked = checked.has(readName) ? checked.get(readName) : true, writeChecked = checked.has(writeName) ? checked.get(writeName) : true;
        const key = statsDomKey(device.device || device.mount || name);
        return `<div id="io-device-${key}" class="device-control" data-io-device="${escapeHtml(name)}" data-stats-key="${escapeHtml(device.device || device.mount || name)}"><div class="device-name">${escapeHtml(name)}</div><div class="device-checkboxes"><label id="io-read-label-${key}" class="drive-checkbox"><input id="io-read-${key}" type="checkbox" name="${escapeHtml(readName)}" value="${escapeHtml(name)}" ${readChecked ? 'checked' : ''}>Read</label><label id="io-write-label-${key}" class="drive-checkbox"><input id="io-write-${key}" type="checkbox" name="${escapeHtml(writeName)}" value="${escapeHtml(name)}" ${writeChecked ? 'checked' : ''}>Write</label></div></div>`;
      }).join('') || '<div id="io-device-empty" class="io-loading"><p>No disk I/O devices reported.</p></div>');
      statsChartState.ioDevices = devices;
      paintDiskIoDatasets();
    }
    function paintDiskIoDatasets() {
      const devices = statsChartState.ioDevices;
      const controls = document.querySelector('[data-device-controls]');
      const checked = new Map(Array.from(controls?.querySelectorAll('input[type="checkbox"]') || []).map(input => [input.name, input.checked]));
      const colors = ['--secondary', '--accent', '--warning', '--success', '--error'];
      const datasets = devices.flatMap((device, index) => {
        const key = device.device || device.mount;
        const name = diskDisplayName(device);
        const series = statsChartState.ioSeries[key] || { read: [0], write: [0] };
        const color = themeCssColor(colors[index % colors.length], '#4A5568');
        return [
          { label: `${name} Read`, data: series.read, statsSeriesKey: key, statsIoKind: 'read', borderColor: color, backgroundColor: color, borderWidth: 2, fill: false, pointRadius: 0, pointHoverRadius: 0, tension: 0.4 },
          { label: `${name} Write`, data: series.write, statsSeriesKey: key, statsIoKind: 'write', borderColor: color, backgroundColor: color, borderWidth: 2, borderDash: [3, 3], fill: false, pointRadius: 0, pointHoverRadius: 0, tension: 0.4 }
        ].filter(dataset => checked.get(`${dataset.label.endsWith(' Read') ? 'read' : 'write'}-${name}`) !== false);
      });
      const ctx = document.getElementById('io-chart');
      if (ctx && window.Chart) {
        if (statsCharts.io && statsCharts.io.canvas !== ctx) destroyStatsChart('io');
        const existing = statsCharts.io;
        const chart = createIOChart(ctx, statsChartState.labels, datasets);
        if (existing) {
          chart.data.labels = statsChartState.labels;
          chart.data.datasets.splice(0, chart.data.datasets.length, ...datasets);
          chart.options.scales.y.suggestedMax = Math.max(1, ...datasets.flatMap(dataset => dataset.data)) * 1.1;
          chart.update();
        }
      }
      const legend = document.getElementById('io-chart-legend');
      if (legend) morphLivePane(legend, datasets.map(dataset => `<span id="io-series-${statsDomKey(dataset.label)}" data-io-series="${escapeHtml(dataset.label)}">${escapeHtml(dataset.label)}</span>`).join(''));
    }
    const lastGoodMemory = { memory: null, swap: null };
    function renderMemory(data) {
      if (statsSectionStale(data,'memory')) { setStatsRendererLoading('memory-usage',true); return; }
      // A zero read is a dropped sample, never a real reading: hold the last known good.
      const freshMemory = data.resources?.memory || {};
      const freshSwap = data.resources?.swap || {};
      const memoryValid = Number(freshMemory.totalBytes) > 0 && Number(freshMemory.usedBytes) > 0;
      const swapValid = Number(freshSwap.totalBytes) > 0;
      const holdingInvalidRead = (!memoryValid && Boolean(lastGoodMemory.memory)) || (!swapValid && Boolean(lastGoodMemory.swap));
      setStatsRendererLoading('memory-usage',holdingInvalidRead);
      if (memoryValid) lastGoodMemory.memory = freshMemory;
      if (swapValid) lastGoodMemory.swap = freshSwap;
      const memory = lastGoodMemory.memory || freshMemory;
      const swap = lastGoodMemory.swap || freshSwap;
      const memoryPercent = Number(memory.percent || 0);
      const swapPercent = Number(swap.percent || 0);
      document.getElementById('memory-bar-fill').style.width = memoryPercent + '%';
      document.getElementById('memory-percent').textContent = metricPercent(memoryPercent);
      document.getElementById('memory-used').textContent = 'Used: ' + fmtBytes(memory.usedBytes);
      document.getElementById('memory-available').textContent = 'Available: ' + fmtBytes(memory.freeBytes);
      document.getElementById('memory-total').textContent = 'Total: ' + fmtBytes(memory.totalBytes);
      document.getElementById('swap-bar-fill').style.width = swapPercent + '%';
      document.getElementById('swap-percent').textContent = metricPercent(swapPercent);
      document.getElementById('swap-used').textContent = 'Used: ' + fmtBytes(swap.usedBytes);
      document.getElementById('swap-free').textContent = 'Free: ' + fmtBytes(swap.freeBytes);
      document.getElementById('swap-total').textContent = 'Total: ' + fmtBytes(swap.totalBytes);
    }
    function renderDiskUsage(data) {
      const stale=statsSectionStale(data,'storage'); setStatsRendererLoading('disk-usage',stale);
      const target = document.querySelector('[data-disk-usage-stats]');
      if (!target) return;
      morphLivePane(target, (data.storage || []).map((drive, index) => {
        const label = drive.productLabel || drive.name || 'Storage';
        const mountLine = drive.mount ? `<div class="disk-mountpoint">Mount: ${drive.mount}</div>` : '';
        const key = statsDomKey(drive.mount || drive.name || `drive-${index}`);
        return `<div id="disk-usage-${key}" class="disk-usage-item" data-stats-key="${escapeHtml(drive.mount || drive.name || `drive-${index}`)}"><div class="disk-usage-header"><div class="disk-device">${label} (${Number(drive.usagePercent || 0).toFixed(1)}%)</div>${mountLine}</div><div class="disk-usage-bar"><div class="disk-usage-fill" style="width:${drive.usagePercent || 0}%"></div></div><div class="disk-usage-details"><div>Used: ${fmtBytes(drive.usedBytes)}</div><div>Free: ${fmtBytes(drive.freeBytes)}</div><div>Total: ${fmtBytes(drive.totalBytes)}</div></div></div>`;
      }).join('') || '<div id="disk-usage-empty" class="disk-usage-loading"><p>No storage usage reported.</p></div>');
    }
    function statsAuthorizedBinding(binding) { return Boolean(binding && binding.guest === 'stats' && headerState.isAdmin && scaffoldRegistry.current(binding)); }
    // Stats can show this roster to Guests, even when the Admin clients have never loaded.
    const networkRosterPrivacy = { anonymized: false };
    function networkRosterValue(value, kind, anonymized) {
      const raw = String(value || '—');
      if (!anonymized) return escapeHtml(raw);
      if (kind === 'mac') return raw.split(':').map((part, index) => index < 3 ? part : '••').join(':');
      if (kind === 'ip') return raw.replace(/\.\d+$/, '.•••');
      return 'Private device';
    }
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
    function renderStatsNetworkRoster(binding, { roster, notes }) {
      if (!scaffoldRegistry.current(binding)) return;
      const { anonymized } = networkRosterPrivacy;
      const show = (value, kind) => networkRosterValue(value, kind, anonymized);
      const targets = binding.root.querySelectorAll('[data-identity-roster-host][data-identity-perspective="liveness"] [data-identity-roster]');
      targets.forEach(target => {
        if (!scaffoldReadProjectionAllowed(target, false)) return;
        const rows = roster.map(row => {
          const names = (row.dns_names || []).join(', ') || '—';
          const marks = (row.mismatches || []).map(value => String(value ?? '—')).join(', ') || 'None';
          const activity = identityLastActivityView(row, Date.now());
          const canonicalMac = canonicalNetworkNoteMac(row.mac);
          const note = canonicalMac ? notes[canonicalMac] ?? '' : '';
          const mac = escapeHtml(row.mac);
          const pencil = headerState.isAdmin ? `<button type="button" class="edit-note-button" data-edit-note-button data-mac="${mac}" data-note="${escapeHtml(note)}" title="Edit device note" aria-label="Edit note for ${mac}"><i class="fas fa-pencil-alt" aria-hidden="true"></i></button>` : '';
          return `<tr data-device-mac="${mac}" data-scaffold-key="identity-row:${mac}" data-roster-emphasis="liveness"><td><code>${show(row.mac, 'mac')}</code></td><td title="${anonymized ? '' : escapeHtml(activity.title)}">${show(activity.text, 'hostname')}</td><td>${show(row?.observed_lease?.ip, 'ip')}</td><td>${show(names, 'hostname')}</td><td class="device-note-cell" data-label="Note:"><span class="note-text" data-note-text data-mac="${mac}">${show(note, 'hostname')}</span>${pencil}</td><td>${escapeHtml(row.claim_state || 'unclaimed')}</td><td>${escapeHtml(marks)}</td></tr>`;
        }).join('') || '<tr data-scaffold-key="identity-empty-liveness"><td colspan="7">No devices reported.</td></tr>';
        morphLivePane(target, `<table class="identity-roster"><thead><tr><th>MAC</th><th>Last activity</th><th>Observed IP</th><th>Names</th><th>Note</th><th>Claim state</th><th>Mismatches</th></tr></thead><tbody>${rows}</tbody></table>`);
      });
    }
    function renderStatsRoster(data, projection) {
      const binding = projection?.binding, run = projection?.run;
      if (!binding || binding.guest !== 'stats' || !scaffoldRegistry.current(binding, run)) return;
      const stale=statsSectionStale(data,'keaLeases'); setStatsRendererLoading('kea-leases',stale,binding.root);
      const roster = data?.keaLeases?.entries;
      if (!Array.isArray(roster)) throw new Error('Network activity entries are unavailable');
      const notes = Object.fromEntries(roster.map(row => [canonicalNetworkNoteMac(row.mac), row.note ?? '']).filter(([mac]) => mac));
      if (!scaffoldRegistry.current(binding, run)) return;
      if (headerState.isAdmin) adminClients?.acceptStatsRoster(roster, notes);
      renderStatsNetworkRoster(binding, { roster, notes });
    }
    function normalizeNetworkNotes(payload) { const notes = payload?.networkNotes || payload?.notes || payload?.data?.networkNotes || payload?.data?.notes || payload; return notes && typeof notes === 'object' && !Array.isArray(notes) ? notes : {}; }
    function canonicalNetworkNoteMac(value) { const raw = String(value ?? ''), match = raw.match(/^([0-9a-f]{2})([:-])(?:[0-9a-f]{2}\2){4}[0-9a-f]{2}$/i); return match ? raw.split(match[2]).map(octet => octet.toUpperCase()).join(':') : null; }
    const noteModal = document.querySelector('dialog#edit-note-modal');
    let noteEditor = null;
    function closeNoteModal(options) {
      if (!noteEditor) return;
      noteEditor = null;
      noteModal.querySelector('[data-note-modal-title]').textContent = 'Edit Note';
      noteModal.querySelector('[data-note-textarea]').value = '';
      const error = noteModal.querySelector('[data-note-error]');
      error.textContent = ''; error.hidden = true;
      noteModal.querySelector('[data-note-confirm]').disabled = false;
      closeCrownDialog(noteModal, options);
    }
    function openNoteModal(opener) {
      const { mac, note = '' } = opener.dataset;
      if (!headerState.isAdmin || !noteModal || noteModal.open || !mac) return;
      noteEditor = { mac };
      noteModal.querySelector('[data-note-modal-title]').textContent = `Edit Note for ${mac}`;
      const textarea = noteModal.querySelector('[data-note-textarea]');
      textarea.value = note;
      openOwnedCrownDialog(noteModal, closeNoteModal, opener);
      textarea.focus();
    }
    noteModal?.addEventListener('click', event => {
      if (event.target.closest('[data-modal-dismiss]')) closeNoteModal();
      else if (event.target.closest('[data-note-confirm]')) void saveDeviceNote();
    });
    noteModal?.addEventListener('close', () => { if (!noteModal.open) closeNoteModal(); });
    async function saveDeviceNote() {
      const binding = scaffoldRegistry.capture('stats');
      const editor = noteEditor;
      const clients = adminClients;
      if (!clients || !statsAuthorizedBinding(binding) || !noteModal?.open || !editor) return;
      const save = noteModal.querySelector('[data-note-confirm]');
      if (save.disabled) return;
      const { mac } = editor, note = noteModal.querySelector('[data-note-textarea]').value;
      const errorNode = noteModal.querySelector('[data-note-error]');
      const current = () => noteEditor === editor && noteModal.open && statsAuthorizedBinding(binding);
      save.disabled = true; errorNode.hidden = true;
      try {
        const response = await fetch('/api/network/notes', { method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ mac, note }) });
        if (!response.ok) throw new Error(`Save failed (${response.status})`);
        if (!current()) return;
        renderStatsNetworkRoster(binding, clients.updateStatsRosterNote(canonicalNetworkNoteMac(mac), note));
        closeNoteModal(); showCoronatioToast('Device note saved', 'success');
      } catch (error) {
        if (current()) { errorNode.textContent = String(error); errorNode.hidden = false; }
      } finally {
        if (noteEditor === editor) save.disabled = false;
      }
    }
    function renderProcesses(data) {
      const stale=statsSectionStale(data,'processes'); setStatsRendererLoading('process-usage',stale);
      const target = document.querySelector('[data-process-usage-list]');
      if (!target) return;
      const processes = data.processes || [];
      const bar = document.querySelector('[data-stats-process-bar-template]');
      const empty = document.querySelector('[data-stats-process-empty-template]');
      const fragment = document.createDocumentFragment();
      processes.forEach(process => {
        const row = bar?.content.firstElementChild?.cloneNode(true); if (!row) return;
        const value = Math.max(0, Math.min(100, Number(process.cpuPercent) || 0));
        row.title = `Process: ${process.name}\nMemory: ${fmtBytes(process.memoryBytes)}\nCPU: ${value.toFixed(1)}%\nInstances: ${process.processCount || 1}`;
        row.querySelector('.ui-progress-bar__label').textContent = process.name;
        row.querySelector('.ui-progress-bar__label-right').textContent = value.toFixed(1) + '%';
        const meter = row.querySelector('[role="meter"]'); meter.setAttribute('aria-label', `${process.name} CPU`); meter.setAttribute('aria-valuenow', String(value));
        row.querySelector('.ui-progress-bar__fill').style.width = value + '%'; fragment.append(row);
      });
      if (!processes.length && empty) fragment.append(empty.content.cloneNode(true));
      target.replaceChildren(fragment);
    }
    function syncStatsChartsFromState(binding, context) {
      if (!binding || !context?.current()) return false;
      const cpuCanvas = binding.root.querySelector('#cpuChart'), cpu = statsCharts.cpu;
      if (cpu && cpu.canvas === cpuCanvas) {
        if (!context.current()) return false;
        cpu.data.labels = statsChartState.labels;
        cpu.data.datasets[0].data = statsChartState.cpu;
        cpu.data.datasets[1].data = statsChartState.temp;
        if (!context.current()) return false;
        cpu.update();
      }
      const networkCanvas = binding.root.querySelector('#networkChart'), network = statsCharts.network;
      if (network && network.canvas === networkCanvas) {
        if (!context.current()) return false;
        const networkMax = Math.max(1, ...statsChartState.download, ...statsChartState.upload) * 1.1;
        network.data.labels = statsChartState.labels;
        network.data.datasets[0].data = statsChartState.download;
        network.data.datasets[1].data = statsChartState.upload;
        network.options.scales.y.max = networkMax;
        network.options.scales['y-right'].max = networkMax;
        if (!context.current()) return false;
        network.update();
      }
      const ioCanvas = binding.root.querySelector('#io-chart'), io = statsCharts.io;
      if (io && io.canvas === ioCanvas) {
        if (!context.current()) return false;
        io.data.labels = statsChartState.labels;
        io.data.datasets.forEach(dataset => {
          const series = statsChartState.ioSeries[dataset.statsSeriesKey];
          if (series && ['read', 'write'].includes(dataset.statsIoKind)) dataset.data = series[dataset.statsIoKind];
        });
        io.options.scales.y.suggestedMax = Math.max(1, ...io.data.datasets.flatMap(dataset => dataset.data)) * 1.1;
        if (!context.current()) return false;
        io.update();
      }
      return context.current();
    }
    function historyTimestamp(sample, bucket) {
      const raw = optionalNumber(sample?.ts);
      if (raw !== null) return raw > 100000000000 ? raw : raw * 1000;
      const minute = optionalNumber(bucket);
      if (minute === null) return null;
      return minute > 100000000000 ? minute : (minute > 1000000000 ? minute * 1000 : minute * 60000);
    }
    function historyPoint(sample, timestamp) {
      const load = sample?.load || {}, throughput = sample?.network?.throughput || {}, diskThroughput = sample?.disk?.throughput || {}, io = {};
      (Array.isArray(sample?.disk?.io) ? sample.disk.io : []).forEach(device => {
        const key = device?.device || device?.mount;
        if (key) io[key] = { read: optionalNumber(diskThroughput.readBytesPerSecond), write: optionalNumber(diskThroughput.writeBytesPerSecond) };
      });
      return { timestamp, cpu: loadToPercent(load.one), temp: optionalNumber(sample?.temperature?.celsius), download: optionalNumber(throughput.rxBytesPerSecond), upload: optionalNumber(throughput.txBytesPerSecond), io };
    }
    function mergeStatsHistory(points, latestSample, latestTimestamp, context) {
      if (!context.current()) return false;
      const merged = new Map(points.map(point => [point.timestamp, historyPoint(point.sample, point.timestamp)]));
      statsChartState.points.forEach(point => merged.set(point.timestamp, point));
      const next = [...merged.values()].sort((left, right) => left.timestamp - right.timestamp);
      statsChartState.points = next.slice(-60);
      if (!context.current()) return false;
      if (latestSample && (statsChartState.lastStamp === null || latestTimestamp > statsChartState.lastStamp)) {
        statsChartState.lastStamp = latestTimestamp;
        const totals = statsNetworkTotals({ network: latestSample.network });
        if (totals.rx !== null) statsChartState.lastRx = totals.rx;
        if (totals.tx !== null) statsChartState.lastTx = totals.tx;
        (Array.isArray(latestSample.disk?.io) ? latestSample.disk.io : []).forEach(device => {
          const key = device?.device || device?.mount;
          if (!key) return;
          const readBytes = optionalNumber(device.readBytes), writeBytes = optionalNumber(device.writeBytes);
          if (readBytes !== null || writeBytes !== null) {
            const previous = statsChartState.lastIo[key] || {};
            statsChartState.lastIo[key] = { readBytes: readBytes ?? previous.readBytes ?? null, writeBytes: writeBytes ?? previous.writeBytes ?? null };
          }
        });
      }
      if (!context.current()) return false;
      rebuildStatsChartSeries();
      if (!context.current()) return false;
      return syncStatsChartsFromState(context.binding, context);
    }
    const statsSnapshotTimeoutMs = 5500;
    const statsHistoryAttemptedBindings = new WeakSet();
    let statsPaneBinding = null;
    const statsBindingsWatched = new WeakSet();
    function watchStatsPaneBinding(binding) {
      if (!binding) return;
      statsPaneBinding = binding;
      if (statsBindingsWatched.has(binding)) return;
      statsBindingsWatched.add(binding);
      scaffoldRegistry.onRetire(binding, () => { if (statsPaneBinding === binding) statsPaneBinding = null; });
    }
    let statsHistoryLoaded = false;
    function setStatsHistoryStatus(binding, message, state = 'stale', retry = false, hidden = false, preserveReadySlots = false) {
      if (!binding || !scaffoldRegistry.current(binding)) return;
      const status = binding.root.querySelector('[data-stats-history-status]');
      if (!status || !scaffoldReadProjectionAllowed(status, preserveReadySlots)) return;
      status.hidden = hidden;
      status.dataset.state = state;
      status.textContent = message;
      if (retry) {
        const button = document.querySelector('[data-stats-history-retry-template]')?.content.firstElementChild?.cloneNode(true);
        if (button) status.append(document.createTextNode(' '), button);
      }
    }
    function startStatsHistory(binding) {
      if (!binding || statsHistoryLoaded || statsHistoryAttemptedBindings.has(binding) || !scaffoldRegistry.current(binding)) return Promise.resolve(false);
      statsHistoryAttemptedBindings.add(binding);
      setStatsHistoryStatus(binding, 'Loading saved chart history…', 'pending', false, false, true);
      return scaffoldRegistry.run(binding, 'stats-history', async context => {
        const history = await context.fetchJson('/api/stats/history');
        if (!context.current()) return false;
        if (!history || typeof history !== 'object' || Array.isArray(history) || history.ok === false
            || !history.tiers || !Array.isArray(history.tiers.raw) || !Array.isArray(history.tiers.minute)) {
          throw new Error('Stats history response is incomplete');
        }
        const raw = history.tiers.raw.map(sample => ({ sample, timestamp: historyTimestamp(sample) })).filter(point => point.timestamp !== null && point.sample && typeof point.sample === 'object');
        const firstRaw = raw.length ? Math.min(...raw.map(point => point.timestamp)) : Infinity;
        const minuteByTimestamp = new Map();
        history.tiers.minute.forEach(row => {
          const sample = row?.last, timestamp = historyTimestamp(sample, row?.bucket);
          if (sample && typeof sample === 'object' && timestamp !== null && timestamp < firstRaw) minuteByTimestamp.set(timestamp, sample);
        });
        const points = [...Array.from(minuteByTimestamp, ([timestamp, sample]) => ({ sample, timestamp })), ...raw].sort((left, right) => left.timestamp - right.timestamp);
        const selected = points.length <= 60 ? points : Array.from({ length: 60 }, (_, index) => points[Math.round(index * (points.length - 1) / 59)]);
        const latestPoint = points[points.length - 1];
        if (!context.current() || !mergeStatsHistory(selected, latestPoint?.sample, latestPoint?.timestamp, context)) return false;
        statsHistoryLoaded = true;
        if (!context.current()) return false;
        setStatsHistoryStatus(binding, points.length ? '' : 'No saved history yet.', 'ready', false, points.length > 0);
        return true;
      }, {
        slots: [], timeoutMs: 8000, slowMs: 750,
        onFailure: ({ current, reason }) => {
          if (!current() || !scaffoldRegistry.current(binding)) return;
          setStatsHistoryStatus(binding, `Saved chart history unavailable: ${reason || 'Read failed'}.`, 'stale', true, false, true);
        }
      });
    }
    const statsScaffoldFillers = Object.freeze({
      'stats.cpu': { present: data => statsRendererPresent(data, 'cpu', 'cpu-chart', Boolean(data?.resources?.load && ['one', 'five', 'fifteen'].every(key => Object.prototype.hasOwnProperty.call(data.resources.load, key)))), fill: data => renderCpuChart(data) },
      'stats.network': { present: data => statsRendererPresent(data, 'network', 'network-chart', Boolean(data?.network && typeof data.network === 'object' && (Array.isArray(data.network.interfaces) || (Object.prototype.hasOwnProperty.call(data.network, 'receivedBytes') && Object.prototype.hasOwnProperty.call(data.network, 'sentBytes'))))), fill: data => renderNetwork(data) },
      'stats.io': { present: data => statsRendererPresent(data, 'io', 'io-section', Boolean(data?.io && Array.isArray(data.io.devices))), fill: data => renderDiskIo(data) },
      'stats.memory': { present: data => statsRendererPresent(data, 'memory', 'memory-usage', Boolean(data?.resources?.memory)), fill: data => renderMemory(data) },
      'stats.storage': { present: data => statsRendererPresent(data, 'storage', 'disk-usage', Array.isArray(data?.storage)), fill: data => renderDiskUsage(data) },
      'stats.kea-leases': { present: data => statsRendererPresent(data, 'keaLeases', 'kea-leases', Array.isArray(data?.keaLeases?.entries)), fill: (data, projection) => renderStatsRoster(data, projection) },
      'stats.processes': { present: data => statsRendererPresent(data, 'processes', 'process-usage', Array.isArray(data?.processes)), fill: data => renderProcesses(data) }
    });
    async function readBundledStats(context) {
      watchStatsPaneBinding(context.binding);
      const data = await context.fetchJson('/api/stats');
      if (!context.current()) return false;
      if (!data || typeof data !== 'object' || Array.isArray(data) || data.ok === false) throw new Error('Stats snapshot is incomplete');
      const chartPresent = statsScaffoldFillers['stats.cpu'].present(data)
        || statsScaffoldFillers['stats.network'].present(data)
        || statsScaffoldFillers['stats.io'].present(data);
      if (chartPresent && context.current()) pushChartPoint(data, statsTimestamp(data.sampledAt));
      return data;
    }
    scaffoldRegistry.registerGuest({
      guest: 'stats',
      root: '[data-scaffold-root][data-guest-id="stats"]',
      read: readBundledStats,
      fillers: statsScaffoldFillers,
      timeoutMs: statsSnapshotTimeoutMs
    });
    async function hydrateStats() {
      const binding = scaffoldRegistry.capture('stats');
      if (!binding) return Promise.resolve(false);
      if (!binding.root.querySelector('[data-stat-element-id]')) return false;
      watchStatsPaneBinding(binding);
      startStatsHistory(binding);
      return scaffoldRegistry.read('stats', { readKey: 'stats-snapshot' });
    }
    document.addEventListener('click', event => {
      const button = event.target instanceof Element ? event.target.closest('[data-stats-history-retry]') : null;
      if (!button) return;
      const binding = scaffoldRegistry.capture('stats');
      if (!binding) return;
      event.preventDefault();
      button.disabled = true;
      scaffoldRegistry.retry(binding, 'stats-history').finally(() => { if (button.isConnected) button.disabled = false; });
    });
    window.addEventListener('coronatio:privileged-state-retired', () => {
      retireTestLanIpCatalogForGuest();
      closeNoteModal({ restoreFocus: false });
      document.querySelectorAll('[data-pane-panel="stats"] [data-edit-note-button]').forEach(button => button.remove());
    });
    window.addEventListener('coronatio:native-pane-reset', event => {
      const detail = event.detail || {}, pane = detail.pane;
      if (detail.id !== 'stats' || !(pane instanceof Element) || !pane.isConnected || document.querySelector('[data-pane-panel="stats"]') !== pane) return;
      if (statsPaneBinding && scaffoldRegistry.current(statsPaneBinding)) return;
      statsPaneBinding = null;
      ['cpu', 'network', 'io'].forEach(destroyStatsChart);
      resetStatsChartState(); lastGoodMemory.memory = null; lastGoodMemory.swap = null; statsHistoryLoaded = false;
    });
    function escapeHtml(value) {
      return String(value ?? '').replace(/[&<>"']/g, char => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[char]));
    }
    let factoryPortalNamesPromise;
    function factoryPortalNames() {
      if (!factoryPortalNamesPromise) factoryPortalNamesPromise = fetch('/api/portals/factory', { cache: 'no-store' }).then(response => response.ok ? response.json() : Promise.reject(new Error(`Factory portals unavailable (${response.status})`))).then(payload => new Set(payload.factoryPortals || [])).catch(error => { factoryPortalNamesPromise = undefined; throw error; });
      return factoryPortalNamesPromise;
    }
    function setPortalFormError(form, field, message) {
      const input = form.elements[field], node = form.querySelector(`[data-portal-error-for="${field}"]`);
      if (message) { const bubble = node?.closest('details.ui-collapsible--bubble'); if (bubble) bubble.open = true; }
      if (input) input.classList.toggle('error', Boolean(message));
      if (node) { node.textContent = message || ''; node.hidden = !message; }
    }
    function portalAddError(form, message) {
      const node = form.querySelector('[data-portal-add-error]');
      if (node) { node.textContent = message || ''; node.hidden = !message; }
    }
    let portalFormOpening = 0;
    function addPortalForm(dialog) { return dialog?.querySelector('[data-portal-add-form]')?.closest('form'); }
    function resetAddPortalForm(form) {
      form.reset();
      form.querySelectorAll('details').forEach(details => { details.open = false; });
      ['name', 'description', 'localURL', 'services', 'port'].forEach(field => setPortalFormError(form, field, ''));
      portalAddError(form, '');
    }
    async function submitPortalForm(event) {
      event.preventDefault();
      const form = event.currentTarget;
      const dialog = form.closest('[data-add-portal-modal]');
      const opening = portalFormOpening;
      const isCurrent = () => dialog?.open && headerState.isAdmin && opening === portalFormOpening;
      const submit = event.submitter;
      if (!isCurrent() || submit?.disabled) return;
      const type = form.querySelector('input[name="type"]:checked')?.value || 'link';
      const name = form.elements.name.value.trim(), description = form.elements.description.value.trim();
      const servicesText = form.elements.services.value.trim(), services = servicesText.split(',').map(service => service.trim()).filter(Boolean);
      const portText = form.elements.port.value.trim(), port = Number(portText), localURL = form.elements.localURL.value.trim();
      portalAddError(form, '');
      const errors = { name: !name ? 'Give the portal a name.' : (!/[\p{L}\p{N}]/u.test(name) ? "That name can't be used. Use letters or numbers." : ''), description: !description ? 'Add one short line about it.' : '', services: type !== 'link' && !services.length ? 'Name at least one program, like jellyfin.' : '', port: type !== 'link' && (!portText || !Number.isInteger(port) || port < 1 || port > 65535) ? 'Use a number from 1 to 65535.' : '', localURL: !/^https?:\/\//.test(localURL) ? 'Start with http:// or https://' : '' };
      Object.entries(errors).forEach(([field, message]) => setPortalFormError(form, field, message));
      if (Object.values(errors).some(Boolean)) return;
      const portal = { name, description, type, localURL, services: type === 'link' ? [] : services }; if (type !== 'link') portal.port = port;
      if (submit) { submit.disabled = true; submit.setAttribute('aria-busy', 'true'); submit.textContent = 'Adding...'; }
      try {
        const response = await fetch('/api/portals', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(portal) });
        if (!response.ok) {
          if (!isCurrent()) return;
          if (response.status === 401 || response.status === 403) { portalAddError(form, 'Admin Mode has ended. Enter your PIN again.'); return; }
          if (response.status >= 500) { portalAddError(form, "Your box couldn't save it just now. Try again in a moment."); return; }
          const body = await response.json();
          if (!isCurrent()) return;
          const signal = body?.firstMissingSignal || body?.first_missing_signal || body?.signal || body?.error;
          if (signal === 'caduceus-portals-slug-exists') setPortalFormError(form, 'name', 'A portal with that name is already here. Pick another name.');
          else if (signal === 'coronatio-portal-store-unavailable') portalAddError(form, "Your box couldn't save it just now. Try again in a moment.");
          else portalAddError(form, "Your box couldn't save this portal. Check the addresses and try again.");
          return;
        }
        if (isCurrent()) closePortalModal(dialog);
        await refreshElementFragment('portals');
        showCoronatioToast(`Portal "${name}" created successfully`, 'success');
      } catch (_) { if (isCurrent()) portalAddError(form, "Your box couldn't save it just now. Try again in a moment."); }
      finally { if (submit) { submit.disabled = false; submit.removeAttribute('aria-busy'); submit.textContent = 'Add Portal'; } }
    }
    async function deletePortal(event) {
      event.preventDefault(); event.stopPropagation(); const opener = event.currentTarget; const name = opener.dataset.portalName || opener.dataset.deletePortal; if (!headerState.isAdmin || !name) return;
      try {
        const factoryNames = await factoryPortalNames(); if (factoryNames.has(name)) { showCoronatioToast('Factory portals cannot be deleted', 'error'); return; }
        const dialog = document.getElementById('delete-portal');
        if (!(dialog instanceof HTMLDialogElement) || dialog.open || !headerState.isAdmin) return;
        dialog.dataset.portalName = name;
        const text = dialog.querySelector('[data-portal-delete-name]');
        if (text) text.textContent = `Delete portal "${name}"?`;
        openOwnedCrownDialog(dialog, options => closeCrownDialog(dialog, options), opener);
      } catch (error) { showCoronatioToast(error.message || 'Failed to delete portal', 'error'); }
    }
    async function confirmDeletePortal(button) {
      const dialog = button.closest('dialog#delete-portal');
      const name = dialog?.dataset.portalName;
      if (!headerState.isAdmin || !dialog?.open || !name || button.disabled) return;
      button.disabled = true;
      try {
        const factoryNames = await factoryPortalNames(); if (factoryNames.has(name)) { showCoronatioToast('Factory portals cannot be deleted', 'error'); return; }
        if (!headerState.isAdmin || !dialog.open || dialog.dataset.portalName !== name) return;
        const response = await fetch(`/api/portals/${encodeURIComponent(name)}`, { method: 'DELETE', headers: {} });
        if (!response.ok) { const body = await response.json().catch(() => ({})); throw new Error(body.message || body.error || `Delete failed (${response.status})`); }
        closeCrownDialog(dialog);
        await refreshElementFragment('portals'); showCoronatioToast(`Portal "${name}" deleted`, 'success');
      } catch (error) { showCoronatioToast(error.message || 'Failed to delete portal', 'error'); }
      finally { button.disabled = false; }
    }

    function openPortalModal(opener) {
      const dialog = document.querySelector('[data-add-portal-modal]');
      if (!headerState.isAdmin || !(dialog instanceof HTMLDialogElement) || dialog.open) return;
      const form = addPortalForm(dialog);
      if (!form) return;
      const opening = ++portalFormOpening;
      resetAddPortalForm(form);
      openOwnedCrownDialog(dialog, options => closePortalModal(dialog, options), opener);
      form.elements.namedItem('name')?.focus();
      const slot = form.querySelector('[data-portal-kind-dot]');
      if (!slot) return;
      if (!slot.dataset.plainDot) slot.dataset.plainDot = slot.innerHTML;
      fetch('/api/explain/portal-kind', { cache: 'no-store' }).then(response => {
        if (!response.ok) throw new Error('unavailable');
        return response.text();
      }).then(markup => { if (dialog.open && opening === portalFormOpening && markup) slot.innerHTML = markup; }).catch(() => {});
    }
    function closePortalModal(dialog, options) {
      if (!(dialog instanceof HTMLDialogElement) || !dialog.open) return;
      const form = addPortalForm(dialog);
      if (form) {
        portalFormOpening++;
        resetAddPortalForm(form);
        const slot = form.querySelector('[data-portal-kind-dot]');
        if (slot?.dataset.plainDot) slot.innerHTML = slot.dataset.plainDot;
      }
      const report = portalStatusReadout(dialog);
      if (report) report.textContent = '';
      closeCrownDialog(dialog, options);
    }
    function cartridgeIdFromTitle(title) { return String(title || '').toLowerCase().trim().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, ''); }
    const caduceusStaffReceiptSchema = 'caduceus.staff.receipt.v1';
    function caduceusReceiptMatchesPath(body, path) {
      const prefix = '/api/v1/';
      if (body?.schema !== caduceusStaffReceiptSchema || !path.startsWith(prefix) || path.length === prefix.length) return false;
      const stop = path.slice(prefix.length), split = stop.lastIndexOf('/');
      return body.stop?.noun === (split < 0 ? stop : stop.slice(0, split)) && body.stop?.verb === (split < 0 ? '' : stop.slice(split + 1));
    }
    function cartridgeRows(payload, path) {
      const body = payload?.cartridges ?? payload ?? {};
      // The local proxy carries Caduceus's complete answer under cartridges.
      const receipt = payload?.schema === caduceusStaffReceiptSchema ? payload : body;
      if (receipt?.schema === caduceusStaffReceiptSchema) {
        if (!caduceusReceiptMatchesPath(receipt, path)) return [];
        if (Array.isArray(receipt.result)) return receipt.result;
      }
      return Array.isArray(body) ? body : (body.cartridges || body.rows || []);
    }
    const addTabDialogSelector = 'dialog.crown-dialog[data-add-tab-modal]';
    const addTabListRequests = new WeakMap();
    function isSafeLocalRepoSlug(repo) {
      if (typeof repo !== 'string' || repo.includes('..')) return false;
      const parts = repo.split('/');
      if (parts.length !== 2) return false;
      return parts.every(part => /^[A-Za-z0-9._-]+$/.test(part) && part !== '.' && part !== '..');
    }
    function formatProvenanceAge(provedAt) {
      if (typeof provedAt !== 'number' || !Number.isFinite(provedAt) || provedAt <= 0) return '';
      const seconds = Math.floor(Date.now() / 1000 - provedAt);
      if (seconds < 0) return '';
      if (seconds < 60) return 'just now';
      if (seconds < 3600) return `${Math.floor(seconds / 60)}m ago`;
      if (seconds < 86400) return `${Math.floor(seconds / 3600)}h ago`;
      return `${Math.floor(seconds / 86400)}d ago`;
    }
    async function loadCartridgeManagement() {
      const modal = document.querySelector(addTabDialogSelector);
      if (!modal?.open) return;
      const list = modal.querySelector('[data-cartridge-management-list]');
      const status = modal.querySelector('[data-tab-list-status]');
      const rowTemplate = modal.querySelector('[data-add-tab-row-template]');
      const linkedRowTemplate = modal.querySelector('template[data-add-tab-row-linked-template]');
      const emptyTemplate = modal.querySelector('[data-add-tab-empty-template]');
      const request = {};
      addTabListRequests.set(modal, request);
      const read = async path => { const response = await fetch(path, { cache: 'no-store' }); if (!response.ok) throw new Error('unavailable'); return response.json(); };
      const [legacy, made] = await Promise.allSettled([read('/api/v1/cartridges'), read('/api/v1/xenia-tabs')]);
      if (!modal.open || addTabListRequests.get(modal) !== request) return;

      const webRows = legacy.status === 'fulfilled' ? cartridgeRows(legacy.value, '/api/v1/appliance/guest-cartridge-registry/list-all-guest-cartridges-from-the-registry-file') : null;
      const madeRows = made.status === 'fulfilled' ? made.value?.tabs : null;
      const failures = [];
      const rows = [];
      if (Array.isArray(webRows)) webRows.forEach(row => rows.push({ id: row.id, name: row.title || row.id, lane: 'web', source: 'Running service' }));
      else failures.push('Running service tabs could not be read.');
      if (Array.isArray(madeRows)) madeRows.forEach(row => rows.push({ id: row.id, name: row.displayName || row.id, lane: 'made', repo: row.repo, ref: row.ref, provedAt: row.provedAt }));
      else failures.push('Installed repo tabs could not be read.');

      const content = document.createDocumentFragment();
      for (const row of rows) {
        const linked = row.lane === 'made' && isSafeLocalRepoSlug(row.repo) && linkedRowTemplate;
        const clone = (linked ? linkedRowTemplate : rowTemplate).content.cloneNode(true);
        const age = formatProvenanceAge(row.provedAt);
        const label = 'Built from ' + (row.ref || 'main') + (age ? ' · ' + age : '');
        const sourceEl = clone.querySelector('[data-add-tab-row-source]');
        if (linked) {
          if (sourceEl.firstChild && sourceEl.firstChild.nodeType === Node.TEXT_NODE) {
            sourceEl.firstChild.replaceData(0, 'Built from main'.length, label);
          }
          const codeLink = sourceEl.querySelector('a');
          if (codeLink) codeLink.setAttribute('href', 'https://git.home.arpa/' + row.repo);
        } else {
          sourceEl.textContent = row.lane === 'made' ? (row.repo ? label : 'Installed repo') : 'Running service';
        }
        clone.querySelector('[data-add-tab-row]').dataset.tabLane = row.lane;
        clone.querySelector('[data-add-tab-row-name]').textContent = row.name;
        const remove = clone.querySelector('[data-cartridge-remove]');
        remove.dataset.cartridgeRemove = row.id;
        remove.setAttribute('aria-label', `Remove ${row.name}`);
        content.append(clone);
      }
      if (!rows.length && !failures.length) content.append(emptyTemplate.content.cloneNode(true));
      list.replaceChildren(content);
      status.textContent = failures.join(' ');
      status.hidden = !failures.length;
    }
    async function refreshCartridgeTabs() { const active = currentActiveTabId(); const selected = await refreshTabBar(active); if (selected) showPane(selected); }
    async function copyTabRequest() { const content = document.querySelector('[data-tab-request] .ui-text-box__content'); if (!content) return; try { if (!navigator.clipboard?.writeText) throw new Error('clipboard unavailable'); await navigator.clipboard.writeText(content.textContent); showCoronatioToast('Copied', 'success'); } catch (_) { const range = document.createRange(); range.selectNodeContents(content); const selection = window.getSelection(); selection.removeAllRanges(); selection.addRange(range); showCoronatioToast('Select and copy the request.', 'info'); } }
    function showTabVerdict(payload, fallback) {
      const output = document.querySelector('[data-tab-refusals]'); if (!output) return;
      const rows = Array.isArray(payload?.refusals) ? payload.refusals : (Array.isArray(payload?.errors) ? payload.errors : (payload?.check || payload?.field || payload?.message ? [payload] : []));
      output.innerHTML = rows.length ? rows.map(row => `<div><span>${escapeHtml(row.message || fallback)}</span>${row.suggestion ? ` <span>${escapeHtml(row.suggestion)}</span>` : ''} <small>${escapeHtml([row.check, row.field].filter(Boolean).join(' · '))}</small></div>`).join('') : `<div>${escapeHtml(fallback)}</div>`;
    }
    async function postMadeTab(path, repo, adminOnly) { const body = typeof adminOnly === 'boolean' ? { repo, admin_only: adminOnly } : { repo }; const response = await fetch(path, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) }); const payload = await response.json().catch(() => ({})); return { response, payload }; }
    async function checkMadeTab(repo) {
      const result = await postMadeTab('/api/v1/xenia-tabs/validate', repo);
      if (!result.response.ok || result.payload.ok !== true || result.payload.verdict !== 'admissible') { showTabVerdict(result.payload, 'Could not check this tab.'); return false; }
      const output = document.querySelector('[data-tab-refusals]'); if (output) output.textContent = 'Ready to add.'; return true;
    }
    async function submitMadeTabForm(event) {
      event.preventDefault();
      const form = event.currentTarget;
      const repo = form.elements.repo.value.trim();
      const button = event.submitter ?? [...form.elements].find(control => control.type === 'submit');
      if (!repo || !button || button.disabled) return;
      const adminOnly = Boolean(document.querySelector('[data-add-tab-admin-only]')?.checked);
      button.disabled = true;
      try { if (!await checkMadeTab(repo)) return; if (form.elements.repo.value.trim() !== repo) { showTabVerdict({}, 'The repository changed. Check it again.'); return; }
        const result = await postMadeTab('/api/v1/xenia-tabs/admit', repo, adminOnly); if (!result.response.ok || result.payload.ok !== true || result.payload.verdict !== 'admitted') { showTabVerdict(result.payload, 'Could not add tab.'); return; }
        form.reset(); form.querySelector('[data-tab-refusals]')?.replaceChildren(); closeAddTabModal();
        showCoronatioToast('Added. It appears once it answers.', 'success'); await refreshCartridgeTabs();
      } catch (_) { showTabVerdict({}, 'Could not add tab.'); } finally { button.disabled = false; }
    }
    async function submitCartridgeForm(event) {
      event.preventDefault();
      const form = event.currentTarget;
      const title = form.elements.title.value.trim(), url = form.elements.url.value.trim(), id = cartridgeIdFromTitle(title);
      if (!id || !url) { showCoronatioToast('Title and URL are required', 'error'); return; }
      const submit = event.submitter ?? [...form.elements].find(control => control.type === 'submit');
      if (!submit || submit.disabled) return;
      submit.disabled = true;
      try { const response = await fetch('/api/v1/cartridges/admit', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ id, title, url, guest_class: 'iframe', admin_only: Boolean(document.querySelector('[data-add-tab-admin-only]')?.checked) }) }); const payload = await response.json().catch(() => ({})); if (!response.ok || payload.ok === false) throw new Error(payload.firstMissingSignal || 'Could not add tab'); form.reset(); closeAddTabModal(); showCoronatioToast(`Added ${title}`, 'success'); await refreshCartridgeTabs(); }
      catch (error) { showCoronatioToast(error.message || 'Could not add tab', 'error'); } finally { submit.disabled = false; } }
    async function removeCartridge(id, lane) { if (!id || !['web', 'made'].includes(lane)) return;
      try { const response = await fetch(lane === 'made' ? '/api/v1/xenia-tabs/remove' : '/api/v1/cartridges/remove', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ id }) }); const payload = await response.json().catch(() => ({})); if (!response.ok || payload.ok === false) throw new Error(payload.firstMissingSignal || 'Could not remove tab'); showCoronatioToast(`Removed ${id}`, 'success'); await loadCartridgeManagement(); await refreshCartridgeTabs(); }
      catch (error) { showCoronatioToast(error.message || 'Could not remove tab', 'error'); } }
    function openAddTabModal(opener) {
      const modal = document.querySelector(addTabDialogSelector);
      if (!headerState.isAdmin || !modal || modal.open) return;
      openCrownDialog(modal, opener);
      const listTab = modal.querySelector('[data-tab-id="list"]');
      switchScopedTabs(listTab);
      const assistant = modal.querySelector('[data-add-tab-assistant]');
      if (assistant) assistant.open = false;
      void loadCartridgeManagement();

      const slot = modal.querySelector('[data-tab-guide]');
      if (slot) {
        slot.replaceChildren();
        const opening = {};
        slot.tabGuideOpening = opening;
        fetch('/api/explain/your-own-tab-link', { cache: 'no-store' }).then(response => {
          if (!response.ok) throw new Error('unavailable');
          return response.text();
        }).then(markup => {
          if (!modal.open || slot.tabGuideOpening !== opening || !markup) return;
          const fragment = document.createElement('template');
          fragment.innerHTML = markup;
          const anchor = fragment.content.querySelector('a[href]');
          const url = anchor?.getAttribute('href');
          if (!url) return;
          anchor.textContent = "Read this HomeServer's tab-building guide";
          anchor.target = '_blank';
          anchor.rel = 'noopener noreferrer';
          slot.replaceChildren(anchor);
          const content = modal.querySelector('[data-tab-request] .ui-text-box__content');
          if (content) content.textContent = `Follow this HomeServer's tab-building guide at ${url}, publish its first release to this HomeServer's Git server, and give me the repository link so I can add it here.\n\nBuild a custom HomeServer tab that shows `;
        }).catch(() => {});
      }
      listTab?.focus();
    }
    function closeAddTabModal(modal = document.querySelector(addTabDialogSelector)) {
      if (!modal) return;
      closeCrownDialog(modal);
      addTabListRequests.delete(modal);
      modal.querySelector('[data-tab-refusals]')?.replaceChildren();
      modal.querySelector('[data-cartridge-management-list]')?.replaceChildren();
      const status = modal.querySelector('[data-tab-list-status]');
      if (status) { status.replaceChildren(); status.hidden = true; }
      const slot = modal.querySelector('[data-tab-guide]');
      if (slot) { slot.tabGuideOpening = null; slot.replaceChildren(); }
    }
    window.addEventListener('coronatio:privileged-state-retired', () => closeAddTabModal());
    function portalServiceFailureMessage(result, fallback = 'Service action failed') {
      const signal = result?.firstMissingSignal || result?.first_missing_signal;
      const expiredAttendanceSignals = new Set(['caduceus-attendance-refused', 'caduceus-attendance-pin-refused', 'exousia-pin-required', 'exousia-pin-wrong', 'caduceus-attendance-not-current', 'caduceus-attendance-invalid', 'caduceus-attendance-required', 'caduceus-stale-incarnation', 'caduceus-attendance-stale-incarnation']);
      const unreachableSignals = new Set(['caduceus-unreachable', 'caduceus-upstream-failed', 'caduceus-attendance-connect-refused', 'caduceus-attendance-connect-failed', 'caduceus-attendance-timeout', 'caduceus-attendance-socket-config-failed', 'caduceus-attendance-write-failed', 'caduceus-attendance-task-failed']);
      if (expiredAttendanceSignals.has(signal)) return 'Admin session expired. Enter the PIN again.';
      if (unreachableSignals.has(signal)) return 'The appliance service controller is unreachable.';
      return result?.message || result?.error || result?.output || result?.stdout || fallback;
    }
    function portalStatusReadout(dialog) { return dialog?.querySelector('[data-service-status-content] [data-log-content]'); }
    function showPortalServiceStatus(results, opener) {
      if (!headerState.isAdmin) return;
      const dialog = document.querySelector('[data-service-status-modal]');
      const content = portalStatusReadout(dialog);
      if (!content) return;
      content.textContent = results.map(result => {
        const header = `=== ${result.service || 'service'} ===`; const decoratedError = result.decoratedError || (result.error ? portalServiceFailureMessage(result, result.error) : ''); const status = decoratedError || result.output || result.message || result.stdout || result.raw || 'No status available';
        if (decoratedError) return `${header}\n⚠️ Error State:\n${status}`;
        const isActive = result.active !== undefined ? result.active : result.success;
        return `${header}\n${!isActive ? '⚠️ Service Inactive/Failed:\n' : ''}${status}`;
      }).join('\n\n');
      openOwnedCrownDialog(dialog, options => closePortalModal(dialog, options), opener);
    }
    const portalServiceSettles = new Map();
    const portalServiceBusy = new Map();
    function portalServiceCardName(card) {
      if (card?.dataset.portalName) return card.dataset.portalName;
      return portalServiceNames(card?.querySelector('[data-portal-services]')).join(', ');
    }
    function portalServiceNames(controls) {
      const raw = controls?.dataset.portalServices || '[]';
      try { const result = JSON.parse(raw); return Array.isArray(result) ? result : []; }
      catch (_) { try { const result = JSON.parse(decodeURIComponent(raw)); return Array.isArray(result) ? result : []; } catch (_) { return []; } }
    }
    function setPortalServiceBusy(card, busy) {
      if (!card) return;
      const element = card.closest('[data-portal-element]') || card;
      element.querySelectorAll('[data-service-action], [data-portal-delete]').forEach(key => {
        key.disabled = Boolean(busy);
        if (!key.matches('[data-service-action]')) return;
        if (busy && key.dataset.serviceAction === busy.action) {
          if (!key.hasAttribute('aria-busy')) key.dataset.portalBusyLabel = key.textContent;
          key.setAttribute('aria-busy', 'true');
          const spinner = document.createElement('span');
          spinner.className = 'loading-spinner small';
          spinner.setAttribute('role', 'progressbar');
          spinner.setAttribute('aria-label', busy.announce);
          key.replaceChildren(spinner);
        } else if (!busy && key.hasAttribute('aria-busy')) {
          key.textContent = key.dataset.portalBusyLabel || '';
          delete key.dataset.portalBusyLabel;
          key.removeAttribute('aria-busy');
        }
      });
    }
    window.addEventListener('coronatio:privileged-state-retired', () => {
      portalServiceSettles.forEach(controller => controller.abort());
      portalServiceSettles.clear();
      const deleteDialog = document.getElementById('delete-portal');
      if (deleteDialog?.open) closeCrownDialog(deleteDialog, { restoreFocus: false });
      document.querySelectorAll('dialog[data-add-portal-modal][open], dialog[data-service-status-modal][open]')
        .forEach(dialog => closePortalModal(dialog, { restoreFocus: false }));
    });
    function settlePortalServiceAction(portalName, goal, controller, attendance, flight) {
      const { signal } = controller;
      let retry, expiry;
      signal.addEventListener('abort', () => {
        window.clearTimeout(expiry);
        window.clearTimeout(retry);
        if (portalServiceSettles.get(portalName) === controller) portalServiceSettles.delete(portalName);
      }, { once: true });
      const current = () => !signal.aborted && (flight.inFlight || performance.now() < flight.deadline) && headerState.isAdmin
        && coronatioAttendanceRuntime.currentAttendance === attendance;
      const read = async () => {
        if (!current()) { controller.abort(); return; }
        let settled = false;
        try {
          const response = await fetch('/api/status/services', { cache: 'no-store', signal });
          if (response.ok) {
            const snapshot = await response.json();
            if (current() && Array.isArray(snapshot?.services)) {
              applyCoreTopic('services.status', { status: 'snapshot', snapshot });
              settled = crownStore.latest('services.status') === snapshot
                && snapshot.services.some(row => row?.name === portalName && row.status === goal);
            }
          }
        } catch (_) { /* A missed read may retry only within this action's window. */ }
        if (goal && (flight.inFlight || !settled) && current()) retry = window.setTimeout(read, 1000);
        else controller.abort();
      };
      flight.finish = () => {
        flight.inFlight = false;
        flight.deadline = performance.now() + 30000;
        if (!signal.aborted) expiry = window.setTimeout(() => controller.abort(), 30000);
      };
      void read();
    }
    async function handlePortalServiceAction(event) {
      event.preventDefault();
      event.stopPropagation();
      const button = event.currentTarget;
      const controls = button.closest('[data-portal-services]');
      const card = button.closest('[data-portal-card]');
      const action = button.dataset.serviceAction;
      const services = portalServiceNames(controls);
      const portalName = card?.dataset.portalName || services.join(', ');
      if (button.disabled || portalServiceBusy.has(portalName)) return;
      if (!services.length) {
        if (action === 'status') showPortalServiceStatus([{ service: 'service', error: 'No services specified for this portal.' }], button);
        else showCoronatioToast('No services specified', 'error');
        return;
      }
      const verbs = { start: 'Starting ', stop: 'Stopping ', restart: 'Restarting ', enable: 'Enabling ', disable: 'Disabling ' };
      const announce = action === 'status' ? `Checking ${portalName} status…` : `${verbs[action]}${portalName}…`;
      const busy = { action, announce };
      portalServiceBusy.set(portalName, busy);
      setPortalServiceBusy(card, busy);
      showCoronatioToast(announce, 'info');
      const attendance = coronatioAttendanceRuntime.currentAttendance;
      let settleController;
      const flight = { inFlight: true, deadline: Infinity };
      const goal = action === 'stop' ? 'down' : ['start', 'restart'].includes(action) ? 'up' : null;
      portalServiceSettles.get(portalName)?.abort();
      if (portalName && headerState.isAdmin && action !== 'status') {
        settleController = new AbortController();
        portalServiceSettles.set(portalName, settleController);
        if (goal) settlePortalServiceAction(portalName, goal, settleController, attendance, flight);
      }
      const results = [];
      try {
        for (const service of services) {
          try {
            const response = await fetch('/api/service/control', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({ service, action })
            });
            const text = await response.text();
            let result;
            try { result = JSON.parse(text); } catch (_) { result = { success: false, error: `Failed to ${action} ${service} (HTTP ${response.status})` }; }
            const failed = !response.ok || result.ok === false || result.success === false;
            const decoratedError = failed ? portalServiceFailureMessage(result, `Failed to ${action} ${service}`) : '';
            results.push({ service, ...result, decoratedError });
            if (action !== 'status') {
              if (!failed) showCoronatioToast(`Successfully executed ${action} on ${service}`, 'success');
              else showCoronatioToast(decoratedError, 'error');
            }
          } catch (_) {
            const unreachableMessage = 'The appliance service controller is unreachable.';
            results.push({ service, action, error: unreachableMessage, decoratedError: unreachableMessage });
            if (action !== 'status') showCoronatioToast(unreachableMessage, 'error');
          }
        }
        if (action === 'status' && coronatioAttendanceRuntime.currentAttendance === attendance) showPortalServiceStatus(results, button);
      } finally {
        if (action !== 'status') {
          try {
            const response = await fetch('/api/status/services', { cache: 'no-store' });
            if (response.ok && coronatioAttendanceRuntime.currentAttendance === attendance) {
              const snapshot = await response.json();
              applyCoreTopic('services.status', { status: 'snapshot', snapshot });
            }
          } catch (_) { /* Keep the last known posture until the next snapshot. */ }
        }
        if (settleController && !settleController.signal.aborted) {
          if (goal) flight.finish();
          else {
            flight.inFlight = false;
            flight.deadline = performance.now() + 30000;
            settlePortalServiceAction(portalName, null, settleController, attendance, flight);
          }
        }
        portalServiceBusy.delete(portalName);
        setPortalServiceBusy(card, null);
        document.querySelectorAll('[data-portal-card]').forEach(currentCard => {
          if (portalServiceCardName(currentCard) === portalName) setPortalServiceBusy(currentCard, null);
        });
        const grid = document.querySelector('[data-portals-grid]');
        if (grid) applyPortalTileStatuses(grid, crownStore.latest('services.status'));
      }
    }
    function bindPortalFragmentControls(grid) {
      applyPortalTileStatuses(grid, crownStore.latest('services.status'));
      grid.querySelectorAll('[data-portal-card]').forEach(card => {
        const name = portalServiceCardName(card);
        if (portalServiceBusy.has(name)) setPortalServiceBusy(card, portalServiceBusy.get(name));
        if (card.dataset.portalFragmentControlsBound === 'true') return;
        card.dataset.portalFragmentControlsBound = 'true';
        const open = () => { const url = card.dataset.portalUrl; if (url && url !== '#') window.open(url, '_blank', 'noopener,noreferrer'); };
        card.addEventListener('click', event => { if (!event.target.closest('.admin-controls')) open(); });
        card.addEventListener('keydown', event => { if (event.target === card && (event.key === 'Enter' || event.key === ' ')) { event.preventDefault(); open(); } });
      });
      grid.querySelectorAll('[data-service-action]').forEach(button => { if (button.dataset.portalFragmentControlBound === 'true') return; button.dataset.portalFragmentControlBound = 'true'; button.addEventListener('click', handlePortalServiceAction); });
      grid.querySelectorAll('[data-portal-delete]').forEach(button => { if (button.dataset.portalFragmentControlBound === 'true') return; button.dataset.portalFragmentControlBound = 'true'; button.addEventListener('click', deletePortal); });
    }
    function applyPortalTileStatuses(grid, snapshot) {
      const statuses = ['up', 'down', 'partial', 'unknown'];
      const rows = new Map();
      if (Array.isArray(snapshot?.services)) {
        for (const row of snapshot.services) if (row?.name) rows.set(row.name, row);
      }
      for (const card of grid.querySelectorAll('[data-portal-card]')) {
        const names = portalServiceNames(card.querySelector('[data-portal-services]'));
        const norm = value => String(value || '').replace(/\.service$/, '');
        const unitRows = names.map(name => [...rows.values()].find(row => norm(row?.name) === norm(name)));
        const row = rows.get(card.dataset.portalName);
        const aggregate = values => values.length && values.every(value => value === true) ? true
          : values.length && values.every(value => value === false) ? false
          : values.length && values.every(value => typeof value === 'boolean') ? 'partial' : 'unknown';
        const unitStatus = aggregate(unitRows.map(item => item?.status === 'up' ? true : item?.status === 'down' ? false : null));
        const status = row?.status || (unitStatus === true ? 'up' : unitStatus === false ? 'down' : unitStatus);
        const next = statuses.includes(status) ? status : 'unknown';
        if (!card.classList.contains(next)) { card.classList.remove(...statuses); card.classList.add(next); }
      }
    }
    crownStore.subscribe('services.status', snapshot => {
      const grid = document.querySelector('[data-portals-grid]');
      if (grid) applyPortalTileStatuses(grid, snapshot);
    });
    const portalElementsChanged = window.consumeElementsChanged({
      paneId: 'portals',
      route: '/api/portals/elements',
      target: () => document.querySelector('[data-portals-grid]'),
      afterReplace: target => bindPortalFragmentControls(target)
    });
    const statsElementsChanged = window.consumeElementsChanged({
      paneId: 'stats',
      route: '/api/stats/elements',
      target: () => document.querySelector('[data-stats-viewport]'),
      afterReplace: () => { scaffoldRegistry.rebind('stats'); hydrateStats(); }
    });
    function refreshElementFragment(tabId) {
      return ({ portals: portalElementsChanged, stats: statsElementsChanged })[tabId]?.();
    }
    async function toggleElementVisibility(tabId, elementId, visible) {
      try {

        const response = await fetch('/api/tabs/elements', {
          method: 'PUT',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ tabId, elementId, visibility: visible })
        });
        const html = await response.text();
        if (!response.ok) {
          let message = `Failed to toggle visibility for ${elementId}`, refusal = html.includes('data-element-visibility-refusal="admin-session-required"') ? 'admin-session-required' : '';
          try { const error = JSON.parse(html); refusal = error.refusal || error.error || error.code || refusal; message = error.message || error.error || message; } catch (_) {}
          if (refusal === 'admin-session-required') { showCoronatioToast('Admin session expired — re-enter PIN', 'error'); setAdminMode(false); openPinModal('enter'); return; }
          showCoronatioToast(message, 'error'); return;
        }
        const target = tabId === 'portals' ? document.querySelector('[data-portals-grid]') : document.querySelector('[data-stats-viewport]');
        if (!target) return;
        const changed = morphLivePane(target, html);
        if (changed) {
          if (tabId === 'portals') bindPortalFragmentControls(target);
          if (tabId === 'stats') { scaffoldRegistry.rebind('stats'); hydrateStats(); }
          applyAdminDomState();
        }
      } catch (_) {
        showCoronatioToast(`Failed to toggle visibility for ${elementId}`, 'error');
      }
    }
    async function hydrateFavoriteManifest() {
      await runFavoriteLadder({ startAt: 0, useHash: true });
    }
    const checkingHealthBoards = new WeakSet();
    async function checkHealthBoard(board) {
      if (!board || checkingHealthBoards.has(board)) return;
      const list = board.querySelector('[data-health-board-rows]');
      const rowTemplate = board.querySelector('template[data-health-board-row]')?.content.firstElementChild;
      const count = board.querySelector('[data-health-board-count]');
      const caption = board.querySelector('[data-health-board-caption]');
      if (!list || !rowTemplate || !count || !caption) return;

      const doors = [{ name: 'Coronatio', path: '/health' }];
      for (const tab of document.querySelectorAll('nav.tab-bar .tab[data-admission-timeout-ms]')) {
        const id = tab.dataset.tabId;
        if (!id) continue;
        doors.push({
          name: tab.querySelector('.tab-name')?.textContent.trim() || '',
          path: `/api/tabs/${encodeURIComponent(id)}/health`,
        });
      }
      checkingHealthBoards.add(board);
      try {
        const rows = doors.map(({ name, path }) => {
          const row = rowTemplate.cloneNode(true);
          const state = row.querySelector('[data-health-board-state]');
          const sha = row.querySelector('[data-health-board-sha]');
          row.dataset.state = 'checking';
          row.querySelector('[data-health-board-name]').textContent = name;
          row.querySelector('[data-health-board-path]').textContent = path;
          state.textContent = 'Checking…';
          sha.textContent = '';
          return { row, state, sha, path };
        });
        list.replaceChildren(...rows.map(({ row }) => row));
        count.textContent = '–';
        caption.textContent = 'Checking…';

        const results = await Promise.all(rows.map(async ({ row, state, sha, path }) => {
          const controller = new AbortController();
          const timeout = setTimeout(() => controller.abort(), 5000);
          let answer;
          try {
            const response = await fetch(path, {
              cache: 'no-store',
              headers: { Accept: 'application/json' },
              redirect: 'error',
              signal: controller.signal,
            });
            if (response.ok) answer = await response.json();
          } catch (_) {
            // A failed request or unreadable reply leaves this door unanswered.
          } finally {
            clearTimeout(timeout);
          }
          const ok = answer?.ok === true;
          row.dataset.state = ok ? 'ok' : 'none';
          state.textContent = ok ? 'OK' : 'No answer';
          sha.textContent = ok && typeof answer.source_sha === 'string' ? answer.source_sha.slice(0, 7) : '';
          return ok;
        }));
        count.textContent = `${results.filter(Boolean).length} / ${rows.length}`;
        caption.textContent = 'answering OK';
      } finally {
        checkingHealthBoards.delete(board);
      }
    }
    // TEST-001: og Test UX-library chrome is allowed here: generic scoped tabs, demo modal, demo readbacks.
    function inTabScope(element, scope) {
      return element && element.closest('[data-tab-scope]') === scope;
    }
    function switchScopedTabs(tabButton) {
      const scope = tabButton?.closest('[data-tab-scope]');
      const selectedName = tabButton?.dataset.tabId;
      if (!scope || !selectedName) return;
      scope.querySelectorAll('[data-tab-id]').forEach(tab => {
        if (!inTabScope(tab, scope)) return;
        const selected = tab.dataset.tabId === selectedName;
        tab.classList.toggle('active', selected);
        tab.classList.toggle('ui-tab--active', selected);
        tab.setAttribute('aria-selected', String(selected));
      });
      scope.querySelectorAll('[data-tab-panel]').forEach(panel => {
        if (!inTabScope(panel, scope)) return;
        const selected = panel.dataset.tabPanel === selectedName;
        const opening = selected && !panel.classList.contains('active');
        panel.classList.toggle('active', selected);
        if (opening) {
          const board = panel.querySelector('[data-health-board]');
          if (inTabScope(board, scope)) void checkHealthBoard(board);
        }
      });
    }
    const motionTimers = new Set();
    function setMotionPhase(lifecycle, phase) {
      lifecycle.dataset.motionPhase = phase;
      const readback = lifecycle.querySelector('[data-motion-phase-readback]');
      if (readback) readback.textContent = phase;
    }
    function stillMotionLab(lab) {
      motionTimers.forEach(timer => clearTimeout(timer));
      motionTimers.clear();
      lab?.querySelectorAll('.is-running').forEach(specimen => specimen.classList.remove('is-running'));
      lab?.querySelectorAll('[data-motion-lifecycle]').forEach(lifecycle => setMotionPhase(lifecycle, 'REST'));
      lab?.querySelectorAll('.motion-toggle').forEach(toggle => toggle.setAttribute('aria-checked', 'false'));
    }
    function runMotionLifecycle(lifecycle) {
      stillMotionLab(lifecycle.closest('[data-animation-lab]'));
      const phases = [['ENTER', 0], ['HOLD', 320], ['EXIT', 960], ['REST', 1280]];
      phases.forEach(([phase, delay]) => {
        const timer = setTimeout(() => { setMotionPhase(lifecycle, phase); motionTimers.delete(timer); }, delay);
        motionTimers.add(timer);
      });
    }
    function playMotion(button) {
      const lab = button.closest('[data-animation-lab]');
      if (!lab) return;
      const lifecycle = button.closest('[data-motion-lifecycle]');
      if (lifecycle) return runMotionLifecycle(lifecycle);
      const specimen = button.closest('.animation-specimen');
      if (!specimen) return;
      const target = specimen.querySelector('.motion-progress, .motion-spinner, .motion-modal-stage, .motion-toggle, .motion-toast, .motion-card') || specimen;
      const running = target.classList.toggle('is-running');
      if (target.matches('.motion-toggle')) target.setAttribute('aria-checked', String(running));
      button.textContent = running ? 'Stop demo' : (button.dataset.animationPlay === '' && (target.matches('.motion-progress, .motion-spinner')) ? 'Start demo' : 'Play');
    }
    const testLanIpState = { start: 100, end: 163, taken: new Map([[103, 'Media server'], [120, 'Garden tablet']]), selected: 100, page: 0, live: false, hasCatalog: false, catalogStarted: false, catalogStale: false, binding: null, cycle: 0, startedCycle: 0, reads: { boundary: { state: 'unknown' }, leases: { state: 'unknown' }, reservations: { state: 'unknown' } } };
    const testUpstreamProviders = Object.freeze({ quad9: ['9.9.9.9', '149.112.112.112'], cloudflare: ['1.1.1.1', '1.0.0.1'], google: ['8.8.8.8', '8.8.4.4'] });
    const testDhcpRows = payload => Array.isArray(payload) ? payload : (payload?.leases || payload?.reservations || payload?.data || payload?.items || []);
    const testLanIpPageSize = 32;
    const testLanIpReadRoutes = Object.freeze({ boundary: '/api/network/dhcp/boundary', leases: '/api/network/dhcp/leases', reservations: '/api/network/dhcp/reservations' });
    const testLanIpReadKeys = Object.freeze({ boundary: 'test-network-boundary', leases: 'test-network-leases', reservations: 'test-network-reservations' });
    function testLanOctet(value) { const match = String(value || '').match(/^192\.168\.123\.(\d{1,3})$/); return match ? Number(match[1]) : null; }
    function testLanIpCatalogStatus() {
      const specimen = document.querySelector('[data-test-lan-ip-calendar]'); if (!specimen) return;
      let status = specimen.querySelector('[data-test-network-catalog-status]');
      if (!status) { status = document.createElement('div'); status.dataset.testNetworkCatalogStatus = ''; status.setAttribute('role', 'status'); status.setAttribute('aria-live', 'polite'); const calendar = specimen.querySelector('.ui-lan-ip-calendar'); if (calendar) calendar.after(status); else specimen.appendChild(status); }
      status.replaceChildren();
      const summary = testLanIpState.live ? 'Current network catalog.' : testLanIpState.hasCatalog ? 'Network catalog is stale; showing the last known range with selection disabled.' : testLanIpState.catalogStarted ? 'Demonstration range only; current network catalog is unavailable or incomplete and selection is disabled.' : 'Demonstration range; waiting for current network data.';
      status.append(document.createTextNode(summary));
      for (const name of ['boundary', 'leases', 'reservations']) {
        const read = testLanIpState.reads[name] || { state: 'unknown' };
        status.append(document.createTextNode(` · ${name}: ${read.state}`));
        if (read.state === 'error') {
          if (read.reason) status.append(document.createTextNode(` (${read.reason})`));
          if (testLanIpState.binding && scaffoldRegistry.current(testLanIpState.binding)) { const retry = document.createElement('button'); retry.type = 'button'; retry.dataset.scaffoldRetry = 'test'; retry.dataset.scaffoldReadKey = testLanIpReadKeys[name]; retry.textContent = `Retry ${name}`; status.append(document.createTextNode(' '), retry); }
        }
      }
    }
    function renderTestLanIpCalendar() {
      const specimen = document.querySelector('[data-test-lan-ip-calendar]'); const grid = specimen?.querySelector('[data-lan-ip-grid]'); if (!grid) return;
      const first = testLanIpState.start + testLanIpState.page * testLanIpPageSize; const last = Math.min(testLanIpState.end, first + testLanIpPageSize - 1);
      specimen.querySelector('[data-lan-ip-range]').textContent = `${first} - ${last}`;
      const blocked = testLanIpState.catalogStarted && !testLanIpState.live;
      specimen.querySelector('[data-lan-ip-prev]').disabled = blocked || first <= testLanIpState.start;
      specimen.querySelector('[data-lan-ip-next]').disabled = blocked || last >= testLanIpState.end;
      const html = Array.from({ length: Math.max(0, last - first + 1) }, (_, offset) => {
        const octet = first + offset, holder = testLanIpState.taken.get(octet), label = holder ? `192.168.123.${octet}, held by ${holder}` : `Select 192.168.123.${octet}`;
        return `<button type="button" class="ui-lan-ip-calendar__octet" data-lan-ip-octet="${octet}" data-scaffold-key="lan-ip-octet-${octet}" ${holder || blocked ? 'disabled' : ''} role="gridcell" aria-pressed="${testLanIpState.selected === octet}" aria-label="${escapeHtml(label)}"${holder ? ` title="${escapeHtml(holder)}"` : ''}>${octet}</button>`;
      }).join('');
      morphLivePane(grid, html);
      const selected = specimen.querySelector('[data-lan-ip-readout]');
      if (selected) selected.textContent = testLanIpState.selected === null ? (testLanIpState.catalogStarted && !testLanIpState.live ? 'No address selected; demonstration range only.' : 'No available address.') : `Selected address: 192.168.123.${testLanIpState.selected}${testLanIpState.live ? '' : testLanIpState.hasCatalog ? ' (last known; stale)' : ' (demonstration range)'}`;
      testLanIpCatalogStatus();
    }
    function retireTestLanIpCatalogForGuest() {
      testLanIpState.cycle += 1;
      testLanIpState.start = 100; testLanIpState.end = 163; testLanIpState.taken = new Map(); testLanIpState.selected = null; testLanIpState.page = 0;
      testLanIpState.live = false; testLanIpState.hasCatalog = false; testLanIpState.catalogStale = false; testLanIpState.catalogStarted = true; testLanIpState.binding = null;
      testLanIpState.reads = { boundary: { state: 'error', reason: 'Admin Mode required' }, leases: { state: 'error', reason: 'Admin Mode required' }, reservations: { state: 'error', reason: 'Admin Mode required' } };
      scaffoldRegistry.retire('test');
      renderTestLanIpCalendar();
    }
    function testLanIpCurrent(binding, context, cycle) { return Boolean(context.current() && scaffoldRegistry.current(binding) && viewportFamilyAdmitted('test') && headerState.isAdmin && testLanIpState.cycle === cycle); }
    function testLanIpEnvelopeRows(payload) {
      if (!payload || payload.ok !== true || !payload.payload || payload.payload.ok !== true || !Array.isArray(payload.payload.result)) throw new Error('Network catalog response is incomplete');
      return payload.payload.result;
    }
    function testLanIpProjectRead(name, rows) {
      if (name === 'boundary') {
        if (rows.length !== 1 || !rows[0] || typeof rows[0] !== 'object' || Array.isArray(rows[0])) throw new Error('Network boundary is unavailable');
        const start = testLanOctet(rows[0].start), end = testLanOctet(rows[0].end);
        if (!Number.isInteger(start) || !Number.isInteger(end) || start > end) throw new Error('Network boundary is invalid');
        return { start, end };
      }
      for (const row of rows) {
        if (!row || typeof row !== 'object' || Array.isArray(row)) throw new Error(`DHCP ${name} row is invalid`);
        const octet = testLanOctet(row.ip || row['ip-address'] || row.ipAddress);
        if (octet === null) throw new Error(`DHCP ${name} row has no valid address`);
      }
      return testDhcpRows(rows);
    }
    function applyTestLanIpCatalog(binding, context, cycle) {
      if (!testLanIpCurrent(binding, context, cycle)) return false;
      const reads = testLanIpState.reads;
      if (!['boundary', 'leases', 'reservations'].every(name => reads[name]?.state === 'ready')) return true;
      const boundary = reads.boundary.value, leaseRows = reads.leases.value, reservationRows = reads.reservations.value;
      const taken = new Map();
      [...leaseRows, ...reservationRows].forEach(row => { const octet = testLanOctet(row.ip || row['ip-address'] || row.ipAddress); const holder = String(row.hostname || row.device_name || row.name || 'Reserved device'); if (octet !== null) taken.set(octet, holder); });
      if (!testLanIpCurrent(binding, context, cycle)) return false;
      const previousSelected = testLanIpState.selected, previousPage = testLanIpState.page;
      const selectedStillFree = Number.isInteger(previousSelected) && previousSelected >= boundary.start && previousSelected <= boundary.end && !taken.has(previousSelected);
      const firstFree = Array.from({ length: boundary.end - boundary.start + 1 }, (_, index) => boundary.start + index).find(octet => !taken.has(octet));
      testLanIpState.start = boundary.start; testLanIpState.end = boundary.end; testLanIpState.taken = taken;
      testLanIpState.selected = selectedStillFree ? previousSelected : (firstFree ?? null);
      const lastPage = Math.max(0, Math.ceil((boundary.end - boundary.start + 1) / testLanIpPageSize) - 1);
      testLanIpState.page = selectedStillFree ? Math.min(lastPage, Math.max(0, previousPage)) : (testLanIpState.selected === null ? Math.min(lastPage, Math.max(0, previousPage)) : Math.floor((testLanIpState.selected - boundary.start) / testLanIpPageSize));
      testLanIpState.hasCatalog = true; testLanIpState.catalogStale = false; testLanIpState.live = true;
      renderTestLanIpCalendar();
      return true;
    }
    function runTestLanIpRead(binding, name, cycle) {
      const key = testLanIpReadKeys[name];
      return scaffoldRegistry.run(binding, key, async context => {
        if (!headerState.isAdmin) { if (testLanIpState.binding === binding) retireTestLanIpCatalogForGuest(); return false; }
        if (!context.current() || !scaffoldRegistry.current(binding) || !viewportFamilyAdmitted('test') || testLanIpState.cycle !== cycle) return false;
        if (testLanIpState.startedCycle !== cycle) {
          testLanIpState.startedCycle = cycle; testLanIpState.catalogStarted = true; testLanIpState.catalogStale = true; testLanIpState.live = false;
          testLanIpState.reads = { boundary: { state: 'waiting' }, leases: { state: 'waiting' }, reservations: { state: 'waiting' } };
        }
        testLanIpState.reads[name] = { state: 'pending' }; testLanIpState.catalogStale = true; testLanIpState.live = false;
        renderTestLanIpCalendar();
        const payload = await context.fetchJson(testLanIpReadRoutes[name]);
        if (!testLanIpCurrent(binding, context, cycle)) return false;
        const value = testLanIpProjectRead(name, testLanIpEnvelopeRows(payload));
        if (!testLanIpCurrent(binding, context, cycle)) return false;
        testLanIpState.reads[name] = { state: 'ready', value };
        if (!applyTestLanIpCatalog(binding, context, cycle)) return false;
        if (!testLanIpState.live) renderTestLanIpCalendar();
        return true;
      }, {
        slots: [], timeoutMs: 8000, slowMs: 750, supersede: false,
        onFailure: ({ current, reason }) => {
          if (!current() || !scaffoldRegistry.current(binding) || !viewportFamilyAdmitted('test') || testLanIpState.cycle !== cycle) return;
          testLanIpState.reads[name] = { state: 'error', reason: reason || 'Read failed' }; testLanIpState.catalogStale = true; testLanIpState.live = false;
          renderTestLanIpCalendar();
        }
      });
    }
    async function hydrateTestNetworkCatalog() {
      if (!viewportFamilyAdmitted('test')) return false;
      if (!headerState.isAdmin) { retireTestLanIpCatalogForGuest(); return false; }
      const binding = scaffoldRegistry.capture('test'); if (!binding) return false;
      if (testLanIpState.binding !== binding) {
        const previous = testLanIpState.binding;
        if (previous) scaffoldRegistry.retire(previous, 'Test catalog binding replaced');
        testLanIpState.binding = binding;
        scaffoldRegistry.onRetire(binding, () => {
          if (testLanIpState.binding !== binding) return;
          testLanIpState.binding = null; testLanIpState.live = false; testLanIpState.catalogStale = true; testLanIpState.catalogStarted = true;
          renderTestLanIpCalendar();
        });
      }
      const keys = Object.values(testLanIpReadKeys);
      if (!keys.some(key => binding.runs.has(key))) testLanIpState.cycle += 1;
      const cycle = testLanIpState.cycle;
      const results = await Promise.all(['boundary', 'leases', 'reservations'].map(name => runTestLanIpRead(binding, name, cycle)));
      return results.every(result => result !== false);
    }
    const now = new Date();
    const testMonthlyCalendarState = { displayedYear: now.getFullYear(), displayedMonth: now.getMonth(), selected: now };
    function renderTestMonthlyCalendar() { const specimen = document.querySelector('[data-ui-calendar-monthly]'); const grid = specimen?.querySelector('[data-ui-calendar-monthly-grid]'); if (!grid) return; const { displayedYear: year, displayedMonth: month, selected } = testMonthlyCalendarState, offset = (new Date(year, month, 1).getDay() + 6) % 7, days = new Date(year, month + 1, 0).getDate(), selectedInDisplayedMonth = selected.getFullYear() === year && selected.getMonth() === month; specimen.querySelector('[data-ui-calendar-monthly-month]').textContent = new Date(year, month, 1).toLocaleDateString(undefined, { month: 'long', year: 'numeric' }); grid.replaceChildren(...Array.from({ length: offset + days + ((7 - ((offset + days) % 7)) % 7) }, (_, index) => { if (index < offset || index >= offset + days) { const blank = document.createElement('span'); blank.className = 'ui-calendar-monthly__blank'; return blank; } const day = index - offset + 1, button = document.createElement('button'); button.type = 'button'; button.className = 'ui-calendar-monthly__day'; button.dataset.uiCalendarMonthlyDay = String(day); button.textContent = String(day); const isSelected = selectedInDisplayedMonth && day === selected.getDate(); button.setAttribute('aria-pressed', String(isSelected)); button.classList.toggle('is-selected', isSelected); return button; })); const output = specimen.querySelector('[data-ui-calendar-monthly-output]'); if (output) output.textContent = `Selected date: ${selected.toLocaleDateString(undefined, { dateStyle: 'long' })}`; }
    function renderTestUpstreamReadout(specimen) { const addresses = [...specimen.querySelectorAll('[data-upstream-provider]:checked')].flatMap(box => testUpstreamProviders[box.value] || []); const custom = specimen.querySelector('[data-upstream-custom-addresses]')?.value.split(',').map(value => value.trim()).filter(Boolean) || []; const dot = Boolean(specimen.querySelector('[data-upstream-dot]')?.checked); specimen.querySelector('[data-upstream-readout]').textContent = `Upstreams: [${[...addresses, ...custom].join(', ')}] · DoT: ${dot ? 'on' : 'off'}`; }

    document.body.addEventListener('click', event => {
      const crownOpen = event.target.closest('[data-crown-dialog-open]');
      if (crownOpen) {
        if (crownOpen.dataset.adminOnly === 'true' && !headerState.isAdmin) return;
        const pane = crownOpen.closest('[data-pane-panel]');
        const dialog = document.getElementById(crownOpen.dataset.crownDialogOpen);
        if (pane && dialog instanceof HTMLDialogElement && !dialog.open && dialog.matches('.crown-dialog') && dialog.closest('[data-pane-panel]') === pane) {
          guestCrownDialogs.add(dialog);
          openCrownDialog(dialog, crownOpen);
        }
        return;
      }
      const dismiss = event.target.closest('[data-modal-dismiss]');
      const guestDialog = dismiss?.closest('dialog.crown-dialog:modal');
      if (guestDialog && guestCrownDialogs.has(guestDialog)) { closeCrownDialog(guestDialog); return; }
      const toastSpawn = event.target.closest('[data-coronatio-toast-spawn]');
      if (toastSpawn) { showCoronatioToast(toastSpawn.dataset.toastMessage || 'Notification', toastSpawn.dataset.toastVariant || 'info'); return; }

      const toastDismiss = event.target.closest('[data-coronatio-toast]'); const loadingToggle = event.target.closest('[data-loading-spinner-toggle]');
      if (toastDismiss) { dismissCoronatioToast(toastDismiss); return; } if (loadingToggle) return toggleLoadingSpinnerDemo(loadingToggle);
      const catalogEye = event.target.closest('[data-ui-visibility-toggle]:not([data-stat-visibility-toggle]):not([data-tab-visibility-toggle]):not([data-portal-visibility-toggle])');
      if (catalogEye) { event.preventDefault(); const visible = catalogEye.dataset.visible !== 'true'; catalogEye.dataset.visible = String(visible); catalogEye.setAttribute('aria-pressed', String(visible)); catalogEye.classList.toggle('ui-visibility-toggle--visible', visible); catalogEye.classList.toggle('ui-visibility-toggle--hidden', !visible); const icon = catalogEye.querySelector('i'); if (icon) icon.className = visible ? 'fas fa-eye' : 'fas fa-eye-slash'; const specimen = catalogEye.closest('[data-visibility-specimen]'); if (specimen) { specimen.dataset.visible = String(visible); const label = specimen.querySelector('[data-visibility-state-label]'); if (label) label.textContent = visible ? 'Visible' : 'Dimmed hidden'; } return; }
      const stillness = event.target.closest('[data-motion-stillness]');
      if (stillness) { stillMotionLab(stillness.closest('[data-animation-lab]')); return; }
      const animationPlay = event.target.closest('[data-animation-play]');
      if (animationPlay) { playMotion(animationPlay); return; }
      const monthlyPrevious = event.target.closest('[data-ui-calendar-monthly-prev]'); if (monthlyPrevious) { testMonthlyCalendarState.displayedMonth -= 1; if (testMonthlyCalendarState.displayedMonth < 0) { testMonthlyCalendarState.displayedMonth = 11; testMonthlyCalendarState.displayedYear -= 1; }; renderTestMonthlyCalendar(); return; }
      const monthlyNext = event.target.closest('[data-ui-calendar-monthly-next]'); if (monthlyNext) { testMonthlyCalendarState.displayedMonth += 1; if (testMonthlyCalendarState.displayedMonth > 11) { testMonthlyCalendarState.displayedMonth = 0; testMonthlyCalendarState.displayedYear += 1; }; renderTestMonthlyCalendar(); return; }
      const monthlyDay = event.target.closest('[data-ui-calendar-monthly-day]'); if (monthlyDay) { testMonthlyCalendarState.selected = new Date(testMonthlyCalendarState.displayedYear, testMonthlyCalendarState.displayedMonth, Number(monthlyDay.dataset.uiCalendarMonthlyDay)); renderTestMonthlyCalendar(); return; }
      const lanIpPrevious = event.target.closest('[data-lan-ip-prev]'); if (lanIpPrevious) { testLanIpState.page = Math.max(0, testLanIpState.page - 1); renderTestLanIpCalendar(); return; }
      const lanIpNext = event.target.closest('[data-lan-ip-next]'); if (lanIpNext) { testLanIpState.page = Math.min(Math.ceil((testLanIpState.end - testLanIpState.start + 1) / 32) - 1, testLanIpState.page + 1); renderTestLanIpCalendar(); return; }
      const lanIpOctet = event.target.closest('[data-lan-ip-octet]'); if (lanIpOctet && !lanIpOctet.disabled && (!testLanIpState.catalogStarted || testLanIpState.live)) { testLanIpState.selected = Number(lanIpOctet.dataset.lanIpOctet); renderTestLanIpCalendar(); return; }
      const scopedTab = event.target.closest('[data-tab-id]');
      if (scopedTab) return switchScopedTabs(scopedTab);
      const portalEye = event.target.closest('[data-portal-visibility-toggle]');
      if (portalEye) { event.preventDefault(); event.stopPropagation(); toggleElementVisibility('portals', portalEye.dataset.portalVisibilityToggle, portalEye.dataset.visible !== 'true'); return; }
      const editNote = event.target.closest('[data-edit-note-button]');
      if (editNote) { event.preventDefault(); openNoteModal(editNote); return; }
      const statEye = event.target.closest('[data-stat-visibility-toggle]');
      if (statEye) { event.preventDefault(); event.stopPropagation(); toggleElementVisibility('stats', statEye.dataset.statVisibilityToggle, statEye.dataset.visible !== 'true'); return; }
      const addTab = event.target.closest('[data-add-tab-button]');
      if (addTab) { openAddTabModal(addTab); return; }
      const tabCopy = event.target.closest('[data-tab-copy]'); if (tabCopy) { void copyTabRequest(); return; }
      const removeCartridgeButton = event.target.closest('[data-cartridge-remove]');
      if (removeCartridgeButton) { removeCartridge(removeCartridgeButton.dataset.cartridgeRemove, removeCartridgeButton.closest('[data-tab-lane]')?.dataset.tabLane); return; }
      const addPortal = event.target.closest('[data-add-portal-open]');
      if (addPortal) { openPortalModal(addPortal); return; }
      const deleteConfirm = event.target.closest('[data-portal-delete-confirm]');
      if (deleteConfirm) { void confirmDeletePortal(deleteConfirm); return; }
      const deleteDismiss = dismiss?.closest('dialog#delete-portal');
      if (deleteDismiss) { closeCrownDialog(deleteDismiss); return; }
      const addTabModal = dismiss?.closest(addTabDialogSelector);
      if (addTabModal) { closeAddTabModal(addTabModal); return; }

      const portalModalClose = event.target.closest('[data-portal-modal-close]');
      if (portalModalClose) { closePortalModal(portalModalClose.closest('[data-add-portal-modal], [data-service-status-modal]')); return; }

      const copyStatus = event.target.closest('[data-service-status-copy]');
      if (copyStatus) {
        const dialog = copyStatus.closest('[data-service-status-modal]');
        if (dialog?.open) {
          navigator.clipboard?.writeText(portalStatusReadout(dialog)?.textContent || '')
            .then(() => showCoronatioToast('Status copied to clipboard', 'success'), () => showCoronatioToast('Could not copy status', 'error'));
        }
        return;
      }
      const fileButton = event.target.closest('[data-upload-file-button]');
      if (fileButton) { uploadFileInput()?.click(); return; }
      const health = event.target.closest('[data-health-board-check]');
      if (health) { void checkHealthBoard(health.closest('[data-health-board]')); return; }
      const testFileButton = event.target.closest('[data-test-file-input] .ui-file-input__button'); if (testFileButton) { testFileButton.closest('[data-test-file-input]')?.querySelector('[data-ui-file-input]')?.click(); return; }
      const testBreadcrumb = event.target.closest('[data-test-breadcrumb-path]'); if (testBreadcrumb) { const path = testBreadcrumb.dataset.testBreadcrumbPath; const nav = testBreadcrumb.closest('.breadcrumb-navigation, .ui-breadcrumbs'); nav?.querySelectorAll('[data-test-breadcrumb-path]').forEach(crumb => { const current = crumb.dataset.testBreadcrumbPath === path; crumb.classList.toggle('current', current); crumb.classList.toggle('ui-breadcrumbs__item--current', current); if (current) crumb.setAttribute('aria-current', 'page'); else crumb.removeAttribute('aria-current'); }); const specimen = testBreadcrumb.closest('[data-test-upload-domain-pack]'); const out = specimen?.querySelector('[data-test-domain-path]') || testBreadcrumb.closest('.showcase-item')?.querySelector('[data-breadcrumb-path]'); if (out) out.textContent = path; return; }
      const testDirectory = event.target.closest('[data-test-directory-path]'); if (testDirectory) { const specimen = testDirectory.closest('[data-test-upload-domain-pack]'); specimen?.querySelectorAll('[data-test-directory-path]').forEach(entry => { const selected = entry === testDirectory; entry.classList.toggle('selected', selected); entry.setAttribute('aria-selected', String(selected)); }); const out = specimen?.querySelector('[data-test-domain-path]'); if (out) out.textContent = testDirectory.dataset.testDirectoryPath; return; }
      const reset = event.target.closest('[data-reset-breadcrumbs]'); if (reset) { const item = reset.closest('.showcase-item'); const out = item?.querySelector('[data-breadcrumb-path]'); if (out) out.textContent = '/mnt/nas'; item?.querySelectorAll('[data-test-breadcrumb-path]').forEach(crumb => { const current = crumb.dataset.testBreadcrumbPath === '/mnt/nas'; crumb.classList.toggle('current', current); crumb.classList.toggle('ui-breadcrumbs__item--current', current); if (current) crumb.setAttribute('aria-current', 'page'); else crumb.removeAttribute('aria-current'); }); return; }
      const expand = event.target.closest('[data-test-card-expand]');
      if (expand) { const expanded = expand.closest('.test-card')?.querySelector('.test-card-expanded'); if (expanded) { expanded.hidden = !expanded.hidden; expand.textContent = expanded.hidden ? '+' : '−'; } return; }
      const modalOpen = event.target.closest('[data-ux-modal-open]');
      if (modalOpen) return openUxModalDemo(modalOpen.dataset.uxModalOpen, modalOpen);
      const modalClose = event.target.closest('[data-ux-modal-close]');
      if (modalClose) return closeUxModalDemo();

    });
    document.addEventListener('keydown', event => { const current = event.target.closest?.('[data-lan-ip-octet]'); if (!current || !['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End'].includes(event.key)) return; const buttons = [...current.closest('[data-lan-ip-grid]').querySelectorAll('[data-lan-ip-octet]:not(:disabled)')]; const index = buttons.indexOf(current); if (index < 0) return; const next = event.key === 'Home' ? 0 : event.key === 'End' ? buttons.length - 1 : Math.max(0, Math.min(buttons.length - 1, index + ({ ArrowLeft: -1, ArrowRight: 1, ArrowUp: -8, ArrowDown: 8 }[event.key] || 0))); event.preventDefault(); buttons[next]?.focus(); });
    document.body.addEventListener('mouseenter', event => {
      const toast = event.target.closest?.('[data-coronatio-toast]'); if (!toast || toast.classList.contains('toast-exit')) return;
      const elapsed = Date.now() - Number(toast.dataset.toastStartedAt || Date.now());
      toast.dataset.toastRemaining = String(Math.max(0, Number(toast.dataset.toastRemaining || 3000) - elapsed));
      window.clearTimeout(Number(toast.dataset.toastTimer || 0));
    }, true);
    document.body.addEventListener('mouseleave', event => {
      const toast = event.target.closest?.('[data-coronatio-toast]');
      if (toast && !toast.classList.contains('toast-exit')) startCoronatioToastTimer(toast, Number(toast.dataset.toastRemaining || 0));
    }, true); document.body.addEventListener('animationend', event => {
      const toast = event.target.closest?.('[data-coronatio-toast]');
      if (toast && toast.classList.contains('toast-exit') && event.animationName === 'toast-slide-out') toast.remove();
    });
    const portalForm = addPortalForm(document.querySelector('[data-add-portal-modal]'));
    if (portalForm) {
      portalForm.noValidate = true; // Keep the existing field-level errors, including for invalid addresses.
      portalForm.addEventListener('change', event => {
        if (event.target.matches('input[name="type"]')) {
          const bubble = event.currentTarget.querySelector('details.ui-collapsible--bubble');
          if (bubble) bubble.open = event.target.value !== 'link';
        }
      });
      portalForm.addEventListener('submit', submitPortalForm);
    }
    document.querySelector('[data-cartridge-add-form]')?.addEventListener('submit', submitCartridgeForm); document.querySelector('[data-made-tab-form]')?.addEventListener('submit', submitMadeTabForm);
    document.body.addEventListener('input', event => {
      const slider = event.target.closest('[data-ui-slider]');
      if (slider) { const item = slider.closest('.showcase-item'); const out = item?.querySelector('[data-slider-value]'); if (out) out.textContent = slider.value; const min = Number(slider.min); const max = Number(slider.max); const value = Number(slider.value); const percent = max > min ? ((value - min) / (max - min)) * 100 : 0; const fill = slider.closest('.ui-slider__container')?.querySelector('.ui-slider__fill'); if (fill) fill.style.width = `${Math.max(0, Math.min(100, percent))}%`; if (slider.matches('[data-dhcp-example-boundary]')) { const reservedEnd = value + 1; const poolStart = reservedEnd + 1; const reservedOut = item?.querySelector('[data-dhcp-example-reserved-end]'); const poolOut = item?.querySelector('[data-dhcp-example-pool-start]'); if (reservedOut) reservedOut.textContent = String(reservedEnd); if (poolOut) poolOut.textContent = String(poolStart); } return; }
      const upstreamInput = event.target.closest('[data-upstream-custom-addresses], [data-upstream-provider], [data-upstream-dot], [data-upstream-custom-toggle]'); if (upstreamInput) { const specimen = upstreamInput.closest('[data-test-upstream-resolver]'); if (specimen) { const custom = specimen.querySelector('[data-upstream-custom]'); const toggle = specimen.querySelector('[data-upstream-custom-toggle]'); if (custom && toggle) custom.hidden = !toggle.checked; renderTestUpstreamReadout(specimen); } return; }
      const time = event.target.closest('[data-ui-time-picker]');
      if (time) { const out = document.querySelector('[data-ui-time-output]'); if (out) out.textContent = time.value; }
    });
    document.body.addEventListener('change', event => {
      if (event.target.closest('[data-device-controls] input[type="checkbox"]')) { paintDiskIoDatasets(); return; }
      const box = event.target.closest('.file-input, .ui-file-input');
      if (box && event.target.matches('input[type="file"]')) { const names = Array.from(event.target.files || []).map(file => file.name); const text = names.length ? names.join(', ') : 'No files selected'; const label = box.querySelector('[data-file-input-label]'); if (label) { if ('value' in label) label.value = text; else label.textContent = text; } const item = box.closest('.showcase-item'); const state = item?.querySelector('[data-test-file-state]'); const submit = item?.querySelector('[data-test-file-submit]'); if (state) state.textContent = text; if (submit) submit.disabled = names.length === 0; }
      const domainFile = event.target.closest('[data-test-domain-file]');
      if (domainFile) { const section = domainFile.closest('[data-test-domain-file-section]'); const names = Array.from(domainFile.files || []).map(file => file.name); const readback = section?.querySelector('[data-test-domain-file-name]'); const submit = section?.querySelector('[data-test-domain-submit]'); if (readback) readback.textContent = names.length ? names.join(', ') : 'No files selected'; if (submit) submit.disabled = names.length === 0; }
    }); let uxModalDemoOpener = null;
    const crownDialogOpeners = new WeakMap();
    const crownDialogOwnerClosers = new WeakMap();
    const guestCrownDialogs = new WeakSet();
    let closingAllCoronatioModals = false;
    function openOwnedCrownDialog(dialog, close, opener) {
      if (!(dialog instanceof HTMLDialogElement) || dialog.open) return;
      crownDialogOwnerClosers.set(dialog, close);
      openCrownDialog(dialog, opener);
    }
    function closeRetiringCrownDialog(dialog, fallback = { restoreFocus: false }) {
      crownDialogOwnerClosers.get(dialog)?.({ restoreFocus: false });
      if (dialog.open) closeCrownDialog(dialog, fallback);
    }
    function openCrownDialog(dialog, opener = document.activeElement) {
      if (!(dialog instanceof HTMLDialogElement) || dialog.open) return;
      crownDialogOpeners.set(dialog, opener);
      dialog.showModal();
      document.body.classList.add('crown-dialog-open');
    }
    function closeCrownDialog(dialog, { restoreFocus = true } = {}) {
      if (!(dialog instanceof HTMLDialogElement)) return;
      // Scrub and abort before close() queues the dialog's close event.
      if (dialog.id === 'admin-user-keys') adminClients?.clearAdminUserKeysDialog(dialog);
      if (dialog.open) dialog.close();
      window.CrownModalDismiss?.reset(dialog);
      crownDialogOwnerClosers.delete(dialog);
      guestCrownDialogs.delete(dialog);
      if (!document.querySelector('dialog.crown-dialog:modal')) document.body.classList.remove('crown-dialog-open');
      const opener = crownDialogOpeners.get(dialog); crownDialogOpeners.delete(dialog);
      if (restoreFocus && !closingAllCoronatioModals && opener instanceof HTMLElement && opener.isConnected) opener.focus();
    }
    window.openCrownDialog = openCrownDialog;
    window.closeCrownDialog = closeCrownDialog;

    document.addEventListener('close', event => {
      const dialog = event.target;
      if (!(dialog instanceof HTMLDialogElement) || dialog.open) return;
      if (dialog.matches(addTabDialogSelector)) closeAddTabModal(dialog);
    }, true);

    document.addEventListener('cancel', event => {
      const dialog = event.target;
      if (!(dialog instanceof HTMLDialogElement) || !dialog.matches('.crown-dialog')) return;
      event.preventDefault();
      if (crownDialogOwnerClosers.has(dialog)) dismissCoronatioModal(dialog);
    }, true);
    function openCoronatioModal() {
      const selector = 'dialog.crown-dialog:modal';
      return document.elementFromPoint(0, 0)?.closest(selector) || document.activeElement?.closest(selector);
    }
    function dismissCoronatioModal(modal) {
      modal?.querySelector('[data-modal-dismiss]')?.click();
    }
    function closeAllCoronatioModals() {
      if (closingAllCoronatioModals) return;
      // Dismiss controls also run their ordinary, focus-restoring close handlers.
      closingAllCoronatioModals = true;
      try {
        for (const dialog of [...document.querySelectorAll('dialog[open]')].reverse()) {
          if (dialog.matches('.crown-dialog')) closeRetiringCrownDialog(dialog);
          else {
            dismissCoronatioModal(dialog);
            if (dialog.open) dialog.close();
          }
        }
        if (!document.querySelector('dialog.crown-dialog:modal')) document.body.classList.remove('crown-dialog-open');
      } finally {
        modalPointerPress = null;
        closingAllCoronatioModals = false;
      }
    }
    function modalBackdropHit(event, modal) {
      if (event.target !== modal) return false;
      const rect = modal.getBoundingClientRect();
      return event.clientX < rect.left || event.clientX > rect.right || event.clientY < rect.top || event.clientY > rect.bottom;
    }
    let modalPointerPress = null;
    function modalForPointer(event) {
      const dialog = event.target;
      return dialog instanceof HTMLDialogElement && dialog.matches('.crown-dialog:modal') ? dialog : null;
    }
    document.addEventListener('pointerdown', event => {
      const modal = modalForPointer(event);
      modalPointerPress = event.isPrimary && event.button === 0 && modalBackdropHit(event, modal) ? { modal, pointerId: event.pointerId } : null;
    }, true);
    document.addEventListener('pointercancel', () => { modalPointerPress = null; }, true);
    document.addEventListener('pointerup', event => {
      const press = modalPointerPress; modalPointerPress = null;
      const modal = modalForPointer(event);
      if (press && event.isPrimary && event.button === 0 && press.pointerId === event.pointerId && press.modal === modal && modalBackdropHit(event, modal) && !window.CrownModalDismiss?.hasTypedText(modal)) dismissCoronatioModal(modal);
    }, true);
    document.addEventListener('keydown', event => {
      const target = event.target instanceof Element ? event.target : null;
      const modal = target?.closest('dialog.crown-dialog:modal') || openCoronatioModal();
      if (!modal) return;
      if (event.key === 'Escape') {
        // Let the browser deliver cancel to the top-layer owner, not a DOM-order guess.
        if (crownDialogOwnerClosers.has(modal)) return;
        event.preventDefault(); dismissCoronatioModal(modal);
        return;
      }
    });
    function openUxModalDemo(kind, opener) {
      const backdrop = document.querySelector('[data-ux-modal-demo-backdrop]');
      const win = document.querySelector('[data-ux-modal-demo-window]');
      const title = document.querySelector('[data-ux-modal-demo-title]');
      const body = document.querySelector('[data-ux-modal-demo-body]');
      if (!backdrop || !win || !title || !body) return;
      const specimen = {
        small: { size: 'small', title: 'Small confirmation', body: 'A compact confirmation or short choice.' },
        medium: { size: 'medium', title: 'Medium dialog', body: 'Regular dialog body for settings, details, and ordinary decisions.' },
        fullscreen: { size: 'fullscreen', title: 'Fullscreen workflow', body: 'Full-screen workflow surface for focused multi-step work.' },
        inspect: { size: 'medium', title: 'Data Generator inspection', body: 'Service inspection opens as a modal result.' },
        run: { size: 'medium', title: 'Run Health Monitor', body: 'Run confirmation opens as a modal result.' }
      }[kind] || { size: 'medium', title: 'Medium dialog', body: 'Regular dialog body.' };
      uxModalDemoOpener = opener instanceof HTMLElement ? opener : document.activeElement;
      win.classList.remove('small', 'medium', 'fullscreen');
      win.classList.add(specimen.size);
      title.textContent = specimen.title;
      body.textContent = specimen.body;
      backdrop.classList.add('open');
      backdrop.setAttribute('aria-hidden', 'false');
      document.body.classList.add('modal-open');
      requestAnimationFrame(() => win.querySelector('[data-ux-modal-close]')?.focus());
    }
    function closeUxModalDemo() {
      const backdrop = document.querySelector('[data-ux-modal-demo-backdrop]');
      if (!backdrop) return;
      backdrop.classList.remove('open');
      backdrop.setAttribute('aria-hidden', 'true');
      document.body.classList.remove('modal-open');
      const opener = uxModalDemoOpener; uxModalDemoOpener = null;
      if (!closingAllCoronatioModals && opener instanceof HTMLElement && document.contains(opener)) opener.focus();
    }
    // modal open/close/backdrop clicks handled by the delegated body click listener above (survives HTMX swaps)
    function dismissCoronatioToast(toast) {
      if (!toast || toast.classList.contains('toast-exit')) return;
      window.clearTimeout(Number(toast.dataset.toastTimer || 0));
      toast.classList.add('toast-exit');
    }
    function startCoronatioToastTimer(toast, duration) {
      window.clearTimeout(Number(toast.dataset.toastTimer || 0));
      if (toast.hasAttribute('data-toast-persistent')) return;
      toast.dataset.toastRemaining = String(duration);
      toast.dataset.toastStartedAt = String(Date.now());
      toast.dataset.toastTimer = String(window.setTimeout(() => dismissCoronatioToast(toast), duration));
    }
    // Fragment requests use data-coronatio-toast-request textContent, data-toast-kind,
    // and optional data-toast-timeout-ms inside data-coronatio-toast-stack; chrome stays crown-owned.
    function showCoronatioToast(message, variant = 'info', timeout = 3000) {
      const stack = document.querySelector('[data-coronatio-toast-stack]');
      if (!stack || !message) return;
      const allowed = ['info', 'success', 'warning', 'error'];
      const resolvedVariant = allowed.includes(variant) ? variant : 'info';
      const duration = Number.isInteger(timeout) && timeout >= 1 && timeout <= 2147483647 ? timeout : 3000;
      const persistent = timeout === null;
      const rawMessage = String(message);
      const existing = [...stack.querySelectorAll('[data-coronatio-toast]')].find(toast =>
        !toast.classList.contains('toast-exit') && toast.dataset.toastMessage === rawMessage && toast.dataset.toastVariant === resolvedVariant);
      if (existing) {
        const count = Number(existing.dataset.toastCount || 1) + 1;
        existing.dataset.toastCount = String(count);
        const text = existing.querySelector('.toast-message');
        let extension = text.querySelector('.toast-extension-count');
        if (!extension) {
          extension = document.createElement('span');
          extension.className = 'toast-extension-count';
          text.prepend(extension);
        }
        extension.textContent = `(×${count}) `;
        if (persistent) existing.dataset.toastPersistent = '';
        if (existing.matches(':hover')) {
          window.clearTimeout(Number(existing.dataset.toastTimer || 0));
          delete existing.dataset.toastTimer;
          existing.dataset.toastRemaining = String(duration);
        } else {
          startCoronatioToastTimer(existing, duration);
        }
        return;
      }
      const toast = document.querySelector(`template[data-coronatio-toast-template="${resolvedVariant}"]`)?.content.firstElementChild?.cloneNode(true);
      if (!toast) return;
      toast.dataset.toastMessage = rawMessage;
      toast.dataset.toastVariant = resolvedVariant;
      if (persistent) toast.dataset.toastPersistent = '';
      toast.querySelector('.toast-message').textContent = rawMessage;
      stack.appendChild(toast); startCoronatioToastTimer(toast, duration);
    }
    document.body.addEventListener('htmx:afterSettle', event => {
      document.querySelectorAll('[data-coronatio-toast-stack] [data-coronatio-toast-request]').forEach(request => {
        const message = request.textContent;
        const variant = request.getAttribute('data-toast-kind');
        const timeout = Number(request.getAttribute('data-toast-timeout-ms'));
        request.remove();
        showCoronatioToast(message, variant, timeout);
      });
    });
    function toggleLoadingSpinnerDemo(loadingToggle) {
      const specimen = loadingToggle.closest('[data-loading-spinner-catalog]'); const frame = specimen?.querySelector('[data-loading-spinner-frame]'); const result = specimen?.querySelector('[data-loading-spinner-result]'); if (!frame || !result) return;
      const loading = frame.dataset.loadingSpinnerState !== 'loaded'; frame.dataset.loadingSpinnerState = loading ? 'loaded' : 'loading'; loadingToggle.setAttribute('aria-pressed', String(!loading)); loadingToggle.textContent = loading ? 'Show loading state' : 'Show loaded state'; result.textContent = loading ? 'Loaded state active' : 'Loading state active'; frame.innerHTML = loading ? '<p><strong>Network data ready</strong></p>' : '<div class="network-loading"><div class="loading-spinner medium" role="progressbar" aria-label="Loading network data"></div><p>Loading network data...</p></div>';
    }
    function hydrateThemeTruth() {
      const target = document.querySelector('[data-theme-token-readout]');
      if (!target) return;
      const computed = getComputedStyle(document.documentElement);
      const tokens = [
        ['--primary', 'dark.json primary #323840'],
        ['--primaryHover', 'dark.json primaryHover #6B7280'],
        ['--success', 'dark.json success #10B981'],
        ['--status-up', 'dark.json statusUp #10B981'],
        ['--accent', 'dark.json accent #A78BFA'],
        ['--theme-control-height', 'theme sizing token'],
        ['--theme-font-family', 'theme font token']
      ];
      target.innerHTML = tokens.map(([token, source]) => `<tr><td>${token}</td><td>${computed.getPropertyValue(token).trim()}</td><td>${source}</td></tr>`).join('');
    }
    function hydrateThemeTokenLab() {
      const root = document.documentElement;
      document.querySelectorAll('[data-theme-token-slider]').forEach(slider => {
        const themeProperty = slider.dataset.themeTokenSlider;
        const row = slider.closest('[data-theme-token-control]');
        const unit = row?.dataset.themeTokenUnit || '';
        const output = document.querySelector(`[data-theme-token-output="${themeProperty}"]`);
        const apply = () => {
          const value = `${slider.value}${unit}`;
          root.style.setProperty(themeProperty, value);
          if (output) output.textContent = value;
          row?.setAttribute('data-theme-token-current', value);
        };
        slider.addEventListener('input', apply);
        apply();
      });
    }
    factories.installKit();
    hydrateFavoriteManifest(); hydrateThemeTruth(); hydrateThemeTokenLab();
    hydrateUptime();
    setInterval(tickUptime, 1000);
    return true;
  };
  if (document.querySelector('[data-product="Coronatio"]')) window.initializeCoronatioFace();
})();
