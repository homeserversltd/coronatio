document.currentScript.coronatioFactories.powerMeter = function ({
  infoBody, isAdmin, isInfoModalOpen, modalGeneration, modalResponseIsCurrent,
  readSignal, routeReadWasRefused, unavailableReadData,
  showCoronatioToast = window.showCoronatioToast,
}) {
    const modalKind = 'power-meter';
    const topicId = 'power.status';
    const unavailableSignal = 'power-usage-unavailable';
    const currentModal = () => infoBody.querySelector('[data-modal-kind-body="power-meter"]');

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
      if (isInfoModalOpen() && currentModal()) renderPowerModal();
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
    function renderPowerModal() {
      const modal = currentModal();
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
      const next = isAdmin() ? view : 'overview';
      const active = sections.find(section => section.dataset.powerView === next) || sections[0];
      sections.forEach(section => { section.hidden = section !== active; });
      if (next === 'overview') {
        cancelPowerCalibrationEditing();
        syncPowerCalibrationControls(modal, powerState.calibrationFactor);
        setPowerCalibrationStatus(modal, '');
      }
      return active;
    }
    function powerModalIsCurrent(generation, modal, expectedAdmin = isAdmin()) {
      return isAdmin() === expectedAdmin && modalResponseIsCurrent(generation, modal, expectedAdmin) && modal.dataset.modalKindBody === modalKind;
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
        reset.disabled = !isAdmin() || !defaultLabel || powerResetPending;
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
      if (save) save.disabled = !isAdmin() || powerResetPending || powerState.previewInvalid;
    }
    function wirePowerCalibrationControls(generation, modal) {
      if (!isAdmin() || !modal) return;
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
        if (!validPowerFactor(requested) || requested < 0.1 || requested > 10.0) {
          setPowerCalibrationStatus(modal, powerFactorInvalidMessage(), 'invalid');
          showCoronatioToast('Enter a valid calibration factor.', 'error');
          return;
        }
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
    async function loadPowerUsage(generation, modal, expectedAdmin = isAdmin()) {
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
          showCoronatioToast('Calibration could not be saved.', 'error');
          return;
        }
        if (typeof receipt?.factor !== 'number' || !Number.isFinite(receipt.factor)) {
          const refusal = 'power-calibration-readback-unavailable';
          powerState.calibrationSignal = refusal;
          setPowerCalibrationStatus(modal, 'Calibration not confirmed: ' + refusal, 'error');
          showCoronatioToast('Calibration could not be confirmed.', 'error');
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
        showCoronatioToast(matches ? 'Calibration saved.' : 'Calibration readback did not match.', matches ? 'success' : 'error');
        hydratePowerIndicator();
        renderPowerModal();
      } catch (error) {
        if (!isCurrent()) return;
        const refusal = error?.name === 'AbortError' ? 'power-calibration-request-cancelled' : 'power-calibration-write-failed';
        setPowerCalibrationStatus(modal, 'Calibration not confirmed: ' + refusal, 'error');
        if (error?.name !== 'AbortError') showCoronatioToast('Calibration could not be saved.', 'error');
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
          if (isCurrent()) {
            setPowerCalibrationStatus(modal, 'Reset not confirmed: ' + String(refusal), 'error');
            showCoronatioToast('Calibration could not be reset.', 'error');
          }
          return;
        }
        updatePowerCalibrationMeta(receipt);
        powerState.calibrationFactor = actual;
        powerState.calibrationReadbackConfirmed = true;
        powerState.calibrationSignal = '';
        if (isCurrent()) {
          setPowerCalibrationStatus(modal, `Reset to processor default ×${actual.toFixed(2)}.`, 'saved');
          showCoronatioToast('Calibration reset.', 'success');
        }
      } catch (_) {
        if (isCurrent()) {
          setPowerCalibrationStatus(modal, 'Reset not confirmed: power-calibration-reset-failed', 'error');
          showCoronatioToast('Calibration could not be reset.', 'error');
        }
      } finally {
        powerResetPending = false;
        if (isCurrent()) {
          syncPowerCalibrationControls(modal);
          syncPowerCalibrationMeta(modal);
        } else if (isAdmin() && isInfoModalOpen()) {
          // A reopened power modal did not start a read during the reset.
          const reopened = currentModal();
          if (reopened) {
            syncPowerCalibrationControls(reopened);
            void loadPowerCalibration(modalGeneration(), reopened);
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

    function beforeModalReplace() {
      if (currentModal()) cancelPowerCalibrationEditing();
    }
    function onAdminLoss() {
      const modal = currentModal();
      if (modal) setPowerModalView(modal);
      else cancelPowerCalibrationEditing();
    }
    function onModalOpen(kind) {
      if (kind !== modalKind) return;
      const generation = modalGeneration();
      const modal = currentModal();
      setPowerModalView(modal);
      wirePowerCalibrationControls(generation, modal);
      void loadPowerUsage(generation, modal, isAdmin());
      if (isAdmin()) void loadPowerCalibration(generation, modal);
      renderPowerModal();
    }
    function onModalClose() {
      const modal = currentModal();
      if (modal) setPowerModalView(modal);
    }
    function onCoreTopic(snapshot, snapshotData, firstMissingSignal) {
      setPowerUsage(snapshot ? snapshotData : unavailablePowerUsage(snapshotData, unavailableSignal, firstMissingSignal));
    }

    infoBody.addEventListener('click', event => {
      if (!isAdmin() || !isInfoModalOpen() || !(event.target instanceof Element)) return;
      const button = event.target.closest('[data-power-open-view], [data-power-back]');
      const modal = button?.closest('[data-modal-kind-body="power-meter"]');
      const from = button?.closest('[data-power-view]');
      if (!modal || !from || from.hidden) return;
      const back = button.hasAttribute('data-power-back');
      const active = setPowerModalView(modal, back ? 'overview' : button.dataset.powerOpenView);
      active?.querySelector(back ? '[data-power-open-view="settings"]' : '[data-power-back]')?.focus();
    });

    return { modalKind, topicId, unavailableSignal, beforeModalReplace, onAdminLoss, onModalOpen, onModalClose, onCoreTopic };
};
