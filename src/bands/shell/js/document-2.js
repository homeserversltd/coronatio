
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
