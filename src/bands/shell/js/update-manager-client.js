document.currentScript.coronatioFactories.updateManager = function ({
  closeCrownDialog, headerState, openCrownDialog, showCoronatioToast, switchScopedTabs,
}) {
    const updateManagerSessions = new WeakMap();

    function systemUpdateManager(opener) {
      if (!headerState.isAdmin) return;
      const modal = opener.closest('[data-pane-panel]')?.querySelector('dialog[data-manager-modal="updates"]');
      if (!(modal instanceof HTMLDialogElement) || modal.open) return;
      updateManagerSessions.get(modal)?.();
      const lifetime = new AbortController();
      const {signal} = lifetime;
      const scheduleDialog = modal.parentElement?.querySelector('#update-schedule-modal');
      const modeDialog = modal.parentElement?.querySelector('[data-update-mode-delta-dialog]');
      const guideWrap = modeDialog?.querySelector('[data-update-mode-guide-wrap]');
      const guideLink = modeDialog?.querySelector('[data-update-mode-guide-link]');
      let modeOpening = 0;
      let confirmedCalendar = '', scheduleSaving = false;
      const active = () => !signal.aborted && modal.open && modal.isConnected && headerState.isAdmin;
      function resetModeGuide() {
        ++modeOpening;
        if (guideWrap) guideWrap.hidden = true;
        if (guideLink) guideLink.setAttribute('href', '#');
      }
      async function openModeDialog(opener) {
        if (!active() || !(modeDialog instanceof HTMLDialogElement) || modeDialog.open) return;
        resetModeGuide();
        const opening = modeOpening;
        openCrownDialog(modeDialog, opener);
        try {
          const response = await fetch('/api/update/mode-guide', {cache:'no-store', signal});
          const data = await response.json();
          if (!response.ok || !active() || !modeDialog.open || opening !== modeOpening) return;
          const url = data?.url;
          if (guideWrap && guideLink && typeof url === 'string' && url &&
              (url.startsWith('/') || url.startsWith('http://') || url.startsWith('https://'))) {
            guideLink.setAttribute('href', url);
            guideWrap.hidden = false;
          }
        } catch (_) { /* The comparison remains usable without a guide. */ }
      }
      modeDialog?.addEventListener('click', event => {
        if (event.target instanceof Element && event.target.closest('[data-modal-dismiss]')) {
          resetModeGuide();
          closeCrownDialog(modeDialog);
        }
      }, {signal});
      modeDialog?.addEventListener('close', () => {
        if (modeDialog.open) return;
        resetModeGuide();
        closeCrownDialog(modeDialog);
      }, {signal});
      const tabs = new Map(Array.from(modal.querySelectorAll('[data-tab-id]'), tab => [tab.dataset.tabId, tab]));
      const panels = new Map(Array.from(modal.querySelectorAll('[data-tab-panel]'), panel => [panel.dataset.tabPanel, panel.querySelector('[data-update-content]')]));
      // Keep the sub-tab key free of spaces for the kit's IDs and ARIA references.
      const configReviewsView = 'Config reviews'.toLowerCase().replace(' ', '-');
      const diffDisclosure = 'details.ui-update-card__diff-disclosure';
      const waitingCards = () => Array.from(content.querySelectorAll('[data-update-id][data-state="waiting"]'));
      function reviewScrollport(button) {
        let scrollport;
        for (let node = button.parentElement; node && node !== modal.parentElement; node = node.parentElement) {
          if (!/^(auto|scroll)$/.test(getComputedStyle(node).overflowY)) continue;
          if (node.scrollHeight > node.clientHeight) return node;
          // A short list can still need the dialog's scrollport after a removal.
          scrollport ??= node;
        }
        return scrollport;
      }
      function anchorReviewButton(button, frame, {top, bottom}) {
        const scrollport = reviewScrollport(button);
        const scrollTop = scrollport?.scrollTop ?? window.scrollY;
        // Make just enough room when the desired anchor lies past a scroll limit.
        const before = Math.ceil(top - button.getBoundingClientRect().top - scrollTop);
        if (before > 0) frame.style.paddingTop = `${before}px`;
        const trailingGap = button.getBoundingClientRect().top - top - frame.getBoundingClientRect().bottom;
        const after = Math.ceil(bottom + trailingGap);
        if (after > 0) frame.style.paddingBottom = `${after}px`;
        const scrollRoot = scrollport ?? document.scrollingElement;
        const delta = () => button.getBoundingClientRect().top - top;
        if (scrollRoot && scrollRoot.scrollTop + delta() > scrollRoot.scrollHeight - scrollRoot.clientHeight + 0.5) {
          // An auto-height dialog may grow instead of scrolling; allow for the full viewport.
          frame.style.paddingBottom = `${Math.max(0, Math.ceil(window.innerHeight + trailingGap))}px`;
        }
        if (scrollport) scrollport.scrollTo({top: scrollport.scrollTop + delta(), behavior: 'instant'});
        else window.scrollBy({top: delta(), behavior: 'instant'});
      }
      const specimen = selector => modal.querySelector(selector).content.firstElementChild;
      const cloneTemplate = selector => specimen(selector).cloneNode(true);
      const switchSpecimen = disabled => specimen(`template[data-update-schedule-template="${disabled ? 'disabled' : 'enabled'}"]`);
      const textElement = (tag, text) => {
        const element = document.createElement(tag);
        element.textContent = text ?? '';
        return element;
      };
      const localTime = value => { const date = new Date(value); return value && !Number.isNaN(date.valueOf()) ? date.toLocaleString() : ''; };
      function formatFailureCopyText(finishedAt, failure) {
        return [
          finishedAt && `Finished at: ${finishedAt}`,
          `Module: ${failure.module ?? ''}`,
          failure.summary && `Summary: ${failure.summary}`,
          failure.detail && `Detail: ${failure.detail}`,
          `Signal: ${failure.signal ?? ''}`
        ].filter(Boolean).join('\n');
      }
      function failureEntry(finishedAt, failure, overview = false) {
        const entry = cloneTemplate('template[data-update-history-failure-template]');
        entry.querySelector('[data-update-history-module]').textContent = `${failure.module ?? ''}${overview ? ':' : ''}`;
        entry.querySelector('[data-update-history-summary]').textContent = failure.summary || failure.signal || '';
        entry.querySelector('[data-update-history-detail]').textContent = failure.detail || '';
        entry.querySelector('[data-update-history-signal]').textContent = failure.signal || '';
        entry.querySelector('[data-update-history-details]').hidden = !(failure.summary || failure.detail);
        entry.querySelector('[data-copy-failure]').dataset.copyFailure = formatFailureCopyText(finishedAt, failure);
        return entry;
      }
      const read = async (path, {onOffline, ...options} = {}) => {
        let response;
        try { response = await fetch('/api/caduceus/' + path, {cache:'no-store', ...options, signal}); }
        catch (_) { if (active()) onOffline?.(); return null; }
        try {
          const result = await response.json();
          return response.ok && result?.ok && result?.readback?.ok ? result.readback.body : null;
        } catch (_) { return null; }
      };
      const list = (value, key) => Array.isArray(value) ? value : Array.isArray(value?.[key]) ? value[key] : [];
      const recent = history => list(history, 'runs').slice().sort((a,b) => String(b.finished_at || '').localeCompare(String(a.finished_at || ''))).slice(0, 10);
      const runFailed = run => run?.ok === false || [run?.outcome, run?.status].some(value => typeof value === 'string' && value.toLowerCase() === 'failed');
      const post = async (path, body, success) => {
        try {
          const options = {method:'POST', cache:'no-store', signal};
          if (body !== undefined) { options.headers = {'Content-Type':'application/json'}; options.body = JSON.stringify(body); }
          const response = await fetch('/api/caduceus/' + path, options);
          const result = await response.json().catch(() => ({}));
          if (!active()) return false;
          if (result?.readback?.status === 404 || response.status === 404) showCoronatioToast(path === 'update/service/toggle' ? 'Automatic updates unavailable.' : path === 'update/now' ? 'Updates unavailable.' : 'This action is unavailable.', 'error');
          else if (response.ok && result?.accepted === true) {
            showCoronatioToast(success, 'success');
            return true;
          }
          else if (result?.readback?.status === 409 && path === 'update/now') showCoronatioToast('Update is already running.', 'warning');
          else showCoronatioToast('This action could not be completed.', 'error');
        } catch (_) { if (active()) showCoronatioToast('This action could not be completed.', 'error'); }
        return false;
      };
      let view, content, generation = 0, flight = null, resultLine = '';
      let historyModule = '';
      let breakerPending = false;
      const currentView = current => generation === current && active();
      const currentFlight = run => flight === run && active();
      const idsFrom = history => Array.isArray(history?.runs) ? new Set(history.runs.map(row => row?.run_id).filter(id => id != null)) : null;
      function paintUpdate() {
        if (view !== 'Overview' || !active()) return;
        const actions = content.querySelector('[data-update-overview-actions]');
        const skin = flight ? 'busy' : 'ready';
        if (actions && actions.dataset.updateOverviewActions !== skin) {
          actions.replaceChildren(cloneTemplate(`template[data-update-overview-actions-template="${skin}"]`));
          actions.dataset.updateOverviewActions = skin;
        }
        const box = content.querySelector('[data-update-progress]');
        if (!box) return;
        if (flight && flight.phase !== 'asking') {
          const seconds = Math.floor((performance.now() - flight.started) / 1000);
          const clock = `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
          const message = flight.phase === 'restarting' ? 'The website is restarting and will come back by itself.' : flight.busy ? 'An update was already running.' : 'An update is running.';
          const state = flight.phase === 'restarting' ? 'restarting' : flight.busy ? 'busy' : 'running';
          if (box.dataset.updateState !== state) {
            box.dataset.updateState = state;
            box.replaceChildren(cloneTemplate('template[data-update-progress-template]'));
            box.querySelector('[data-update-progress-message]').textContent = message;
          }
          box.querySelector('[data-update-clock]').textContent = clock;
        } else {
          delete box.dataset.updateState;
          if (flight || !resultLine) box.replaceChildren();
          else box.replaceChildren(textElement('p', resultLine));
        }
      }
      function retireFlight(run) {
        if (flight !== run) return;
        flight = null;
        window.clearInterval(run.clock);
        window.clearTimeout(run.timer);
        run.cancelHealth?.();
      }
      function retire() {
        resetModeGuide();
        if (modeDialog instanceof HTMLDialogElement && modeDialog.open) closeCrownDialog(modeDialog, {restoreFocus:false});
        lifetime.abort();
        updateManagerSessions.delete(modal);
        if (scheduleDialog instanceof HTMLDialogElement && scheduleDialog.open) scheduleDialog.close();
        if (flight) retireFlight(flight);
        content?.replaceChildren();
      }
      function close(restoreFocus) {
        retire();
        closeCrownDialog(modal, {restoreFocus});
      }
      async function healthIdentity(probeSignal = signal) {
        try {
          const response = await fetch('/health', {cache:'no-store', signal:probeSignal});
          const data = await response.json();
          return response.ok && data?.ok === true && typeof data.source_sha === 'string' && typeof data.build_sha === 'string' ? [data.source_sha, data.build_sha] : null;
        } catch (_) { return null; }
      }
      function waitForUpdateHealth(run) {
        return new Promise(resolve => {
          const expires = performance.now() + 90000;
          let poll, probe;
          const finish = identity => {
            window.clearTimeout(run.timer);
            window.clearInterval(poll);
            window.clearTimeout(deadline);
            probe?.abort();
            run.cancelHealth = null;
            resolve(identity);
          };
          const deadline = window.setTimeout(() => finish(null), 90000);
          run.cancelHealth = () => finish(null);
          async function check() {
            if (!currentFlight(run) || performance.now() >= expires) return finish(null);
            probe?.abort();
            const attempt = new AbortController();
            probe = attempt;
            const identity = await healthIdentity(attempt.signal);
            if (identity && !attempt.signal.aborted && currentFlight(run) && performance.now() < expires) finish(identity);
          }
          // Preserve the restart grace period and bind every retry to this flight.
          run.timer = window.setTimeout(() => {
            poll = window.setInterval(check, 1000);
            void check();
          }, 5000);
        });
      }
      function settleUpdate(run, message, variant) {
        if (!currentFlight(run)) return;
        retireFlight(run);
        resultLine = message;
        paintUpdate();
        showCoronatioToast(message, variant);
        void render();
      }
      async function watchUpdate(run) {
        if (!currentFlight(run)) return;
        if (performance.now() - run.started >= 30 * 60 * 1000) {
          settleUpdate(run, 'No result has come yet. History will show it.', 'warning');
          return;
        }
        let offline = false;
        const history = await read('update/history', {onOffline: () => { offline = true; }});
        if (!currentFlight(run)) return;
        if (offline) {
          run.phase = 'restarting';
          paintUpdate();
          const identity = await waitForUpdateHealth(run);
          if (!currentFlight(run)) return;
          if (!identity) { settleUpdate(run, 'The website did not come back within 90 seconds.', 'error'); return; }
          if (run.identity && (run.identity[0] !== identity[0] || run.identity[1] !== identity[1])) { window.location.reload(); return; }
          run.phase = 'running';
          paintUpdate();
        } else {
          if (!run.identity) {
            run.identity = await healthIdentity();
            if (!currentFlight(run)) return;
          }
          const found = list(history, 'runs').find(row => row?.run_id != null && !run.ids.has(row.run_id) && (row.outcome === 'ok' || row.outcome === 'failed'));
          if (found) {
            const message = found.outcome === 'ok' ? `Update finished.${typeof found.updated_count === 'number' ? ` ${found.updated_count} updated.` : ''}` : 'Update failed. See History for details.';
            settleUpdate(run, message, found.outcome === 'ok' ? 'success' : 'error');
            return;
          }
        }
        if (currentFlight(run)) run.timer = window.setTimeout(() => void watchUpdate(run), 3000);
      }
      async function startUpdate() {
        if (flight) return;
        const run = {started:performance.now(), phase:'asking', busy:false, ids:null, identity:null, clock:null, timer:null, cancelHealth:null};
        flight = run;
        resultLine = '';
        paintUpdate();
        run.clock = window.setInterval(() => { if (currentFlight(run)) paintUpdate(); else retireFlight(run); }, 1000);
        const identityRead = healthIdentity();
        const baseline = idsFrom(await read('update/history'));
        run.identity = await identityRead;
        if (!currentFlight(run)) return;
        if (!baseline) { settleUpdate(run, 'Update history is not available. Try again later.', 'error'); return; }
        run.ids = baseline;
        try {
          const response = await fetch('/api/caduceus/update/now', {method:'POST', cache:'no-store', signal});
          const answer = await response.json().catch(() => ({}));
          if (!currentFlight(run)) return;
          const status = answer?.readback?.status;
          const state = answer?.readback?.body?.state;
          if (status === 404 || response.status === 404) { settleUpdate(run, 'Updates unavailable.', 'error'); return; }
          if (state === 'busy' || status === 409) run.busy = true;
          else if (!response.ok || !(state === 'started' || state === 'unknown' || (state == null && answer?.accepted))) {
            settleUpdate(run, 'This action could not be completed.', 'error'); return;
          }
          run.phase = 'running';
          paintUpdate();
          run.timer = window.setTimeout(() => void watchUpdate(run), 3000);
        } catch (_) { settleUpdate(run, 'The website did not answer. The update may not have started.', 'warning'); }
      }
      function paintSwitch(input, checked, disabled) {
        input.checked = checked;
        input.disabled = disabled;
        // Use the kit's corresponding label skin, including for pending mutations.
        input.closest('label').className = switchSpecimen(disabled).className;
      }
      function paintModules(modules, modeState) {
        const breaker = cloneTemplate('template[data-update-safe-breaker-template]');
        const bubbleTemplate = specimen('template[data-update-module-bubble-template]');
        const other = cloneTemplate('template[data-update-other-modules-template]');
        const safeModules = modeState?.safe_modules;
        const safeKnown = Array.isArray(safeModules) && safeModules.every(id => typeof id === 'string');
        const safeSet = new Set(safeKnown ? safeModules : []);
        const safeOn = safeSet.has('harmonia');
        breaker.dataset.safeMode = !safeKnown ? 'unknown' : safeOn ? 'on' : 'off';
        const safeSwitch = breaker.querySelector('[data-update-safe-breaker]');
        paintSwitch(safeSwitch, safeOn, !safeKnown || breakerPending);
        safeSwitch.setAttribute('aria-describedby', 'update-safe-breaker-summary');
        const info = breaker.querySelector('[data-update-mode-delta-open]');
        info?.setAttribute('aria-label', 'Compare Safe mode and Developer mode');
        info?.addEventListener('click', () => void openModeDialog(info), {signal});
        const summary = !safeKnown ? 'Safe mode status unavailable.' : safeOn
          ? 'Holding core appliance updates to verified releases with automatic rollback.'
          : 'Taking newest module releases right away with no automatic rollback.';
        const summaryNode = breaker.querySelector(':scope > p');
        summaryNode.id = 'update-safe-breaker-summary';
        summaryNode.textContent = window.CrownExplainLint?.('line', summary) ? '' : summary;

        // Both module builders end with their bubble grid and expose no grid seat.
        const coreGrid = breaker.lastElementChild;
        const otherGrid = other.lastElementChild;
        for (const module of list(modules, 'modules')) {
          if (typeof module?.id !== 'string' || !module.id) continue;
          const isCore = typeof module.in_syzygy === 'boolean' ? module.in_syzygy : safeSet.has(module.id);
          const bubble = bubbleTemplate.cloneNode(true);
          const title = module.title || module.id.replace(/[-_]+/g, ' ');
          bubble.querySelector('.ui-update-module-bubble__title').textContent = title;
          const repo = bubble.querySelector('.ui-update-module-bubble__repo');
          if (repo) repo.textContent = (typeof module.repo === 'string' && module.repo.trim()) || module.id;
          bubble.setAttribute('aria-label', title);
          const detail = bubble.querySelector(':scope > p');
          if (module.summary) detail.textContent = module.summary;
          else detail.remove();
          const enabled = bubble.querySelector('[data-update-module]');
          enabled.dataset.updateModule = module.id;
          const safeLocked = safeOn && isCore && module.enabled === true;
          paintSwitch(enabled, module.enabled === true, typeof module.enabled !== 'boolean' || safeLocked);
          enabled.setAttribute('aria-label', safeLocked ? `Enabled: ${title} (locked by Safe mode)` : `Enabled: ${title}`);
          const grid = isCore ? coreGrid : otherGrid;
          grid.append(bubble);
        }
        const hasCore = coreGrid.childElementCount > 0;
        if (!hasCore) coreGrid.remove();
        content.replaceChildren(breaker);
        if (otherGrid.childElementCount) content.append(other);
        else if (!hasCore) content.append(textElement('p', 'No modules available.'));
      }
      function historyList(selector) {
        const list = cloneTemplate(selector);
        const specimen = list.firstElementChild;
        specimen.remove();
        return [list, specimen];
      }
      function paintHistoryHead(row, tone, time) {
        row.dataset.tone = tone;
        row.querySelector('[data-update-history-time]').textContent = time;
        row.querySelector('[data-update-history-badges]').prepend(cloneTemplate(`template[data-update-history-pill-template="${tone}"]`));
      }
      function formatDuration(ms) {
        if (!Number.isFinite(ms) || ms < 0) return 'Duration unavailable';
        if (ms < 1000) return 'under a second';
        const seconds = Math.floor(ms / 1000);
        if (seconds < 60) return `${seconds} s`;
        return `${Math.floor(seconds / 60)} min ${seconds % 60} s`;
      }
      function paintHistory(runs, history, modules) {
        const moduleIds = new Set(list(modules, 'modules').map(row => row?.id).filter(id => typeof id === 'string' && id));
        for (const run of list(history, 'runs')) {
          for (const id of Array.isArray(run.updated) ? run.updated : []) {
            if (typeof id === 'string' && id) moduleIds.add(id);
          }
          for (const failure of Array.isArray(run.failures) ? run.failures : []) {
            if (typeof failure?.module === 'string' && failure.module) moduleIds.add(failure.module);
          }
        }
        if (historyModule) moduleIds.add(historyModule);
        content.replaceChildren(cloneTemplate('template[data-update-history-filter-template]'));
        const select = content.querySelector('[data-update-history-module]');
        for (const id of [...moduleIds].sort()) {
          const option = textElement('option', id);
          option.value = id;
          select.append(option);
        }
        select.value = historyModule;
        if (historyModule) runs = runs.filter(run =>
          (Array.isArray(run.updated) && run.updated.includes(historyModule)) ||
          (Array.isArray(run.failures) && run.failures.some(failure => failure?.module === historyModule))
        );
        runs = runs.slice(0, 10);
        if (!runs.length) {
          content.append(textElement('p', history === null ? 'No update history available.' : historyModule ? 'No updates found for this module.' : 'No updates recorded yet.'));
          return;
        }
        const [rows, specimen] = historyList('template[data-update-run-list-template]');
        for (const run of runs) {
          const row = specimen.cloneNode(true);
          const tone = run.outcome === 'ok' || run.outcome === 'failed' ? run.outcome : 'unknown';
          paintHistoryHead(row, tone, localTime(run.finished_at));
          row.querySelector('[data-update-history-meta]').textContent = `${formatDuration(run.duration_ms)} · ${run.module_count ?? ''} modules · ${run.updated_count ?? ''} updated`;
          const updated = Array.isArray(run.updated) ? run.updated : [];
          const updatedMore = Number.isSafeInteger(run.updated_more) && run.updated_more > 0 ? run.updated_more : 0;
          if (updated.length) row.querySelector('[data-update-history-meta]').after(textElement('p', `Updated: ${updated.join(', ')}${updatedMore ? ` (+${updatedMore} more)` : ''}`));
          const failures = Array.isArray(run.failures) ? run.failures : [];
          const entries = row.querySelector('[data-update-history-failures]');
          if (!failures.length) {
            if (run.outcome === 'failed') entries.append(textElement('p', 'No failure signal was returned.'));
            else entries.remove();
          }
          for (const failure of failures) {
            entries.append(failureEntry(run.finished_at, failure));
          }
          rows.append(row);
        }
        content.append(rows);
      }
      async function render(advance) {
        if (!active()) return;
        const current = ++generation, selected = view;
        if (selected !== configReviewsView || !content.firstChild) content.textContent = 'Reading updates…';
        const [status, history, interactables, modules, modeState, service, stats, scheduleState] = await Promise.all([
          read('update/status'), read('update/history'), read('interactables'),
          selected === 'Modules' || selected === 'History' ? read('update/modules') : null,
          selected === 'Modules' ? read('update/module-mode/read', {method:'POST', headers:{'Content-Type':'application/json'}, body:'{}'}) : null,
          selected === 'Schedule' ? read('update/service/status') : null,
          selected === 'Overview' ? read('appliance/stats') : null,
          selected === 'Schedule' ? read('update/schedule', {method:'POST', headers:{'Content-Type':'application/json'}, body:'{}'}) : null
        ]);
        if (!currentView(current)) return;
        const runs = recent(history), rows = list(interactables, 'interactables').filter(row => typeof row?.target_path === 'string' && row.target_path.length > 0);
        if (selected === 'Overview') {
          const latest = runs[0];
          const stored = stats?.update, answer = stored?.answer;
          const pendingCount = answer?.modules?.pending ?? answer?.pending_software_steps;
          const validCount = value => Number.isSafeInteger(value) && value >= 0;
          const ready = answer?.ok === true && typeof answer.pending === 'boolean' && (!answer.pending || validCount(pendingCount));
          const failed = runFailed(latest);
          const headline = !ready ? 'Update status unavailable' : failed ? 'Last update failed' : answer.pending ? `${pendingCount} ${pendingCount === 1 ? 'update' : 'updates'} waiting` : 'Up to date';
          const checked = typeof stored?.checked_at === 'number' ? new Date(stored.checked_at * 1000) : new Date(stored?.checked_at);
          const details = [];
          if (stored?.checked_at != null && !Number.isNaN(checked.valueOf())) details.push(`checked ${checked.toLocaleTimeString([], {hour:'2-digit', minute:'2-digit'})}`);
          const proposals = answer?.config?.proposals ?? answer?.config_proposals;
          if (validCount(proposals) && proposals > 0) details.push(`${proposals} files to review`);
          const failures = failed && Array.isArray(latest.failures) ? latest.failures : [];
          content.replaceChildren(cloneTemplate('template[data-update-overview-template]'));
          content.querySelector('[data-update-headline]').textContent = headline;
          const outcomes = content.querySelector('[data-update-outcomes-host]');
          if (details.length) outcomes.before(textElement('p', details.join(' · ')));
          if (latest?.finished_at) outcomes.before(textElement('p', `Last update: ${localTime(latest.finished_at)}`));
          const failureNodes = failures.slice(0, 3).map(failure => failureEntry(latest.finished_at, failure, true));
          if (failed && !failures.length) failureNodes.push(textElement('p', 'No failure signal was returned.'));
          if (failures.length > 3) failureNodes.push(textElement('small', 'Further failure details are in History.'));
          outcomes.after(...failureNodes);
          const strip = cloneTemplate('template[data-update-outcome-strip]');
          for (const run of runs) {
            const tone = runFailed(run) ? 'failed' : run?.outcome === 'ok' ? 'ok' : 'unknown';
            const label = tone === 'ok' ? 'OK' : tone === 'failed' ? 'Failed' : 'Unknown';
            const pill = cloneTemplate(`template[data-update-outcome-pill="${tone}"]`);
            const title = [localTime(run.finished_at), label].filter(Boolean).join(' · ');
            pill.title = title;
            if (title) pill.setAttribute('aria-label', `Open update history: ${title}`);
            strip.append(pill);
          }
          outcomes.replaceWith(textElement('small', 'Last 10 runs · newest first'), strip);
          paintUpdate();
        } else if (selected === 'Modules') {
          paintModules(modules, modeState);
        } else if (selected === 'Schedule') {
          const enabled = typeof service?.enabledBool === 'boolean' ? service.enabledBool : typeof service?.enabled === 'boolean' ? service.enabled : null;
          const known = typeof enabled === 'boolean';
          const value = scheduleState?.calendar ?? scheduleState?.payload?.calendar;
          const calendar = typeof value === 'string' && value ? value : null;
          confirmedCalendar = calendar ?? '';
          if (scheduleDialog instanceof HTMLDialogElement) scheduleDialog.dataset.value = confirmedCalendar;
          const schedule = switchSpecimen(!known).cloneNode(true);
          schedule.querySelector('[data-update-schedule]').checked = enabled === true;
          const stack = cloneTemplate('template[data-update-schedule-stack-template]');
          content.replaceChildren(stack);
          content.querySelector('[data-update-schedule-switch-slot]').replaceChildren(schedule);
          content.querySelector('[data-update-schedule-unavailable]').hidden = known;
          content.querySelector('[data-update-schedule-cadence]').textContent = calendar ? (window.CrownScheduleModal?.format?.(calendar) || calendar) : 'Update schedule unavailable';
          const button = content.querySelector('[data-update-schedule-button]');
          button.hidden = !calendar || enabled !== true;
          button.disabled = scheduleSaving || enabled !== true;
        } else if (selected === configReviewsView) {
          if (!(Array.isArray(interactables) || Array.isArray(interactables?.interactables))) {
            content.replaceChildren(textElement('p', 'Updates unavailable'));
            return;
          }
          if (!rows.length) {
            content.replaceChildren(textElement('p', 'Nothing waiting'));
            return;
          }
          const timeFormat = new Intl.DateTimeFormat(undefined, {dateStyle: 'medium', timeStyle: 'short'});
          const cardTime = (value, unixSeconds = false) => {
            if (typeof value !== 'string') return '';
            let date;
            if (unixSeconds && /^\d+$/.test(value)) date = new Date(Number(value) * 1000);
            else if (/^\d{4}-\d{2}-\d{2}T/.test(value)) {
              // Reject impossible days that Date would roll into the next month.
              if (Number(value.slice(8, 10)) !== new Date(value.slice(0, 10)).getUTCDate()) return '';
              date = new Date(value);
            }
            return date && Number.isFinite(date.getTime()) ? timeFormat.format(date) : '';
          };
          const openIds = new Set(Array.from(content.querySelectorAll(`${diffDisclosure}[open]`),
            details => details.closest('[data-update-id]')?.dataset.updateId));
          const frame = cloneTemplate('template[data-update-cards-template]');
          const waiting = frame.firstElementChild, silenced = frame.lastElementChild;
          const cards = new Map(Array.from(frame.querySelectorAll('[data-update-card-specimen]'), card => [card.dataset.updateCardSpecimen, card.parentElement]));
          waiting.replaceChildren();
          silenced.replaceChildren();
          for (const row of rows) {
            const hasDiff = typeof row.diff === 'string' && row.diff.length > 0;
            const key = `${row.silenced ? 'silenced' : 'waiting'}-${hasDiff ? 'diff' : 'no-diff'}`;
            const item = cards.get(key).cloneNode(true);
            const card = item.firstElementChild;
            card.dataset.updateId = row.id ?? '';
            for (const [action, label] of [['silence', 'Keep mine'], ['run', 'Use new default']]) {
              const button = card.querySelector(`button[data-update-action="${action}"]`);
              const text = button && Array.from(button.childNodes).find(node => node.nodeType === Node.TEXT_NODE && node.nodeValue.trim());
              if (text) text.nodeValue = label;
            }
            const path = card.querySelector('[data-update-card-path]');
            path.textContent = row.target_path;
            const changed = cardTime(row.reference_changed_at), seen = cardTime(row.created_at, true);
            const times = [changed && 'Changed by HomeServer ' + changed, seen && 'Seen here ' + seen].filter(Boolean).join(' · ');
            if (times) path.after(textElement('small', times));
            const sentence = card.querySelector('[data-update-card-sentence]');
            if (typeof row.slice?.sentence === 'string' && row.slice.sentence) sentence.textContent = row.slice.sentence;
            else sentence.remove();
            if (hasDiff) {
              card.querySelector(diffDisclosure).open = openIds.has(card.dataset.updateId);
              const diff = card.querySelector('[data-update-card-diff]');
              const [context, added, removed] = diff.children;
              const lines = row.diff.split(/\r?\n/);
              if (row.diff.endsWith('\n')) lines.pop();
              diff.replaceChildren();
              let inHunk = false;
              lines.forEach((line, index) => {
                if (line.startsWith('diff --git ')) inHunk = false;
                if (line.startsWith('@@ ')) inHunk = true;
                const newHeader = !inHunk && line.startsWith('+++ ') && lines[index - 1]?.startsWith('--- ');
                const oldHeader = !inHunk && line.startsWith('--- ') && lines[index + 1]?.startsWith('+++ ');
                const skin = newHeader || oldHeader ? context : line.startsWith('+') ? added : line.startsWith('-') ? removed : context;
                const span = skin.cloneNode(false);
                span.textContent = newHeader ? line.replace(/ \(after Yes\)$/, ' (new default)') : line;
                if (index) diff.append('\n');
                diff.append(span);
              });
            }
            (row.silenced ? silenced : waiting).append(item);
          }
          if (!silenced.childElementCount) {
            silenced.previousElementSibling.remove();
            silenced.remove();
          }
          content.replaceChildren(frame);
          if (advance) {
            const remaining = waitingCards();
            if (remaining.length && !remaining.some(card => card.dataset.updateId === advance.id)) {
              const next = remaining[Math.min(advance.index, remaining.length - 1)];
              const disclosure = next.querySelector(diffDisclosure);
              if (disclosure) disclosure.open = true;
              const button = next.querySelector('button[data-update-action="run"]');
              if (button) anchorReviewButton(button, frame, advance);
            }
          }
        } else {
          paintHistory(list(history, 'runs').slice().sort((a,b) => String(b.finished_at || '').localeCompare(String(a.finished_at || ''))), history, modules);
        }
      }
      function selectView(name, focus = false) {
        const tab = tabs.get(name), panel = panels.get(name);
        if (!tab || !panel) return;
        if (content !== panel) content?.replaceChildren();
        view = name;
        content = panel;
        switchScopedTabs(tab);
        if (focus) tab.focus();
        void render();
      }
      modal.addEventListener('click', async event => {
        if (!active()) return;
        const target = event.target instanceof Element ? event.target : null;
        const dismiss = target?.closest('[data-modal-dismiss]');
        if (dismiss?.closest('dialog') === modal) { close(true); return; }
        const tab = target?.closest('[data-tab-id]');
        if (tab && tabs.get(tab.dataset.tabId) === tab) {
          event.stopPropagation(); // selectView runs the Crown's scoped tab switcher.
          selectView(tab.dataset.tabId);
          return;
        }
        const outcome = target?.closest('[data-update-view]');
        if (view === 'Overview' && outcome) { selectView(outcome.dataset.updateView, true); return; }

        const action = target?.closest('[data-update-action]');
        if (action && view === 'Overview') {
          if (flight) return;
          if (action.dataset.updateAction === 'now') { await startUpdate(); return; }
          action.disabled = true;
          await post('update/check', undefined, 'Update check started.');
          await render();
          if (action.isConnected) action.disabled = false;
          return;
        }
        if (action && view === configReviewsView) {
          const card = action.closest('[data-update-id]');
          const id = card?.dataset.updateId;
          if (!id || !content.contains(card) || action.disabled) return;
          const kind = action.dataset.updateAction;
          let advance;
          if (kind === 'run' && card.querySelector(diffDisclosure)?.open) {
            const index = waitingCards().indexOf(card);
            if (index >= 0) {
              const scrollport = reviewScrollport(action);
              const bottom = scrollport ? scrollport.getBoundingClientRect().top + scrollport.clientTop + scrollport.clientHeight : window.innerHeight;
              advance = {id, index, top: action.getBoundingClientRect().top, bottom};
            }
          }
          action.disabled = true;
          const accepted = await post('interactables/' + encodeURIComponent(id) + '/' + kind, undefined, 'Interactable updated.');
          if (accepted && view === configReviewsView) await render(action.isConnected ? advance : undefined);
          if (action.isConnected) action.disabled = false;
          return;
        }
        const copy = target?.closest('[data-copy-failure]');
        if (copy) {
          try { await navigator.clipboard.writeText(copy.dataset.copyFailure); if (active()) showCoronatioToast('Copied.', 'success'); }
          catch (_) { if (active()) showCoronatioToast('Could not copy.', 'error'); }
        }
      }, {signal});
      modal.addEventListener('change', async event => {
        if (!active()) return;
        const input = event.target;
        if (view === 'History' && input instanceof HTMLSelectElement && input.matches('[data-update-history-module]')) {
          historyModule = input.value;
          await render();
          return;
        }
        if (!(input instanceof HTMLInputElement)) return;
        if (view === 'Schedule' && input.matches('[data-update-schedule]')) {
          const state = input.checked ? 'on' : 'off';
          paintSwitch(input, input.checked, true);
          const scheduleButton = content.querySelector('[data-update-schedule-button]');
          if (scheduleButton) { scheduleButton.disabled = true; if (!input.checked) scheduleButton.hidden = true; }
          await post('update/service/toggle', {state}, `Automatic updates turned ${state}.`);
          await render();
        } else if (view === 'Modules' && input.matches('[data-update-module]') && !input.disabled) {
          const enabled = input.checked;
          paintSwitch(input, enabled, true);
          await post('update/modules/' + encodeURIComponent(input.dataset.updateModule), {enabled}, 'Module updated.');
          await render();
        } else if (view === 'Modules' && input.matches('[data-update-safe-breaker]') && !input.disabled && !breakerPending) {
          breakerPending = true;
          paintSwitch(input, input.checked, true);
          await post('update/module-mode/set', {module: 'harmonia', mode: input.checked ? 'safe' : 'developer'}, input.checked ? 'Safe mode enabled.' : 'Developer mode enabled.');
          breakerPending = false;
          if (view === 'Modules') await render();
        }
      }, {signal});
      scheduleDialog?.addEventListener('schedule:change', async event => {
        const calendar = event.detail?.calendar;
        const automatic = content.querySelector('[data-update-schedule]');
        if (!active() || view !== 'Schedule' || scheduleSaving || !automatic?.checked || automatic.disabled || typeof calendar !== 'string' || !calendar) return;
        scheduleDialog.dataset.value = confirmedCalendar;
        scheduleSaving = true;
        const button = content.querySelector('[data-update-schedule-button]');
        if (button) button.disabled = true;
        await post('update/schedule', {calendar}, 'Update schedule saved.');
        scheduleSaving = false;
        if (active() && view === 'Schedule') await render();
      }, {signal});
      updateManagerSessions.set(modal, retire);
      modal.addEventListener('close', () => { if (!modal.open) close(false); }, {signal});
      window.addEventListener('coronatio:privileged-state-retired', () => close(false), {signal});
      openCrownDialog(modal, opener);
      selectView('Overview');
    }
    document.body.addEventListener('click', event => {
      const target = event.target instanceof Element ? event.target : null;
      const opener = target?.closest('[data-update-manager-open]');
      if (opener) { event.preventDefault(); systemUpdateManager(opener); }
    });
};
