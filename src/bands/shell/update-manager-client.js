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
      const esc = value => escapeDiskHtml(String(value ?? '')).replace(/"/g, '&quot;').replace(/'/g, '&#39;');
      const explainCopy = (kind, text) => window.CrownExplainLint?.(kind, text) ? '' : esc(text);
      const localTime = value => { const date = new Date(value); return value && !Number.isNaN(date.valueOf()) ? date.toLocaleString() : ''; };
      const historyStatusPill = (tone, outcomeLabel) => `<span class="ui-update-history__pill ui-update-history__pill--status" data-tone="${tone}"><span class="ui-update-history__dot" aria-hidden="true"></span>${esc(outcomeLabel)}</span>`;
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
            box.innerHTML = `<p>${esc(message)} <span data-update-clock aria-live="off"></span></p><p>Keep this window open and leave the HomeServer powered on.</p>`;
          }
          box.querySelector('[data-update-clock]').textContent = clock;
        } else {
          delete box.dataset.updateState;
          if (flight) box.textContent = '';
          else box.innerHTML = resultLine ? `<p>${esc(resultLine)}</p>` : '';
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
      function paintModules(modules, modeState) {
        const safeModules = modeState?.safe_modules;
        const safeKnown = Array.isArray(safeModules) && safeModules.every(id => typeof id === 'string');
        const safeSet = new Set(safeKnown ? safeModules : []);
        const safeOn = safeSet.has('harmonia');
        const safeMode = !safeKnown ? 'unknown' : safeOn ? 'on' : 'off';
        const summary = !safeKnown ? 'Safe mode status unavailable.' : safeOn
          ? 'Holding core updates to the signed Fire Seal with automatic rollback.'
          : 'Taking newest module releases right away with no automatic rollback.';
        const core = [], other = [];
        for (const module of list(modules, 'modules')) {
          if (typeof module?.id !== 'string' || !module.id) continue;
          const title = esc(module.title || module.id.replace(/[-_]+/g, ' '));
          const cards = CORE_SYZYGY_MODULES.has(module.id) || safeSet.has(module.id) ? core : other;
          cards.push(`<article class="update-module-bubble">
            <strong>${title}</strong>${module.summary ? `<p>${esc(module.summary)}</p>` : ''}
            <label class="ui-switch"><span class="ui-switch__label">Enabled</span>
              <span class="ui-switch__control"><input class="ui-switch__input" type="checkbox" role="switch" aria-label="Enabled: ${title}" data-update-module="${esc(module.id)}"${module.enabled === true ? ' checked' : ''}${typeof module.enabled === 'boolean' ? '' : ' disabled'}><span class="ui-switch__track" aria-hidden="true"></span></span>
            </label>
          </article>`);
        }
        const grid = cards => `<div class="update-modules-grid">${cards.join('')}</div>`;
        content.innerHTML = `<section class="update-safe-breaker" data-safe-mode="${safeMode}">
          <header class="update-safe-breaker-bar">
            <label class="ui-switch update-safe-breaker-control"><span class="ui-switch__label">Safe mode</span>
              <span class="ui-switch__control"><input class="ui-switch__input" type="checkbox" role="switch" data-update-safe-breaker aria-describedby="update-safe-breaker-summary"${safeOn ? ' checked' : ''}${!safeKnown || breakerPending ? ' disabled' : ''}><span class="ui-switch__track" aria-hidden="true"></span></span>
            </label>
            <button type="button" class="ui-button ui-button--secondary ui-button--medium update-safe-breaker-info" data-update-mode-delta-open aria-haspopup="dialog" aria-label="Compare Safe mode and Developer mode">ⓘ</button>
            <p id="update-safe-breaker-summary">${explainCopy('line', summary)}</p>
          </header>${core.length ? grid(core) : ''}
        </section>${other.length ? `<section class="update-other-modules"><h3>Other modules</h3>${grid(other)}</section>` : ''}${!core.length && !other.length ? '<p>No modules available.</p>' : ''}`;
      }
      function openModeDelta(opener) {
        if (modal.querySelector('[data-update-mode-delta-dialog]')) return;
        const safe = explainCopy('card', 'Core system follows the signed Fire Seal. Failed updates roll back automatically. External packages wait 7 days after release.');
        const developer = explainCopy('card', 'Modules take their newest release right away. No automatic rollback on a failed step. External packages update immediately.');
        if (!safe || !developer) return;
        const dialog = document.createElement('dialog');
        dialog.className = 'crown-dialog';
        dialog.dataset.size = 'small';
        dialog.setAttribute('data-update-mode-delta-dialog', '');
        dialog.setAttribute('aria-labelledby', 'update-mode-delta-title');
        dialog.innerHTML = `<h2 class="crown-dialog__title" id="update-mode-delta-title">Safe mode and Developer mode</h2>
          <div class="crown-dialog__body update-mode-delta-grid">
            <section class="update-mode-delta-card"><h3>Safe mode</h3><p>${safe}</p></section>
            <section class="update-mode-delta-card"><h3>Developer mode</h3><p>${developer}</p></section>
          </div>
          <div class="crown-dialog__actions"><button type="button" class="ui-button ui-button--secondary" data-modal-dismiss autofocus>Close</button></div>`;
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
      function paintLedger(ledger, modules) {
        const moduleIds = new Set(list(modules, 'modules').map(row => row?.id).filter(id => typeof id === 'string' && id));
        if (ledgerModule) moduleIds.add(ledgerModule);
        const options = [...moduleIds].sort().map(id => `<option value="${esc(id)}"${id === ledgerModule ? ' selected' : ''}>${esc(id)}</option>`).join('');
        const filter = `<label>Module <select class="ui-input ui-input--medium" data-update-ledger-module><option value="">All modules</option>${options}</select></label>`;
        const {page, totalPages, totalEntries, entries} = ledger ?? {};
        if (!Number.isSafeInteger(page) || page < 1 || !Number.isSafeInteger(totalPages) || totalPages < 1 || !Number.isSafeInteger(totalEntries) || totalEntries < 0 || !Array.isArray(entries)) {
          content.innerHTML = filter + '<p>No receipt ledger available.</p>';
          return;
        }
        ledgerPage = page;
        const text = value => typeof value === 'string' ? value : '';
        const rows = entries.map(row => row?.entry).filter(entry => typeof entry?.module_id === 'string' && typeof entry.ok === 'boolean').map(entry => {
          const signal = text(entry.first_missing_signal);
          const error = text(entry.error), step = text(entry.step);
          const details = [signal && signal !== 'none' && `Signal: ${signal}`, error && `Error: ${error}`, step && `Step: ${step}`].filter(Boolean);
          const tone = entry.ok ? 'ok' : 'failed';
          const outcome = entry.ok ? 'OK' : 'Failed';
          const changed = entry.changed === true ? 'Changed' : entry.changed === false ? 'Unchanged' : 'Change unknown';
          const recordedAt = localTime(text(entry.recorded_at));
          const summary = [recordedAt, entry.module_id, outcome, changed].filter(Boolean).join(' · ');
          const copy = entry.ok ? '' : `<div class="ui-update-history__actions"><button type="button" class="ui-button ui-button--secondary ui-button--small" data-copy-failure="${esc([summary, ...details].join('\n'))}">Copy</button></div>`;
          return `<li class="ui-update-history__item" data-tone="${tone}">
            <div class="ui-update-history__head">
              <strong class="ui-update-history__title">${esc(entry.module_id)}</strong>
              <span class="ui-update-history__pill ui-update-history__time">${esc(recordedAt)}</span>
            </div>
            <div class="ui-update-history__badges">${historyStatusPill(tone, outcome)}<span class="ui-update-history__pill">${esc(changed)}</span></div>
            ${details.map(detail => `<p class="ui-update-history__detail">${esc(detail)}</p>`).join('')}
            ${copy}
          </li>`;
        }).join('');
        const pager = `<p><button type="button" class="ui-button ui-button--secondary ui-button--small" data-update-ledger-page="previous"${page <= 1 ? ' disabled' : ''}>Previous</button> Page ${esc(page)} of ${esc(totalPages)} (${esc(totalEntries)} entries) <button type="button" class="ui-button ui-button--secondary ui-button--small" data-update-ledger-page="next"${page >= totalPages ? ' disabled' : ''}>Next</button></p>`;
        content.innerHTML = filter + pager + (rows ? `<ul class="ui-update-history__list">${rows}</ul>` : '<p>No receipts found.</p>');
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
          content.innerHTML = `<div data-update-progress aria-live="polite"></div><p><strong>${esc(headline)}</strong></p>${details.length ? `<p>${esc(details.join(' · '))}</p>` : ''}${latest?.finished_at ? `<p>Last update: ${esc(localTime(latest.finished_at))}</p>` : ''}<div data-update-outcomes-host></div>${failures.map(f => `<p>${esc(f.module)}: ${esc(f.signal)}</p>`).join('')}<p><button type="button" class="ui-button ui-button--secondary ui-button--small" data-update-action="check">Check for updates</button> <button type="button" class="ui-button ui-button--primary ui-button--small" data-update-action="now">Update now</button></p>`;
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
          content.querySelector('[data-update-outcomes-host]').replaceWith(strip);
          paintUpdate();
        } else if (selected === 'Modules') {
          paintModules(modules, modeState);
        } else if (selected === 'Schedule') {
          const enabled = typeof service?.enabledBool === 'boolean' ? service.enabledBool : typeof service?.enabled === 'boolean' ? service.enabled : null;
          const known = typeof enabled === 'boolean';
          const cadence = status?.cadence ?? status?.schedule;
          const timerStatus = typeof service?.active === 'boolean' ? `Timer ${service.active ? 'active' : 'inactive'}` : 'Timer status unavailable';
          content.innerHTML = `<label>Automatic updates <input type="checkbox" data-update-schedule ${enabled === true ? 'checked' : ''} ${known ? '' : 'disabled'}></label><p>${known ? timerStatus : 'Automatic updates status unavailable'}</p>${typeof cadence === 'string' && cadence ? `<p>${esc(cadence)}</p>` : ''}`;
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
            const diff = typeof row.diff === 'string' && row.diff ? `<pre class="ux-readout">${row.diff.split('\n').map(line => `<span${line.startsWith('-') && !line.startsWith('---') ? ' class="error"' : line.startsWith('+') && !line.startsWith('+++') ? ' class="success"' : ''}>${esc(line)}</span>`).join('\n')}</pre>` : '<p>Diff unavailable</p>';
            return `<article><strong>${esc(row.target_path)}</strong>${times ? `<p class="muted">${esc(times)}</p>` : ''}${row.slice?.sentence ? `<p>${esc(row.slice.sentence)}</p>` : ''}${diff}${silenced ? `<button type="button" data-interactable-action="unsilence" data-interactable-id="${esc(row.id)}">Unsilence</button>` : `<button type="button" data-interactable-action="run" data-interactable-id="${esc(row.id)}">Yes</button> <button type="button" data-interactable-action="silence" data-interactable-id="${esc(row.id)}">Silence</button>`}</article>`;
          }).join('');
          const pending = rows.filter(row => !row.silenced), muted = rows.filter(row => row.silenced);
          content.innerHTML = !(Array.isArray(interactables) || Array.isArray(interactables?.interactables)) ? '<p>Updates unavailable</p>' : rows.length ? draw(pending, false) + (muted.length ? `<p>Silenced</p>${draw(muted, true)}` : '') : '<p>Nothing waiting</p>';
        } else {
          const failureOnly = Number.isInteger(history?.level) && history.level < 3;
          const note = failureOnly ? '<p>Only failed updates are recorded on this device.</p>' : '';
          const entries = runs.map(run => {
            const tone = run.outcome === 'ok' || run.outcome === 'failed' ? run.outcome : 'unknown';
            const outcomeLabel = tone === 'ok' ? 'OK' : tone === 'failed' ? 'Failed' : 'Unknown';
            const failures = Array.isArray(run.failures) ? run.failures : [];
            const failureRows = failures.map(f => `<div class="ui-update-history__failure"><span class="ui-update-history__signal">${esc(f.module)}: ${esc(f.signal)}</span><button type="button" class="ui-button ui-button--secondary ui-button--small" data-copy-failure="${esc(`${f.module}: ${f.signal}`)}">Copy</button></div>`).join('');
            return `<li class="ui-update-history__item" data-tone="${tone}">
              <div class="ui-update-history__head">
                <div class="ui-update-history__badges">${historyStatusPill(tone, outcomeLabel)}</div>
                <span class="ui-update-history__pill ui-update-history__time">${esc(localTime(run.finished_at))}</span>
              </div>
              <p class="ui-update-history__meta">${esc(run.duration_ms)} ms · ${esc(run.module_count)} modules · ${esc(run.updated_count)} updated</p>
              ${failureRows ? `<div class="ui-update-history__failures">${failureRows}</div>` : ''}
            </li>`;
          }).join('');
          content.innerHTML = note + (entries ? `<ol class="ui-update-history__list">${entries}</ol>` : '') || (history === null ? '<p>No update history available.</p>' : '<p>No updates recorded yet.</p>');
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
        else if (input.matches('[data-update-module]')) { const enabled = input.checked; input.disabled = true; await post('update/modules/' + encodeURIComponent(input.dataset.updateModule), {enabled}, 'Module updated.'); await render(); }
        else if (view === 'Modules' && input.matches('[data-update-safe-breaker]') && !input.disabled && !breakerPending) {
          breakerPending = true;
          input.disabled = true;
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
