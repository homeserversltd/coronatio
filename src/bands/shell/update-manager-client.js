    const CORE_SYZYGY_MODULES = new Set([
      'harmonia', 'caduceus', 'sbin', 'documentation', 'sudoers', 'keyman', 'coronatio', 'noesis', 'sway'
    ]);

    function systemUpdateManager() {
      if (!headerState.isAdmin) return;
      const names = ['Overview', 'Modules', 'Schedule', 'Interactables', 'History', 'Ledger'];
      const body = `<nav aria-label="Update manager views">${names.map(name => `<button type="button" class="ui-button ui-button--secondary ui-button--small" data-update-view="${name}">${name}</button>`).join(' ')}</nav><div data-update-content aria-live="polite"></div>`;
      const modal = managerModal('updates', 'System Update Manager', body);

      modal.querySelector('[data-manager-confirm]').remove();
      const close = modal.querySelector('.modal-actions [data-manager-close]');
      if (close) close.textContent = 'Close';
      const content = modal.querySelector('[data-update-content]');
      const cloneTemplate = selector => document.querySelector(selector)?.content.firstElementChild?.cloneNode(true);
      const textElement = (tag, text) => {
        const element = document.createElement(tag);
        element.textContent = text ?? '';
        return element;
      };
      const localTime = value => { const date = new Date(value); return value && !Number.isNaN(date.valueOf()) ? date.toLocaleString() : ''; };
      const read = async (path, {onOffline, ...options} = {}) => {
        let response;
        try { response = await fetch('/api/caduceus/' + path, {cache:'no-store', ...options}); }
        catch (_) { if (onOffline) onOffline(); return null; }
        try {
          const result = await response.json();
          return response.ok && result?.ok && result?.readback?.ok ? result.readback.body : null;
        } catch (_) { return null; }
      };
      const list = (value, key) => Array.isArray(value) ? value : Array.isArray(value?.[key]) ? value[key] : [];
      const recent = history => list(history, 'runs').slice().sort((a,b) => String(b.finished_at || '').localeCompare(String(a.finished_at || ''))).slice(0, 10);
      const post = async (path, body, success) => {
        try {
          const options = {method:'POST', cache:'no-store'};
          if (body !== undefined) { options.headers = {'Content-Type':'application/json'}; options.body = JSON.stringify(body); }
          const response = await fetch('/api/caduceus/' + path, options);
          const result = await response.json().catch(() => ({}));
          if (result?.readback?.status === 404 || response.status === 404) showCoronatioToast(path === 'update/service/toggle' ? 'Automatic updates are not available on this HomeServer yet.' : path === 'update/now' ? 'Updates are not available on this HomeServer yet.' : 'This is not available on this HomeServer yet.', 'warning');
          else if (result?.accepted) showCoronatioToast(success, 'success');
          else if (result?.readback?.status === 409) showCoronatioToast(path === 'update/now' ? 'Update is already running.' : path === 'update/service/toggle' ? 'Automatic updates could not be changed yet.' : 'This action could not be completed yet.', 'warning');
          else showCoronatioToast('This action could not be completed.', 'warning');
        } catch (_) { showCoronatioToast('This action could not be completed.', 'warning'); }
      };
      let view = 'Overview', generation = 0, flight = null, resultLine = '';
      let ledgerPage = 1, ledgerModule = '';
      let breakerPending = false;
      const currentView = current => modal.isConnected && generation === current && headerState.isAdmin;
      const currentFlight = run => flight === run && modal.isConnected && headerState.isAdmin;
      const idsFrom = history => Array.isArray(history?.runs) ? new Set(history.runs.map(row => row?.run_id).filter(id => id != null)) : null;
      function paintUpdate() {
        if (view !== 'Overview' || !modal.isConnected || !headerState.isAdmin) return;
        const box = content.querySelector('[data-update-progress]');
        const now = content.querySelector('[data-update-action="now"]');
        const check = content.querySelector('[data-update-action="check"]');
        if (now && flight) {
          now.disabled = true;
          if (!now.hasAttribute('aria-busy')) {
            now.dataset.updateBusyLabel = now.textContent;
            now.setAttribute('aria-busy', 'true');
            const spinner = document.createElement('span');
            spinner.className = 'loading-spinner small';
            spinner.setAttribute('role', 'progressbar');
            spinner.setAttribute('aria-label', 'An update is running');
            now.replaceChildren(spinner);
          }
        } else if (now && now.hasAttribute('aria-busy')) {
          now.textContent = now.dataset.updateBusyLabel || 'Update now';
          delete now.dataset.updateBusyLabel;
          now.removeAttribute('aria-busy');
          now.disabled = false;
        }
        if (check) check.disabled = Boolean(flight);
        if (!box) return;
        if (flight && flight.phase !== 'asking') {
          const seconds = Math.floor((performance.now() - flight.started) / 1000);
          const clock = `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
          const message = flight.phase === 'restarting' ? 'The website is restarting and will come back by itself.' : flight.busy ? 'An update was already running.' : 'An update is running.';
          const state = flight.phase === 'restarting' ? 'restarting' : flight.busy ? 'busy' : 'running';
          if (box.dataset.updateState !== state) {
            box.dataset.updateState = state;
            box.innerHTML = '<p><span data-update-clock aria-live="off"></span></p><p>Keep this window open and leave the HomeServer powered on.</p>';
            box.firstElementChild.prepend(document.createTextNode(`${message} `));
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
      }
      window.addEventListener('coronatio:privileged-state-retired', () => {
        if (flight) retireFlight(flight);
      }, {once:true});
      async function healthIdentity() {
        try {
          const response = await fetch('/health', {cache:'no-store'});
          const data = await response.json();
          return response.ok && data?.ok === true && typeof data.source_sha === 'string' && typeof data.build_sha === 'string' ? [data.source_sha, data.build_sha] : null;
        } catch (_) { return null; }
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
          const healthy = await waitForRestartHealth('/health', 90000, () => currentFlight(run));
          if (!currentFlight(run)) return;
          if (!healthy) { settleUpdate(run, 'The website did not come back within 90 seconds.', 'warning'); return; }
          const identity = await healthIdentity();
          if (!currentFlight(run)) return;
          if (run.identity && identity && (run.identity[0] !== identity[0] || run.identity[1] !== identity[1])) { window.location.reload(); return; }
          run.phase = 'running';
          paintUpdate();
        } else {
          if (!run.identity) {
            run.identity = await healthIdentity();
            if (!currentFlight(run)) return;
          }
          const found = list(history, 'runs').find(row => row?.run_id != null && !run.ids.has(row.run_id) && (row.outcome === 'ok' || row.outcome === 'failed'));
          if (found) {
            const message = found.outcome === 'ok' ? `Update finished.${typeof found.updated_count === 'number' ? ` ${found.updated_count} updated.` : ''}` : 'Update failed.';
            settleUpdate(run, message, found.outcome === 'ok' ? 'success' : 'warning');
            return;
          }
        }
        if (currentFlight(run)) run.timer = window.setTimeout(() => void watchUpdate(run), 3000);
      }
      async function startUpdate() {
        if (flight) return;
        const run = {started:performance.now(), phase:'asking', busy:false, ids:null, identity:null, clock:null, timer:null};
        flight = run;
        resultLine = '';
        paintUpdate();
        run.clock = window.setInterval(() => { if (currentFlight(run)) paintUpdate(); else retireFlight(run); }, 1000);
        const identityRead = healthIdentity();
        const baseline = idsFrom(await read('update/history'));
        run.identity = await identityRead;
        if (!currentFlight(run)) return;
        if (!baseline) { settleUpdate(run, 'Update history is not available. Try again later.', 'warning'); return; }
        run.ids = baseline;
        try {
          const response = await fetch('/api/caduceus/update/now', {method:'POST', cache:'no-store'});
          const answer = await response.json().catch(() => ({}));
          if (!currentFlight(run)) return;
          const status = answer?.readback?.status;
          const state = answer?.readback?.body?.state;
          if (status === 404 || response.status === 404) { settleUpdate(run, 'Updates are not available on this HomeServer yet.', 'warning'); return; }
          if (state === 'busy' || status === 409) run.busy = true;
          else if (!(state === 'started' || state === 'unknown' || (state == null && answer?.accepted))) {
            settleUpdate(run, 'This action could not be completed.', 'warning'); return;
          }
          run.phase = 'running';
          paintUpdate();
          run.timer = window.setTimeout(() => void watchUpdate(run), 3000);
        } catch (_) { settleUpdate(run, 'The website did not answer. The update may not have started.', 'warning'); }
      }
      function paintModuleSwitch(input, checked, disabled) {
        input.checked = checked;
        input.disabled = disabled;
        input.closest('label').classList.toggle('ui-switch--disabled', disabled);
      }
      function paintModules(modules, modeState) {
        const breaker = cloneTemplate('template[data-update-safe-breaker-template]');
        const bubbleTemplate = document.querySelector('template[data-update-module-bubble-template]')?.content.firstElementChild;
        const other = cloneTemplate('template[data-update-other-modules-template]');
        if (!breaker || !bubbleTemplate || !other) {
          content.replaceChildren(textElement('p', 'No modules available.'));
          return;
        }
        const safeModules = modeState?.safe_modules;
        const safeKnown = Array.isArray(safeModules) && safeModules.every(id => typeof id === 'string');
        const safeSet = new Set(safeKnown ? safeModules : []);
        const safeOn = safeSet.has('harmonia');
        breaker.dataset.safeMode = !safeKnown ? 'unknown' : safeOn ? 'on' : 'off';
        const safeSwitch = breaker.querySelector('[data-update-safe-breaker]');
        paintModuleSwitch(safeSwitch, safeOn, !safeKnown || breakerPending);
        safeSwitch.setAttribute('aria-describedby', 'update-safe-breaker-summary');
        const info = breaker.querySelector('[data-update-mode-delta-open]');
        info.setAttribute('aria-label', 'Compare Safe mode and Developer mode');
        info.setAttribute('aria-haspopup', 'dialog');
        const summary = !safeKnown ? 'Safe mode status unavailable.' : safeOn
          ? 'Holding core updates to the signed Fire Seal with automatic rollback.'
          : 'Taking newest module releases right away with no automatic rollback.';
        const summaryNode = breaker.querySelector(':scope > p');
        summaryNode.id = 'update-safe-breaker-summary';
        summaryNode.textContent = window.CrownExplainLint?.('line', summary) ? '' : summary;

        const coreGrid = breaker.querySelector('.ui-update-modules__grid');
        const otherGrid = other.querySelector('.ui-update-modules__grid');
        for (const module of list(modules, 'modules')) {
          if (typeof module?.id !== 'string' || !module.id) continue;
          const bubble = bubbleTemplate.cloneNode(true);
          const title = module.title || module.id.replace(/[-_]+/g, ' ');
          bubble.querySelector(':scope > h4').textContent = title;
          bubble.setAttribute('aria-label', title);
          const detail = bubble.querySelector(':scope > p');
          if (module.summary) detail.textContent = module.summary;
          else detail.remove();
          const enabled = bubble.querySelector('[data-update-module]');
          enabled.dataset.updateModule = module.id;
          paintModuleSwitch(enabled, module.enabled === true, typeof module.enabled !== 'boolean');
          enabled.setAttribute('aria-label', `Enabled: ${title}`);
          const grid = CORE_SYZYGY_MODULES.has(module.id) || safeSet.has(module.id) ? coreGrid : otherGrid;
          grid.append(bubble);
        }
        const hasCore = coreGrid.childElementCount > 0;
        if (!hasCore) coreGrid.remove();
        content.replaceChildren(breaker);
        if (otherGrid.childElementCount) content.append(other);
        else if (!hasCore) content.append(textElement('p', 'No modules available.'));
      }
      function openModeDelta(opener) {
        if (modal.querySelector('[data-update-mode-delta-dialog]')) return;
        const dialog = cloneTemplate('template[data-update-mode-delta-dialog-template]');
        if (!(dialog instanceof HTMLDialogElement)) return;
        const cards = [...dialog.querySelectorAll('.update-mode-delta-card p')];
        if (cards.some(card => window.CrownExplainLint?.('card', card.textContent))) return;
        dialog.querySelector('[data-modal-dismiss]').addEventListener('click', () => closeCrownDialog(dialog));
        dialog.addEventListener('close', () => {
          dialog.remove();
          if (!opener.isConnected && modal.isConnected && headerState.isAdmin) {
            (content.querySelector('[data-update-mode-delta-open]') ?? modal.querySelector('[data-update-view="Modules"]'))?.focus();
          }
        }, {once:true});
        modal.append(dialog);
        openCrownDialog(dialog, opener);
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
      function paintHistory(runs, history) {
        content.replaceChildren();
        if (Number.isInteger(history?.level) && history.level < 3) {
          content.append(textElement('p', 'Only failed updates are recorded on this device.'));
        }
        if (!runs.length) {
          if (!content.firstElementChild) content.append(textElement('p', history === null ? 'No update history available.' : 'No updates recorded yet.'));
          return;
        }
        const [rows, specimen] = historyList('template[data-update-run-list-template]');
        for (const run of runs) {
          const row = specimen.cloneNode(true);
          const tone = run.outcome === 'ok' || run.outcome === 'failed' ? run.outcome : 'unknown';
          paintHistoryHead(row, tone, localTime(run.finished_at));
          row.querySelector('[data-update-history-meta]').textContent = `${run.duration_ms ?? ''} ms · ${run.module_count ?? ''} modules · ${run.updated_count ?? ''} updated`;
          const failures = Array.isArray(run.failures) ? run.failures : [];
          const entries = row.querySelector('[data-update-history-failures]');
          if (!failures.length) entries.remove();
          for (const failure of failures) {
            const entry = cloneTemplate('template[data-update-history-failure-template]');
            entry.querySelector('[data-update-history-signal]').textContent = `${failure.module ?? ''}: ${failure.signal ?? ''}`;
            entry.querySelector('button').dataset.copyFailure = `${failure.module}: ${failure.signal}`;
            entries.append(entry);
          }
          rows.append(row);
        }
        content.append(rows);
      }
      function paintLedger(ledger, modules) {
        const moduleIds = new Set(list(modules, 'modules').map(row => row?.id).filter(id => typeof id === 'string' && id));
        if (ledgerModule) moduleIds.add(ledgerModule);
        content.innerHTML = '<label>Module <select class="ui-input ui-input--medium" data-update-ledger-module><option value="">All modules</option></select></label>';
        const select = content.querySelector('[data-update-ledger-module]');
        for (const id of [...moduleIds].sort()) {
          const option = textElement('option', id);
          option.value = id;
          select.append(option);
        }
        select.value = ledgerModule;
        const {page, totalPages, totalEntries, entries} = ledger ?? {};
        if (!Number.isSafeInteger(page) || page < 1 || !Number.isSafeInteger(totalPages) || totalPages < 1 || !Number.isSafeInteger(totalEntries) || totalEntries < 0 || !Array.isArray(entries)) {
          content.append(textElement('p', 'No receipt ledger available.'));
          return;
        }
        ledgerPage = page;
        const pager = document.createElement('p');
        pager.innerHTML = '<button type="button" class="ui-button ui-button--secondary ui-button--small" data-update-ledger-page="previous">Previous</button> <span data-update-ledger-count></span> <button type="button" class="ui-button ui-button--secondary ui-button--small" data-update-ledger-page="next">Next</button>';
        pager.querySelector('[data-update-ledger-count]').textContent = `Page ${page} of ${totalPages} (${totalEntries} entries)`;
        pager.querySelector('[data-update-ledger-page="previous"]').disabled = page <= 1;
        pager.querySelector('[data-update-ledger-page="next"]').disabled = page >= totalPages;
        const [rows, specimen] = historyList('template[data-update-receipt-list-template]');
        const text = value => typeof value === 'string' ? value : '';
        for (const {entry} of entries.filter(row => typeof row?.entry?.module_id === 'string' && typeof row.entry.ok === 'boolean')) {
          const signal = text(entry.first_missing_signal);
          const error = text(entry.error), step = text(entry.step);
          const details = [signal && signal !== 'none' && `Signal: ${signal}`, error && `Error: ${error}`, step && `Step: ${step}`].filter(Boolean);
          const outcome = entry.ok ? 'OK' : 'Failed';
          const changed = entry.changed === true ? 'Changed' : entry.changed === false ? 'Unchanged' : 'Change unknown';
          const recordedAt = localTime(text(entry.recorded_at));
          const row = specimen.cloneNode(true);
          paintHistoryHead(row, entry.ok ? 'ok' : 'failed', recordedAt);
          row.querySelector('[data-update-history-title]').textContent = entry.module_id;
          row.querySelector('[data-update-history-change]').textContent = changed;
          const detail = row.querySelector('[data-update-history-detail]');
          for (const value of details) {
            const paragraph = detail.cloneNode(true);
            paragraph.textContent = value;
            detail.before(paragraph);
          }
          detail.remove();
          const actions = row.querySelector('[data-update-history-actions]');
          if (entry.ok) actions.remove();
          else {
            const summary = [recordedAt, entry.module_id, outcome, changed].filter(Boolean).join(' · ');
            actions.querySelector('button').dataset.copyFailure = [summary, ...details].join('\n');
          }
          rows.append(row);
        }
        content.append(pager, rows.childElementCount ? rows : textElement('p', 'No receipts found.'));
      }
      async function render() {
        const current = ++generation, selected = view;
        if (selected === 'Ledger') {
          content.textContent = 'Reading receipts…';
          const body = {page:ledgerPage, per_page:10, ...(ledgerModule ? {module:ledgerModule} : {})};
          const [ledger, modules] = await Promise.all([
            read('update/ledger', {method:'POST', headers:{'Content-Type':'application/json'}, body:JSON.stringify(body)}),
            read('update/modules')
          ]);
          if (currentView(current)) paintLedger(ledger, modules);
          return;
        }
        content.textContent = 'Reading updates…';
        const [status, history, interactables, modules, modeState, service, stats] = await Promise.all([
          read('update/status'), read('update/history'), read('interactables'),
          selected === 'Modules' ? read('update/modules') : null,
          selected === 'Modules' ? read('update/module-mode', {method:'POST', headers:{'Content-Type':'application/json'}, body:'{}'}) : null,
          selected === 'Schedule' ? read('update/service/status') : null,
          selected === 'Overview' ? read('appliance/stats') : null
        ]);
        if (!currentView(current)) return;
        const runs = recent(history), rows = list(interactables, 'interactables').filter(row => typeof row?.target_path === 'string' && row.target_path.length > 0);
        if (selected === 'Overview') {
          const latest = runs[0];
          const stored = stats?.update, answer = stored?.answer;
          const pendingCount = answer?.modules?.pending ?? answer?.pending_software_steps;
          const validCount = value => Number.isSafeInteger(value) && value >= 0;
          const ready = answer?.ok === true && typeof answer.pending === 'boolean' && (!answer.pending || validCount(pendingCount));
          const failed = latest?.outcome === 'failed';
          const headline = !ready ? 'Update status unavailable' : failed ? 'Last update failed' : answer.pending ? `${pendingCount} updates waiting` : 'Up to date';
          const checked = typeof stored?.checked_at === 'number' ? new Date(stored.checked_at * 1000) : new Date(stored?.checked_at);
          const details = [];
          if (stored?.checked_at != null && !Number.isNaN(checked.valueOf())) details.push(`checked ${checked.toLocaleTimeString([], {hour:'2-digit', minute:'2-digit'})}`);
          if (validCount(answer?.modules?.unobserved) && answer.modules.unobserved > 0) details.push(`${answer.modules.unobserved} modules unread`);
          const proposals = answer?.config?.proposals ?? answer?.config_proposals;
          if (validCount(proposals) && proposals > 0) details.push(`${proposals} files to review`);
          const failures = failed && Array.isArray(latest.failures) ? latest.failures.slice(0,3) : [];
          content.innerHTML = '<div data-update-progress aria-live="polite"></div><p><strong data-update-headline></strong></p><div data-update-outcomes-host></div><p><button type="button" class="ui-button ui-button--secondary ui-button--small" data-update-action="check">Check for updates</button> <button type="button" class="ui-button ui-button--primary ui-button--small" data-update-action="now">Update now</button></p>';
          content.querySelector('[data-update-headline]').textContent = headline;
          const outcomes = content.querySelector('[data-update-outcomes-host]');
          if (details.length) outcomes.before(textElement('p', details.join(' · ')));
          if (latest?.finished_at) outcomes.before(textElement('p', `Last update: ${localTime(latest.finished_at)}`));
          outcomes.after(...failures.map(f => textElement('p', `${f.module ?? ''}: ${f.signal ?? ''}`)));
          const strip = document.querySelector('template[data-update-outcome-strip]').content.firstElementChild.cloneNode(true);
          for (const run of runs) {
            const tone = run.outcome === 'ok' || run.outcome === 'failed' ? run.outcome : 'unknown';
            const label = tone === 'ok' ? 'OK' : tone === 'failed' ? 'Failed' : 'Unknown';
            const pill = document.querySelector(`template[data-update-outcome-pill="${tone}"]`).content.firstElementChild.cloneNode(true);
            const title = [localTime(run.finished_at), label].filter(Boolean).join(' · ');
            pill.title = title;
            if (title) pill.setAttribute('aria-label', `Open update history: ${title}`);
            strip.append(pill);
          }
          outcomes.replaceWith(strip);
          paintUpdate();
        } else if (selected === 'Modules') {
          paintModules(modules, modeState);
        } else if (selected === 'Schedule') {
          const enabled = typeof service?.enabledBool === 'boolean' ? service.enabledBool : typeof service?.enabled === 'boolean' ? service.enabled : null;
          const known = typeof enabled === 'boolean';
          const cadence = status?.cadence ?? status?.schedule;
          const timerStatus = typeof service?.active === 'boolean' ? `Timer ${service.active ? 'active' : 'inactive'}` : 'Timer status unavailable';
          content.innerHTML = '<label>Automatic updates <input type="checkbox" data-update-schedule></label>';
          const schedule = content.querySelector('[data-update-schedule]');
          schedule.checked = enabled === true;
          schedule.disabled = !known;
          content.append(textElement('p', known ? timerStatus : 'Automatic updates status unavailable'));
          if (typeof cadence === 'string' && cadence) content.append(textElement('p', cadence));
        } else if (selected === 'Interactables') {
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
          const draw = (items, silenced) => items.map(row => {
            const changed = cardTime(row.reference_changed_at), seen = cardTime(row.created_at, true);
            const times = [changed && 'Changed by HomeServer ' + changed, seen && 'Seen here ' + seen].filter(Boolean).join(' · ');
            const card = document.createElement('article');
            card.append(textElement('strong', row.target_path));
            if (times) {
              const dates = textElement('p', times);
              dates.className = 'muted';
              card.append(dates);
            }
            if (row.slice?.sentence) card.append(textElement('p', row.slice.sentence));
            if (typeof row.diff === 'string' && row.diff) {
              const diff = document.createElement('pre');
              diff.className = 'ux-readout';
              for (const line of row.diff.split('\n')) {
                const span = textElement('span', line);
                if (line.startsWith('-') && !line.startsWith('---')) span.className = 'error';
                else if (line.startsWith('+') && !line.startsWith('+++')) span.className = 'success';
                if (diff.firstChild) diff.append('\n');
                diff.append(span);
              }
              card.append(diff);
            } else card.append(textElement('p', 'Diff unavailable'));
            card.insertAdjacentHTML('beforeend', silenced
              ? '<button type="button" data-interactable-action="unsilence">Unsilence</button>'
              : '<button type="button" data-interactable-action="run">Yes</button> <button type="button" data-interactable-action="silence">Silence</button>');
            card.querySelectorAll('[data-interactable-action]').forEach(button => { button.dataset.interactableId = row.id ?? ''; });
            return card;
          });
          const pending = rows.filter(row => !row.silenced), muted = rows.filter(row => row.silenced);
          if (!(Array.isArray(interactables) || Array.isArray(interactables?.interactables))) content.replaceChildren(textElement('p', 'Updates unavailable'));
          else if (!rows.length) content.replaceChildren(textElement('p', 'Nothing waiting'));
          else {
            content.replaceChildren(...draw(pending, false));
            if (muted.length) content.append(textElement('p', 'Silenced'), ...draw(muted, true));
          }
        } else {
          paintHistory(runs, history);
        }
      }
      modal.addEventListener('click', async event => {
        if (!headerState.isAdmin || !modal.isConnected) return;
        const target = event.target instanceof Element ? event.target : null;
        const tab = target?.closest('[data-update-view]');
        if (tab) { view = tab.dataset.updateView; await render(); return; }
        const modeDelta = target?.closest('[data-update-mode-delta-open]');
        if (view === 'Modules' && modeDelta) { openModeDelta(modeDelta); return; }
        const pager = target?.closest('[data-update-ledger-page]');
        if (view === 'Ledger' && pager && !pager.disabled) {
          ledgerPage += pager.dataset.updateLedgerPage === 'previous' ? -1 : 1;
          await render();
          return;
        }
        const action = target?.closest('[data-update-action]');
        if (action) { const kind = action.dataset.updateAction; if (flight) return; if (kind === 'now') { await startUpdate(); return; } action.disabled = true; await post('update/' + kind, undefined, 'Update check started.'); if (kind === 'check') await render(); if (action.isConnected) action.disabled = false; return; }
        const item = target?.closest('[data-interactable-action]');
        if (item) { item.disabled = true; await post('interactables/' + encodeURIComponent(item.dataset.interactableId) + '/' + item.dataset.interactableAction, undefined, 'Interactable updated.'); await render(); return; }
        const copy = target?.closest('[data-copy-failure]');
        if (copy) { try { await navigator.clipboard.writeText(copy.dataset.copyFailure); showCoronatioToast('Copied.', 'success'); } catch (_) { showCoronatioToast('Could not copy.', 'warning'); } }
      });
      modal.addEventListener('change', async event => {
        if (!headerState.isAdmin || !modal.isConnected) return;
        const input = event.target;
        if (view === 'Ledger' && input instanceof HTMLSelectElement && input.matches('[data-update-ledger-module]')) {
          ledgerModule = input.value;
          ledgerPage = 1;
          await render();
          return;
        }
        if (!(input instanceof HTMLInputElement)) return;
        if (input.matches('[data-update-schedule]')) { const state = input.checked ? 'on' : 'off'; input.disabled = true; await post('update/service/toggle', {state}, `Automatic updates turned ${state}.`); await render(); }
        else if (input.matches('[data-update-module]')) { const enabled = input.checked; paintModuleSwitch(input, enabled, true); await post('update/modules/' + encodeURIComponent(input.dataset.updateModule), {enabled}, 'Module updated.'); await render(); }
        else if (view === 'Modules' && input.matches('[data-update-safe-breaker]') && !input.disabled && !breakerPending) {
          breakerPending = true;
          paintModuleSwitch(input, input.checked, true);
          await post('update/module-mode', {module: 'harmonia', mode: input.checked ? 'safe' : 'developer'}, input.checked ? 'Safe mode enabled.' : 'Developer mode enabled.');
          breakerPending = false;
          if (view === 'Modules' && modal.isConnected && headerState.isAdmin) await render();
        }
      });
      void render();
    }
    window.addEventListener('coronatio:privileged-state-retired', () => {
      document.querySelectorAll('[data-manager-modal="updates"]').forEach(modal => {
        const dialog = modal.querySelector('[data-update-mode-delta-dialog]');
        if (dialog) closeCrownDialog(dialog);
        modal.remove();
      });
    });
    document.body.addEventListener('click', event => {
      const target = event.target instanceof Element ? event.target : null;
      if (target?.closest('[data-update-manager-open]')) { event.preventDefault(); systemUpdateManager(); }
    });
