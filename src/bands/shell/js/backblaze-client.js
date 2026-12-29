document.currentScript.coronatioFactories.backblaze = function ({
  closeCrownDialog, currentAttendance, headerState, morphLivePane, openOwnedCrownDialog,
  scaffoldRegistry, viewportFamilyAdmitted,
}) {

    const state = {
      binding: null,
      data: null,
      statusReady: false,
      statusStale: true,
      statusPending: false,
      drives: [],
      drivesReady: false,
      drivesPending: false,
      drivesStale: false,
      drivesRefreshTimer: null,
      pairs: [],
      pairsReady: false,
      boxDrives: new Map(),
      boxCandidates: [],
      selectedPair: null,
      pairActing: false,
      summaryRows: [],
      summaryReady: false,
      ledgerPending: false,
      ledgerOpening: 0,
      mainGeneration: 0,
      ledgerRows: [],
      ledgerNext: null,
      ledgerLoading: false,
      ledgerFilter: 'all',
      ledgerError: '',
      skipBucket: null,
      skipDraft: [],
      skipBaseline: [],
      skipChecks: new Map(),
      folderBucket: null,
      folderPath: '/mnt/nas',
      folderNames: [],
      folderDraft: new Set(),
      folderBaseline: [],
      folderTruncated: false,
      scheduleBaseline: null,
      snapshots: [],
      activeModal: null,
      addMode: 'add',
      editBucket: null,
      pendingBucketRemoval: null,
      menuBucket: null,
      readErrors: {}
    };
    const actions = new Set();
    let pairScan = null, boxDriveGeneration = 0, pairAcceptedToastEpoch = null;
    let pairPoll = null, pairEpoch = 0, pairChecking = null, managedMac = null, managedVerify = null;
    const esc = value => String(value ?? '').replace(/[&<>"']/g, char => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[char]));
    const isRecord = value => Boolean(value && typeof value === 'object' && !Array.isArray(value));
    const validSkip = value => typeof value === 'string' && /^[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)?$/.test(value);
    const admitted = () => typeof viewportFamilyAdmitted === 'function' && viewportFamilyAdmitted('backblaze');
    const roleAuthorized = () => Boolean(headerState.isAdmin && currentAttendance());
    const root = (binding = state.binding) => binding?.root instanceof Element ? binding.root : null;
    const el = (selector, binding = state.binding) => root(binding)?.querySelector(selector) || null;
    function cloneBackupButton(binding, tone, label, attrs, disabled = false) {
      const source = el(`template[data-backups-${tone}-button-template]`, binding)?.content.querySelector('button');
      // Keep the readout intact without an action if its template is absent.
      if (!source) return document.createDocumentFragment();
      const button = source.cloneNode(true);
      button.textContent = label;
      button.disabled = disabled;
      for (const [name, value] of Object.entries(attrs)) button.setAttribute(name, value ?? '');
      return button;
    }
    function cloneBackupActionDot(binding, kind) {
      const source = el(`template[data-backups-action-dot-template="${kind}"]`, binding)?.content.querySelector('button');
      return source ? source.cloneNode(true) : document.createDocumentFragment();
    }
    function cloneBackupCard(binding, title, extraClass = '') {
      const source = el('template[data-backup-bubble-card-template]', binding)?.content.firstElementChild;
      if (!source) return null;
      const card = source.cloneNode(true);
      if (extraClass) card.classList.add(...extraClass.split(' '));
      card.querySelector('.ui-bubble-card__title').textContent = title;
      return card;
    }
    function cloneBackupStat(binding, label, reading, detail) {
      const source = el('template[data-backup-stat-tile-template]', binding)?.content.firstElementChild;
      if (!source) return document.createDocumentFragment();
      const tile = source.cloneNode(true);
      tile.querySelector('.ui-stat-tile__label').textContent = label;
      tile.querySelector('.ui-stat-tile__reading').textContent = reading;
      tile.querySelector('.ui-stat-tile__detail').textContent = detail;
      return tile;
    }
    const backupModal = (name, binding = state.binding) => el(`dialog[data-backups-modal="${CSS.escape(name)}"]`, binding);
    const current = (binding = state.binding) => Boolean(binding && state.binding === binding && roleAuthorized() && admitted() && scaffoldRegistry.current(binding));
    const canUse = (binding = state.binding) => current(binding) && state.statusReady && !state.statusStale && isRecord(state.data);
    const showBackupToast = (message, variant, binding = state.binding) => {
      if (current(binding) && typeof window.showCoronatioToast === 'function') window.showCoronatioToast(message, variant);
    };
    const buckets = () => Array.isArray(state.data?.buckets) ? state.data.buckets : [];
    const jobs = () => Array.isArray(state.data?.jobs) ? state.data.jobs : [];
    const driveCopySchedulable = () => jobs().some(job => job.schedule_id === 'nas-sync' || job.kind === 'nas') || (state.drivesReady && state.drives.some(drive => drive.role === 'backup' && drive.present === true));
    const clone = value => JSON.parse(JSON.stringify(value));
    const stable = value => {
      if (Array.isArray(value)) return `[${value.map(stable).join(',')}]`;
      if (!isRecord(value)) return JSON.stringify(value);
      return `{${Object.keys(value).sort().map(key => `${JSON.stringify(key)}:${stable(value[key])}`).join(',')}}`;
    };
    function configRow(bucket) {
      if (!isRecord(bucket)) return null;
      const row = clone(bucket);
      delete row.status;
      delete row.connected;
      return row;
    }
    function bucketWritable(bucket) {
      if (!isRecord(bucket) || typeof bucket.bucket !== 'string' || !bucket.bucket || bucket.bucket !== bucket.bucket.trim() || bucket.bucket.includes('/')) return false;
      if (typeof bucket.prefix !== 'string' || bucket.prefix !== bucket.prefix.trim() || bucket.prefix.replace(/^\/+|\/+$/g, '') !== bucket.prefix) return false;
      if (!Array.isArray(bucket.items) || bucket.items.some(item => !isRecord(item) || typeof item.path !== 'string' || item.path !== item.path.trim() || !item.path.startsWith('/'))) return false;
      const manager = bucket.managers?.forgejo;
      if (!isRecord(manager) || typeof manager.localNas !== 'boolean' || typeof manager.backblazeBackup !== 'boolean') return false;
      if (manager.skip !== undefined && (!Array.isArray(manager.skip) || manager.skip.some(name => !validSkip(name)) || new Set(manager.skip).size !== manager.skip.length)) return false;
      return true;
    }
    function canRewriteConfig(binding = state.binding) {
      return canUse(binding) && buckets().every(bucketWritable);
    }
    function bucketFor(name) { return buckets().find(bucket => bucket.bucket === name) || null; }
    function scheduleFor(job) {
      const schedule = job?.pid2?.schedule;
      if (!isRecord(schedule)) return null;
      const calendar = isRecord(schedule.calendar) ? schedule.calendar : schedule;
      return {
        enabled: schedule.enabled === true,
        frequency: calendar.frequency === 'weekly' ? 'weekly' : 'daily',
        time: typeof calendar.time === 'string' ? calendar.time : '02:00',
        weekday: typeof calendar.weekday === 'string' ? calendar.weekday : 'Mon'
      };
    }
    function projectStatus(body) {
      if (!isRecord(body) || body.ok === false || !Array.isArray(body.buckets) || !Array.isArray(body.jobs)) throw new Error(body?.reason || body?.signal || body?.firstMissingSignal || 'Backup status response is incomplete');
      const checkedBuckets = body.buckets.map(bucket => {
        if (!isRecord(bucket) || typeof bucket.bucket !== 'string' || !bucket.bucket) throw new Error('Backup bucket row is malformed');
        return bucket;
      });
      const checkedJobs = body.jobs.map(job => {
        if (!isRecord(job) || typeof job.schedule_id !== 'string') throw new Error('Backup schedule row is malformed');
        return job;
      });
      return { ...body, buckets: checkedBuckets, jobs: checkedJobs };
    }
    function normalizeDriveResponse(body) {
      if (!isRecord(body) || body.ok === false || !Array.isArray(body.drives)) throw new Error(body?.reason || body?.signal || body?.firstMissingSignal || 'Drive response is incomplete');
      return body.drives.filter(drive => isRecord(drive) && (drive.role === 'main' || drive.role === 'backup'));
    }
    function normalizeLedgerResponse(body) {
      if (!isRecord(body) || body.ok === false || !Array.isArray(body.rows)) throw new Error(body?.reason || body?.signal || body?.firstMissingSignal || 'Ledger response is incomplete');
      return body.rows.filter(isRecord);
    }
    function parseDate(value) {
      if (value == null || value === '') return null;
      const date = typeof value === 'number' ? new Date(value > 1000000000000 ? value : value * 1000) : new Date(value);
      return Number.isNaN(date.getTime()) ? null : date;
    }
    function formatDate(value, fallback = '—') {
      const date = parseDate(value);
      return date ? new Intl.DateTimeFormat(undefined, { month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' }).format(date) : fallback;
    }
    function isWithin24Hours(value) {
      const date = parseDate(value);
      if (!date) return false;
      const age = Date.now() - date.getTime();
      return age >= 0 && age <= 86_400_000;
    }
    function formatBytes(value) {
      if (value == null || value === '') return '—';
      const bytes = Number(value);
      if (!Number.isFinite(bytes) || bytes < 0) return '—';
      if (bytes === 0) return '0 B';
      const units = ['B', 'KB', 'MB', 'GB', 'TB', 'PB'];
      const power = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1);
      const amount = bytes / (1024 ** power);
      return `${new Intl.NumberFormat(undefined, { maximumFractionDigits: power < 2 ? 0 : 1 }).format(amount)} ${units[power]}`;
    }
    function formatDuration(value) {
      const ms = Number(value);
      if (!Number.isFinite(ms) || ms < 1000) return '—';
      const seconds = Math.floor(ms / 1000);
      const minutes = Math.floor(seconds / 60);
      const hours = Math.floor(minutes / 60);
      if (hours) return `${hours} hr ${minutes % 60} min`;
      if (minutes) return `${minutes} min ${seconds % 60} s`;
      return `${seconds} s`;
    }
    function setText(selector, value, binding = state.binding) {
      const node = el(selector, binding);
      if (node) node.textContent = String(value ?? '');
    }
    function setMainResult(message, binding = state.binding) {
      setText('[data-backups-result]', message, binding);
    }
    function modalResult(name, message, binding = state.binding) {
      const body = backupModal(name, binding)?.querySelector('.crown-dialog__body');
      if (!body) return;
      let note = body.querySelector('[data-backup-local-result]');
      if (!note && !message) return;
      if (!note) { note = document.createElement('p'); note.dataset.backupLocalResult = ''; note.setAttribute('role', 'status'); body.append(note); }
      note.textContent = message || '';
    }
    function actionController(binding = state.binding) {
      const controller = new AbortController();
      actions.add(controller);
      return controller;
    }
    async function getJson(url, init = {}, binding = state.binding) {
      const response = await fetch(url, { ...init, cache: 'no-store', credentials: 'same-origin' });
      const body = await response.json().catch(() => ({ ok: false, reason: 'Invalid response' }));
      if (!response.ok && body?.ok !== false) return { ...body, ok: false, reason: body?.reason || `Request failed (${response.status})` };
      return body;
    }
    async function readJson(context, url, body = null) {
      const init = body === null ? { signal: context.signal } : { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body), signal: context.signal };
      const result = await getJson(url, init, context.binding);
      if (!context.current() || !current(context.binding)) throw new DOMException('Read retired', 'AbortError');
      return result;
    }
    function renderStatusNote(message, binding = state.binding) {
      const ribbon = el('[data-backblaze-ribbon-body]', binding);
      if (!ribbon) return;
      let note = ribbon.querySelector('[data-backups-read-note]');
      const retry = ribbon.querySelector('[data-backups-main-retry]');
      if (!message) { note?.remove(); retry?.remove(); return; }
      if (!note) { note = document.createElement('span'); note.dataset.backupsReadNote = ''; note.setAttribute('role', 'status'); ribbon.append(note); }
      if (note.textContent !== message) note.textContent = message;
      if (!retry) ribbon.append(cloneBackupButton(binding, 'secondary', 'Retry', { 'data-backups-main-retry': '' }));
    }
    function scheduleSnapshot(sourceJobs = jobs()) {
      return sourceJobs.map(job => {
        const schedule = scheduleFor(job);
        return [job.schedule_id, schedule ? { enabled: schedule.enabled, frequency: schedule.frequency, time: schedule.time, weekday: schedule.weekday } : null];
      }).sort((a, b) => a[0].localeCompare(b[0]));
    }
    function applyStatus(body) {
      const data = projectStatus(body);
      state.data = data;
      state.statusReady = true;
      state.statusStale = false;
      state.scheduleBaseline = scheduleSnapshot(data.jobs);
      return data;
    }
    function renderMain(binding = state.binding) {
      if (!current(binding)) return;
      renderPairWaiting(binding);
      renderDriveCards(binding);
      if (!state.statusPending || !state.statusReady || state.statusStale) renderOffsiteCards(binding);
      renderRibbon(binding);
      renderSnapshotPicker(binding);
      const sync = el('[data-backups-sync]', binding);
      const nas = jobs().find(job => job.schedule_id === 'nas-sync' || job.kind === 'nas');
      const hasNas = Boolean(nas);
      const schedule = nas?.pid2?.schedule;
      const calendar = schedule?.calendar;
      const days = { Mon: 'Monday', Tue: 'Tuesday', Wed: 'Wednesday', Thu: 'Thursday', Fri: 'Friday', Sat: 'Saturday', Sun: 'Sunday' };
      const validTime = typeof calendar?.time === 'string' && /^(?:[01]\d|2[0-3]):[0-5]\d$/.test(calendar.time);
      let headline;
      if (!state.statusReady || state.statusStale) headline = state.statusPending ? 'Checking drives…' : 'Your backup schedule is unavailable';
      else if (!nas) headline = 'Automatic backups aren’t scheduled yet';
      else if (isRecord(schedule?.paused)) headline = 'Backups to your drives are paused after a drive swap';
      else if (schedule?.enabled !== true) headline = 'Your files are copied to your backup drives when you press Sync now';
      else if (validTime && calendar.frequency === 'daily') headline = `Your files are copied to your backup drives every day at ${calendar.time}`;
      else if (validTime && calendar.frequency === 'weekly' && Object.hasOwn(days, calendar.weekday)) headline = `Your files are copied to your backup drives every ${days[calendar.weekday]} at ${calendar.time}`;
      else headline = 'Backup drive copies are not on a schedule you chose';
      setText('[data-backups-headline]', headline, binding);
      if (sync) { sync.hidden = !hasNas; sync.disabled = !canUse(binding) || state.data?.running === true; }
      const noNas = el('[data-backups-no-nas]', binding);
      if (noNas) {
        const hasBackupDrive = state.drivesReady && state.drives.some(drive => drive.role === 'backup' && drive.present === true);
        noNas.hidden = !state.statusReady || hasNas || !hasBackupDrive;
        noNas.textContent = noNas.hidden ? '' : 'Use Change times to choose when.';
      }
      root(binding)?.querySelectorAll('[data-backups-open]').forEach(button => { button.disabled = button.dataset.backupsOpen === 'add' ? !canRewriteConfig(binding) : false; });
      const labels = { status: 'the backup schedule and off-site status', drives: 'the drive details', ledger: 'the backup history', pairs: 'the paired boxes' };
      const failures = Object.keys(state.readErrors).map(key => labels[key]);
      renderStatusNote(failures.length ? `Could not read ${new Intl.ListFormat().format(failures)}. Try again.` : '', binding);
    }
    async function loadMain(binding = adoptBackblazeBinding()) {
      if (!current(binding)) {
        if (roleAuthorized() && admitted()) {
          const pane = { root: document.querySelector('[data-pane-panel="backblaze"].active') };
          if (!state.summaryReady) setText('[data-backups-happened]', 'Backup history is unavailable', pane);
          if (!state.statusReady) setText('[data-backups-next]', 'Backup schedule is unavailable', pane);
          renderStatusNote('Could not start loading Backups. Try again.', pane);
        }
        return false;
      }
      if (state.drivesRefreshTimer !== null) clearTimeout(state.drivesRefreshTimer);
      state.drivesRefreshTimer = null;
      const generation = ++state.mainGeneration;
      state.statusPending = true; state.drivesPending = true; state.ledgerPending = true;
      state.readErrors = {};
      let statusAnswered = false;
      const finished = new Set();
      const active = () => current(binding) && state.mainGeneration === generation;
      const finish = (key, reason = '') => {
        if (!active() || finished.has(key)) return;
        finished.add(key);
        if (key === 'status') state.statusPending = false;
        if (key === 'drives') state.drivesPending = false;
        if (key === 'ledger') state.ledgerPending = false;
        if (reason) {
          state.readErrors[key] = reason === 'Read timed out' || reason === 'caduceus-read-timeout' ? 'took too long' : 'the box did not answer';
          if (key === 'status') state.statusStale = true;
        }
        renderMain(binding);
      };
      const runRead = async (key, timeoutMs, task) => {
        try {
          const ran = await scaffoldRegistry.run(binding, `backblaze-${key}`, task, {
            slots: [], timeoutMs, slowMs: 1500, retry: false, supersede: true,
            onFailure: ({ reason }) => finish(key, reason || 'Read failed')
          });
          if (ran === false) finish(key, 'Read failed');
        } catch (error) { finish(key, error?.message || 'Read failed'); }
      };
      renderMain(binding);
      const statusRun = runRead('status', 12000, async context => {
        const body = await readJson(context, '/api/backblaze/status');
        if (!context.current() || !active()) return;
        try { applyStatus(body); statusAnswered = true; finish('status'); }
        catch (error) { finish('status', error?.message || 'Read failed'); }
      });
      void runRead('drives', 30000, async context => {
        const body = await readJson(context, '/api/backups/drives', {});
        if (!context.current() || !active()) return;
        try {
          state.drives = normalizeDriveResponse(body); state.drivesReady = true;
          state.drivesStale = body.stale === true;
          finish('drives');
          if (state.drivesStale) {
            state.drivesRefreshTimer = setTimeout(() => {
              state.drivesRefreshTimer = null;
              if (!active()) return;
              scaffoldRegistry.run(binding, 'backblaze-drives', async context => {
                const fresh = await readJson(context, '/api/backups/drives', {});
                if (!context.current() || !active()) return;
                try { state.drives = normalizeDriveResponse(fresh); state.drivesStale = fresh.stale === true; renderDriveCards(binding); } catch (_) {}
              }, { slots: [], timeoutMs: 30000, slowMs: 1500, retry: false, supersede: true });
            }, 750);
          }
        }
        catch (error) { finish('drives', error?.message || 'Read failed'); }
      });
      void runRead('ledger', 12000, async context => {
        const body = await readJson(context, '/api/backups/ledger', { limit: 100 });
        if (!context.current() || !active()) return;
        try { state.summaryRows = normalizeLedgerResponse(body); state.summaryReady = true; finish('ledger'); }
        catch (error) { finish('ledger', error?.message || 'Read failed'); }
      });
      void runRead('pairs', 25000, async context => {
        const body = await readJson(context, '/api/backups/pairs', {});
        if (!context.current() || !active()) return;
        try {
          if (body?.ok === false || !Array.isArray(body?.pairs)) throw new Error(body?.reason || body?.signal || body?.firstMissingSignal || 'Pairs unavailable');
          state.pairs = body.pairs.filter(isRecord); state.pairsReady = true;
          const accepted = new Set(state.pairs.filter(isAcceptedDrivePair).map(pair => pair.mac));
          state.boxDrives = new Map([...state.boxDrives].filter(([mac]) => accepted.has(mac)));
          finish('pairs'); void loadBoxDrives(binding);
        } catch (error) { finish('pairs', error?.message || 'Read failed'); }
      });
      await statusRun;
      return active() && statusAnswered;
    }
    async function refreshStatus(binding = state.binding) {
      if (!current(binding)) return null;
      const controller = actionController(binding);
      try {
        const body = await getJson('/api/backblaze/status', { signal: controller.signal }, binding);
        if (!current(binding) || body?.ok === false) throw new Error(body?.reason || 'Backup status is unavailable');
        const data = applyStatus(body);
        renderMain(binding);
        return data;
      } finally { actions.delete(controller); }
    }
    function driveHealth(drive) {
      if (drive?.health === 'passed') return ['Healthy', 'good'];
      if (drive?.health === 'failed') return ['Drive health check failed', 'bad'];
      return ['Health check unavailable', 'unknown'];
    }
    function driveCard(drive, role, index, binding) {
      const isBackup = role === 'backup';
      const card = cloneBackupCard(binding, !drive ? (isBackup ? 'No backup drive in this HomeServer yet' : 'Main drive unavailable') : `${isBackup ? 'Backup drive' : 'Main drive'} · in the HomeServer`, `backup-drive-card${isBackup ? ' backup-drive-card--backup' : ''}${!drive && isBackup ? ' backup-drive-card--empty' : ''}`);
      if (!card) return null;
      const body = card.querySelector('.ui-bubble-card__body');
      if (!drive) {
        if (!isBackup) body.innerHTML = '<p>Drive details could not be read from this HomeServer.</p>';
        return card;
      }
      const nas = jobs().find(job => job.schedule_id === 'nas-sync' || job.kind === 'nas');
      const [health, healthState] = isBackup && isRecord(nas?.pid2?.schedule?.paused) ? ['Paused after a drive swap', 'unknown'] : driveHealth(drive);
      const size = Number(drive.sizeBytes), used = Number(drive.usedBytes), free = Number(drive.freeBytes);
      const percent = Number.isFinite(size) && size > 0 && Number.isFinite(used) ? Math.max(0, Math.min(100, (used / size) * 100)) : 0;

      const lastMirror = newestNasSync(state.summaryRows);
      const model = typeof drive.model === 'string' && drive.model ? drive.model : 'Model unavailable';
      const transport = typeof drive.transport === 'string' && drive.transport ? drive.transport.toUpperCase() : 'Connection unavailable';

      card.dataset.driveRole = role;
      card.dataset.driveIndex = index;
      card.dataset.localDriveManage = isBackup ? 'backup' : 'primary';
      card.setAttribute('role', 'button'); card.setAttribute('tabindex', '0'); card.setAttribute('aria-haspopup', 'dialog');
      body.innerHTML = `
        <span class="backup-health backup-health--${healthState}">${esc(health)}</span>
        <p class="backup-drive-model">${esc(model)} · ${esc(formatBytes(drive.sizeBytes))}</p>
        <div class="backup-meter" role="img" aria-label="${esc(formatBytes(drive.usedBytes))} used of ${esc(formatBytes(drive.sizeBytes))}"><span style="width:${percent.toFixed(1)}%"></span></div>
        <p class="backup-drive-capacity">${esc(formatBytes(drive.usedBytes))} used <span>${esc(formatBytes(drive.freeBytes))} free</span></p>
        ${isBackup ? `<p>Last mirror <strong class="${String(lastMirror?.outcome || '').toLowerCase() === 'ok' && isWithin24Hours(lastMirror?.at) ? 'backup-date--fresh' : ''}">${esc(formatDate(lastMirror?.at, '—'))}</strong></p>` : ''}
        <p>Connected by ${esc(transport)}</p>`;
      return card;
    }
    function isAcceptedDrivePair(pair) {
      return pair.state === 'accepted' && pair.has_backup_drive !== false;
    }
    function isFolderOnlyPair(pair) {
      return pair.state === 'accepted' && pair.has_backup_drive === false;
    }
    function renderPairWaiting(binding = state.binding) {
      const host = el('[data-backups-pair-waiting]', binding); if (!host) return;
      const asked = state.pairs.filter(pair => pair.state === 'asked');
      host.replaceChildren();
      if (asked.length) {
        const heading = document.createElement('strong'); heading.textContent = 'Waiting for a yes'; host.append(heading);
        for (const pair of asked) {
          const row = document.createElement('p');
          row.textContent = `Waiting for ${pair.hostname || pair.mac} to say yes, asked ${formatDate(pair.asked_at)} `;
          row.append(cloneBackupButton(binding, 'secondary', 'Cancel', { 'data-pair-cancel': pair.mac }));
          host.append(row);
        }
      }
      const empty = el('[data-backups-room-empty]', binding);
      if (empty) empty.hidden = !state.pairsReady || state.pairs.some(pair => pair.state === 'asked' || pair.state === 'accepted');
    }
    async function refreshPairs(binding = state.binding, scan = null) {
      const controller = scan || actionController(binding);
      try {
        const body = await getJson('/api/backups/pairs', { method: 'POST', headers: {'Content-Type':'application/json'}, body: '{}', signal: controller.signal }, binding);
        if (controller.signal.aborted || !current(binding) || body?.ok === false || !Array.isArray(body?.pairs)) throw new Error('Pairs unavailable');
        state.pairs = body.pairs.filter(isRecord); state.pairsReady = true;
        const accepted = new Set(state.pairs.filter(isAcceptedDrivePair).map(pair => pair.mac));
        state.boxDrives = new Map([...state.boxDrives].filter(([mac]) => accepted.has(mac)));
        renderPairWaiting(binding); renderDriveCards(binding);
        if ([...accepted].some(mac => {
          const answer = state.boxDrives.get(mac)?.answer;
          return answer?.present !== true || !(Number(answer?.sizeBytes) > 0) || !answer?.model;
        })) void loadBoxDrives(binding);
      } catch (error) {
        if (!controller.signal.aborted && current(binding)) { state.pairsReady = false; renderPairWaiting(binding); }
        throw error;
      } finally { if (!scan) actions.delete(controller); }
    }
    async function loadBoxDrives(binding = state.binding, force = false) {
      const macKey = mac => mac.trim().toLowerCase().replaceAll('-', ':');
      const drivePairMacs = () => state.pairs.filter(isAcceptedDrivePair)
        .map(pair => pair.mac).filter(mac => typeof mac === 'string' && mac.trim());
      const accepted = new Set(drivePairMacs().map(macKey));
      if (!current(binding) || (!force && !accepted.size)) return;
      // A read started before Done was dismissed must not replace the post-dismissal reading.
      const generation = ++boxDriveGeneration;
      const currentRead = () => current(binding) && generation === boxDriveGeneration;
      const requestedPairs = () => drivePairMacs().filter(mac => force || accepted.has(macKey(mac)));
      const controller = actionController(binding);
      try {
        const init = { method: 'POST', signal: controller.signal };
        if (!force) {
          init.headers = { 'Content-Type': 'application/json' };
          init.body = JSON.stringify({ macs: [...accepted] });
        }
        const body = await getJson('/api/backups/box-drives', init, binding);
        if (!currentRead()) return false;
        if (body?.ok === false || !Array.isArray(body?.answers)) throw new Error('Drive cards unavailable');
        const answers = new Map(body.answers.filter(row => typeof row?.mac === 'string').map(row => [macKey(row.mac), row]));
        for (const mac of requestedPairs()) state.boxDrives.set(mac, answers.get(macKey(mac)) ?? { signal: 'unavailable', answer: null });
        renderDriveCards(binding);
        renderManagedDrive(binding);
        return true;
      } catch (_) {
        if (currentRead()) {
          for (const mac of requestedPairs()) state.boxDrives.set(mac, {signal:'unavailable', answer:null});
          renderDriveCards(binding);
          renderManagedDrive(binding);
        }
        return false;
      } finally { actions.delete(controller); }
    }
    function boxCard(pair, binding) {
      const name = pair.hostname || 'Box', road = state.boxDrives.get(pair.mac);
      const checking = !road, unavailable = road && (road.signal || !road.answer);
      const drive = !checking && !unavailable ? road.answer : null;
      const [health] = drive ? (drive.hasRoleLabel === true && drive.present === false ? ['Locked'] : driveHealth(drive)) : [checking ? 'Checking…' : 'Not answering right now'];
      const size = Number(drive?.sizeBytes), used = Number(drive?.usedBytes);
      const card = el('template[data-backup-box-chiplet-template]', binding)?.content.firstElementChild?.cloneNode(true);
      if (!card) return null;
      card.querySelector('[data-box-title]').textContent = `Backup drive · in ${name}`;
      const subtitle = card.querySelector('[data-box-subtitle]');
      subtitle.textContent = drive?.model || '';
      subtitle.hidden = !subtitle.textContent;
      card.querySelector('[data-box-status] .ui-status-mark__word').textContent = health;
      card.querySelector('[data-box-status] .ui-status-mark').dataset.tone = drive?.health === 'passed' ? 'good' : drive?.health === 'failed' ? 'stopped' : 'idle';
      card.querySelector('[data-box-meta]').textContent = pair.report_outcome ? `Last copy ${pair.report_outcome} · ${formatDate(pair.report_at)}` : 'No copy yet';
      const meter = card.querySelector('[data-box-meter]');
      const sizeKnown = Number.isFinite(size) && size > 0;
      meter.hidden = !(sizeKnown && drive?.usedBytes != null && Number.isFinite(used));
      if (!meter.hidden) { meter.max = size; meter.value = Math.max(0, Math.min(size, used)); }
      card.querySelector('[data-box-usage]').textContent = !meter.hidden ? `${formatBytes(used)} used of ${formatBytes(size)}` : sizeKnown ? formatBytes(size) : 'Capacity unavailable';
      card.querySelector('.ui-drive-chiplet__face').dataset.pairManage = pair.mac;
      card.querySelector('[data-box-actions]').append(cloneBackupButton(binding, 'secondary', 'Manage…', {'data-pair-manage': pair.mac}));
      return card;
    }
    function folderOnlySummary(pairs, open, binding) {
      const count = pairs.length;
      if (!count) return null;
      const summary = document.createElement('details');
      summary.dataset.backupsFolderOnly = '';
      summary.open = Boolean(open);
      summary.innerHTML = `<summary>Folders from other boxes · ${count} ${count === 1 ? 'box' : 'boxes'} saving folders to this HomeServer</summary><ul></ul>`;
      const list = summary.querySelector('ul');
      for (const pair of pairs) {
        const name = pair.hostname || pair.mac;
        const row = document.createElement('li');
        row.innerHTML = `<strong>${esc(name)}</strong> · Linked `;
        row.append(cloneBackupButton(binding, 'secondary', 'Remove', {
          'data-pair-remove': pair.mac, 'aria-label': `Remove ${name ?? ''}`
        }));
        list.append(row);
      }
      return summary;
    }
    function renderDriveCards(binding = state.binding) {
      const host = el('[data-backups-drives]', binding);
      if (!host) return;
      const mains = state.drives.filter(drive => drive.role === 'main' && drive.present === true);
      const backups = state.drives.filter(drive => drive.role === 'backup' && drive.present === true);
      const skeleton = role => {
        const card = cloneBackupCard(binding, `${role} drive loading`, 'backup-drive-card backup-drive-card--skeleton');
        if (!card) return null;
        card.setAttribute('aria-busy', 'true'); card.setAttribute('aria-label', `${role} drive loading`);
        card.querySelector('.ui-bubble-card__body').innerHTML = '<span></span><span></span><span></span><span></span>';
        return card;
      };
      const cards = state.drivesPending && !state.drivesReady ? [skeleton('Main'), skeleton('Backup')] : state.drivesReady ? [driveCard(mains[0], 'main', 0, binding), ...(backups.length ? backups.map((drive, index) => driveCard(drive, 'backup', index, binding)) : [driveCard(null, 'backup', 0, binding)])] : [driveCard(null, 'main', 0, binding)];
      if (!state.drivesReady && !state.drivesPending && cards[0]) {
        cards[0].querySelector('.ui-bubble-card__body').textContent = `Drive details are unavailable: ${state.readErrors.drives || 'the box did not answer'}.`;
      }
      // The local dialog uses the clicked card as its owner while it reads the disk census.
      const nextDrives = document.createDocumentFragment();
      nextDrives.append(...cards.filter(Boolean));
      morphLivePane(host, nextDrives);
      const paired = el('[data-backups-paired-boxes]', binding);
      if (paired) {
        const drivePairs = state.pairs.filter(isAcceptedDrivePair);
        const folderOnlyPairs = state.pairs.filter(isFolderOnlyPair);
        const open = paired.querySelector('[data-backups-folder-only]')?.open;
        const summary = folderOnlySummary(folderOnlyPairs, open, binding);
        paired.replaceChildren(...drivePairs.map(pair => boxCard(pair, binding)).filter(Boolean));
        if (summary) paired.append(summary);
      }
    }
    function newestNasSync(rows = state.summaryRows) {
      return rows.find(row => row.target === 'nas-sync' || String(row.verb || '').startsWith('nas-sync-')) || null;
    }
    function newestBucketRun(bucketName, rows = state.summaryRows) {
      return rows.find(row => row.verb === 'backblaze-bucket-run' && row.target === bucketName && String(row.outcome || '').toLowerCase() === 'ok') || null;
    }
    function runResult(bucket) {
      const row = newestBucketRun(bucket.bucket);
      if (bucket.status?.last_run_ok === false) return { state: 'Last run failed', row };
      if (bucket.status?.last_run_ok === true || row) return { state: 'Last run OK', row };
      return { state: 'No run recorded', row: null };
    }
    function renderOffsiteCards(binding = state.binding) {
      const host = el('[data-backups-buckets]', binding);
      if (!host) return;
      if (state.statusPending && !state.data) {
        host.textContent = 'Checking off-site copies…';
        return;
      }
      if (!state.statusPending && (!state.statusReady || state.statusStale)) { host.innerHTML = '<p class="backup-empty">Off-site copies are unavailable until this HomeServer’s status can be read.</p>'; return; }
      if (!buckets().length) { host.innerHTML = '<p class="backup-empty">No off-site copies yet.</p>'; return; }
      host.replaceChildren(...buckets().map(bucket => {
        const manager = bucket.managers?.forgejo || {};
        const skipCount = Array.isArray(manager.skip) ? manager.skip.length : 0;
        const items = Array.isArray(bucket.items) ? bucket.items : [];
        const connected = bucket.connected === true ? 'Connected' : bucket.connected === false ? 'Not connected' : 'Connection status unavailable';
        const latest = runResult(bucket);
        const localRun = newestBucketRun(bucket.bucket);
        const size = localRun ? formatBytes(localRun.total_bytes) : '—';
        const added = localRun ? formatBytes(localRun.added_bytes) : '—';
        const menuOpen = state.menuBucket === bucket.bucket;
        const editable = canRewriteConfig(binding) && bucketWritable(bucket);
        const usable = canUse(binding);
        const card = cloneBackupCard(binding, bucket.bucket, 'backup-offsite-card');
        if (!card) return document.createDocumentFragment();
        card.dataset.offsiteCard = bucket.bucket;
        const body = card.querySelector('.ui-bubble-card__body');
        body.innerHTML = `
          <div class="backup-card-heading backup-offsite-heading"><div><span>Backblaze B2 bucket · ${esc(connected.toLowerCase())}</span></div><div class="backup-settings"><div class="backup-settings-menu" role="group" aria-label="Settings for ${esc(bucket.bucket)}" ${menuOpen ? '' : 'hidden'}></div></div><span class="backup-run-state">${esc(latest.state)}</span></div>
          <div class="backup-figures"></div>
          <p class="backup-costless">Counted by this HomeServer after every run, so checking it never asks Backblaze and never costs anything.</p>
          <div class="backup-includes"><strong>What this copy includes</strong>
            <label class="backup-check-row"><input type="checkbox" data-git-toggle="${esc(bucket.bucket)}" ${manager.backblazeBackup === true ? 'checked' : ''} ${editable ? '' : 'disabled'}><span><strong>Git server</strong><small>Everything on your Git server: repositories, database and settings. Skipping ${skipCount} names you chose.</small></span></label><button type="button" class="ui-button ui-button--link ui-button--small backup-subaction" data-open-skip="${esc(bucket.bucket)}" ${editable ? '' : 'disabled'}>Choose what to skip</button>
            <div class="backup-folder-summary"><strong>Folders from your drive</strong><small>${items.length ? `${items.length} ${items.length === 1 ? 'folder' : 'folders'} chosen` : 'No folders chosen yet'}</small></div><button type="button" class="ui-button ui-button--link ui-button--small backup-subaction" data-open-folders="${esc(bucket.bucket)}" ${editable ? '' : 'disabled'}>Choose folders</button>
          </div>
        `;
        const lastRunStat = cloneBackupStat(binding, 'Last run', formatDate(localRun?.at, '—'), `took ${formatDuration(localRun?.duration_ms)}`);
        if (localRun && isWithin24Hours(localRun.at)) lastRunStat.querySelector('.ui-stat-tile__reading')?.classList.add('backup-date--fresh');
        body.querySelector('.backup-figures').append(
          cloneBackupStat(binding, 'Size of your copy', size, 'as of the last run'),
          cloneBackupStat(binding, 'Added last run', added, 'only what changed'),
          lastRunStat
        );
        const menu = card.querySelector('.backup-settings-menu');
        menu.before(cloneBackupButton(binding, 'secondary', 'Settings ▾', {
          'data-settings-toggle': bucket.bucket, 'aria-expanded': menuOpen, 'aria-haspopup': 'true'
        }));
        const action = (tone, label, kind, disabled) => {
          const row = document.createElement('div');
          row.className = 'backup-settings-row';
          row.append(cloneBackupButton(binding, tone, label, {
            'data-bucket-action': kind, 'data-bucket': bucket.bucket
          }, disabled), cloneBackupActionDot(binding, kind));
          return row;
        };
        menu.append(
          action('secondary', 'Run now', 'run', !usable),
          action('secondary', 'Check connection', 'verify', !usable),
          action('secondary', 'Update credentials', 'credentials', !editable),
          action('danger', 'Remove this copy', 'remove', !editable)
        );
        return card;
      }));
    }
    function jobLabel(job) {
      return job?.kind === 'nas' || job?.schedule_id === 'nas-sync' ? 'Backup drive' : `Off-site to ${job?.bucket || 'your bucket'}`;
    }
    function nextFireDate(job) {
      const raw = job?.pid2?.next_fire;
      if (typeof raw === 'number' || typeof raw === 'string') {
        const date = typeof raw === 'number' ? new Date(raw > 1000000000000 ? raw : raw * 1000) : new Date(raw);
        if (!Number.isNaN(date.getTime())) return date;
      }
      return null;
    }
    function renderRibbon(binding = state.binding) {
      const latest = state.summaryRows[0];
      const duration = latest?.duration_ms == null ? '' : formatDuration(latest.duration_ms);
      const durationSuffix = duration && duration !== '—' ? ` · ${duration}` : '';
      const happened = state.summaryReady
        ? (latest ? `${ledgerWhat(latest)} · ${formatDate(latest.at, 'Earlier')} · ${String(latest.outcome || '').toLowerCase() === 'ok' ? 'OK' : String(latest.outcome || 'Unknown')}${durationSuffix}` : 'Nothing recorded yet')
        : (state.ledgerPending ? 'Checking…' : 'Ledger unavailable');
      const statusCurrent = state.statusReady && !state.statusStale;
      const paused = statusCurrent ? jobs().find(job => job.schedule_id === 'nas-sync' || job.kind === 'nas')?.pid2?.schedule?.paused : null;
      setText('[data-backups-happened]', happened + (isRecord(paused) ? ` · Backup drive paused since ${formatDate(paused.at, 'date unavailable')}` : ''), binding);
      if (!statusCurrent) {
        setText('[data-backups-next]', state.statusPending ? 'Checking…' : 'Unavailable', binding);
        return;
      }
      const scheduledJobs = jobs().filter(job => scheduleFor(job)?.enabled).map(job => ({ job, date: nextFireDate(job) })).filter(item => item.date).sort((a, b) => a.date - b.date);
      if (scheduledJobs.length) {
        const next = scheduledJobs[0];
        const when = new Intl.DateTimeFormat(undefined, { weekday: 'short', hour: 'numeric', minute: '2-digit' }).format(next.date);
        const labels = scheduledJobs.filter(item => item.date.getTime() === next.date.getTime()).map(item => jobLabel(item.job));
        setText('[data-backups-next]', `${when} · ${labels.join(' · ')}`, binding);
      } else if (jobs().some(job => job.pid2?.schedule?.enabled === true && isRecord(job.pid2?.schedule?.calendar))) setText('[data-backups-next]', 'Next time unavailable', binding);
      else if (jobs().length) setText('[data-backups-next]', 'Only when I press Sync', binding);
      else setText('[data-backups-next]', 'No backups set up yet', binding);
    }
    function scheduleForBucket(bucketName) { return jobs().find(job => job.bucket === bucketName || job.schedule_id === `backblaze-${bucketName}`) || null; }
    function renderSnapshotPicker(binding = state.binding) {
      const select = el('[data-snapshot-bucket]', binding);
      const ask = el('[data-snapshots-ask]', binding);
      if (!select || !ask) return;
      const current = select.value;
      select.replaceChildren();
      buckets().forEach(bucket => { const option = document.createElement('option'); option.value = bucket.bucket; option.textContent = bucket.bucket; select.append(option); });
      if (buckets().some(bucket => bucket.bucket === current)) select.value = current;
      select.hidden = buckets().length <= 1;
      ask.disabled = !buckets().length;
    }
    function renderLedgerRows(binding = state.binding) {
      const host = el('[data-ledger-rows]', binding);
      if (!host) return;
      const rows = state.ledgerRows.filter(row => {
        if (state.ledgerFilter === 'drives') return ledgerKind(row) === 'drives';
        if (state.ledgerFilter === 'offsite') return ledgerKind(row) === 'offsite';
        if (state.ledgerFilter === 'problems') return String(row.outcome || '').toLowerCase() !== 'ok';
        return true;
      });
      if (!rows.length) {
        host.innerHTML = `<tr><td colspan="4" class="backup-empty">${state.ledgerLoading ? 'Loading…' : state.ledgerError || 'No backup activity recorded.'}</td></tr>`;
        return;
      }
      host.innerHTML = rows.map(row => {
        const outcome = String(row.outcome || '').toLowerCase();
        const status = outcome === 'ok' ? 'OK' : outcome === 'paused' ? 'Paused' : 'Failed';
        const reason = outcome === 'ok' ? '' : signalReason(row.signal);
        return `<tr><td data-label="When">${esc(formatDate(row.at, 'Earlier'))}</td><td data-label="What">${esc(ledgerWhat(row))}</td><td data-label="Result"><strong class="backup-result backup-result--${outcome === 'ok' ? 'ok' : outcome === 'paused' ? 'paused' : 'failed'}">${status}</strong>${reason ? `<small>${esc(reason)}</small>` : ''}</td><td data-label="Took">${esc(formatDuration(row.duration_ms))}</td></tr>`;
      }).join('');
    }
    async function loadLedgerPage(reset = false, binding = state.binding) {
      const modal = backupModal('ledger', binding), opening = state.ledgerOpening;
      const stillOpen = () => current(binding) && modal?.open && state.ledgerOpening === opening;
      if (!stillOpen()) return false;
      const before = reset ? null : state.ledgerNext;
      if (!reset && before == null) return false;
      state.ledgerLoading = true;
      state.ledgerError = '';
      renderLedgerRows(binding);
      const button = el('[data-ledger-more]', binding); if (button) button.disabled = true;
      // A fresh opening must not join a pending read from the closed ledger.
      return scaffoldRegistry.run(binding, 'backblaze-ledger-page', async context => {
        const body = await readJson(context, '/api/backups/ledger', { ...(before == null ? {} : { before }), limit: 50 });
        if (!context.current() || !stillOpen()) return false;
        try {
          const page = normalizeLedgerResponse(body);
          state.ledgerRows = reset ? page : [...state.ledgerRows, ...page];
          state.ledgerNext = Number.isInteger(body.next) ? body.next : null;
          state.ledgerError = '';
        } catch (error) { state.ledgerError = error.message || 'Ledger could not be read.'; }
        state.ledgerLoading = false;
        renderLedgerRows(binding);
        const pager = el('[data-ledger-more-wrap]', binding);
        if (pager) pager.hidden = state.ledgerNext == null;
        return true;
      }, { slots: [], timeoutMs: 10000, slowMs: 1200, retry: false, supersede: reset, onFailure: ({ reason }) => {
        if (!stillOpen()) return;
        state.ledgerError = reason || 'Ledger could not be read.';
        state.ledgerLoading = false;
        renderLedgerRows(binding);
      } }).finally(() => {
        if (!stillOpen()) return;
        state.ledgerLoading = false;
        if (button) button.disabled = false;
      });
    }
    function ledgerKind(row) {
      const verb = String(row.verb || '');
      return row.job === 'drives' || row.target === 'nas-sync' || verb.startsWith('nas-sync') || ['forgejo-nas-export', 'forgejo-nas-restore', 'nas-rekey', 'pid2-fire-interrupted-by-boot'].includes(verb) ? 'drives' : 'offsite';
    }
    function ledgerWhat(row) {
      const verb = String(row.verb || ''), target = String(row.target || '');
      if (verb === 'backblaze-bucket-run') {
        const bucket = bucketFor(target), manager = bucket?.managers?.forgejo || {};
        const included = [];
        if (manager.backblazeBackup === true) included.push('Git server');
        if (Array.isArray(bucket?.items) && bucket.items.length) included.push('folders');
        return `Off-site copy to ${target}${included.length ? ` · ${included.join(' · ')}` : ''}`;
      }
      if (verb === 'backblaze-forgejo-b2-push') return `Git server copied to ${target}`;
      if (verb === 'backblaze-bucket-add') return `Off-site copy added: ${target}`;
      if (verb === 'backblaze-bucket-save') return `Off-site settings saved for ${target}`;
      if (verb === 'backblaze-bucket-verify') return `Connection checked: ${target}`;
      if (verb === 'backblaze-bucket-remove') return `Off-site copy removed: ${target}`;
      if (verb === 'backblaze-bucket-credentials') return `Credentials updated for ${target}`;
      if (verb === 'backblaze-restic-unlock') return `Off-site copy unlocked for ${target}`;
      if (verb === 'backblaze-restic-rekey') return `Off-site copy key changed for ${target}`;
      if (verb === 'nas-sync-mirror') return 'Backup drive copied';
      if (verb === 'mirror-pull') return "Copied onto this HomeServer's backup drive";
      if (verb === 'forgejo-nas-export') return 'Git server saved to the main drive';
      if (verb === 'nas-rekey') return 'Drive unlocked for this HomeServer';
      if (verb === 'forgejo-nas-restore') return 'Git server restored from the main drive';
      if (verb === 'nas-sync-sync' || (target === 'nas-sync' && verb.endsWith('sync'))) return 'Backup drives mirrored';
      if (verb.includes('sync-hold')) return 'Backup drives swapped · scheduled mirror paused';
      if (verb.includes('sync-release')) return 'Backup drives turned back on';
      if (verb === 'pid2-fire-interrupted-by-boot') return 'Re-run after a restart or power loss';
      return verb ? verb.replaceAll('-', ' ') : 'Backup activity';
    }
    function signalReason(signal) {
      if (typeof signal !== 'string' || !signal) return '';
      const known = {
        'bucket-unreachable': "The key works, but it can't see a bucket with that name.",
        'bucket-not-found': "The key works, but it can't see a bucket with that name.",
        'invalid-credentials': 'The key or application key could not be used.',
        'access-denied': 'Access was denied by the storage provider.',
        'nas-unavailable': 'A backup drive was not available.',
        'drive-unavailable': 'A backup drive was not available.',
        'forgejo-nas-export-busy': 'Another backup is already using the main drive.',
        'forgejo-nas-export-nas-not-mounted': 'The main drive is not available.',
        'forgejo-nas-export-stop-failed': 'The Git server could not be stopped.',
        'forgejo-nas-export-dump-failed': 'The Git server database could not be saved.',
        'forgejo-nas-export-copy-failed': 'The Git server files could not be copied.',
        'forgejo-nas-export-start-failed': 'The Git server could not be started.',
        'forgejo-nas-export-launch-failed': 'The Git server backup could not be started.'
        , 'forgejo-nas-restore-forge-holds-own-work': 'Your Git server already holds your own repositories, so nothing was replaced.'
        , 'forgejo-nas-restore-busy': 'Another backup is using the drive. Try again in a few minutes.'
        , 'forgejo-nas-restore-source-missing': "This HomeServer's NAS isn't attached."
        , 'forgejo-nas-restore-source-invalid': 'The saved Git server copy could not be read.'
        , 'forgejo-nas-restore-stop-failed': 'The Git server could not be stopped.'
        , 'forgejo-nas-restore-db-failed': 'The Git server database could not be restored.'
        , 'forgejo-nas-restore-copy-failed': 'The Git server files could not be restored.'
        , 'forgejo-nas-restore-start-failed': 'The Git server could not be started.'
        , 'forgejo-nas-restore-launch-failed': 'The restore could not be started.'
        , 'forgejo-nas-restore-forge-unobserved': 'The Git server could not be checked.'
        , 'forgejo-nas-restore-owner-rekey-failed': 'The Git server owner could not be updated.'
        , 'forgejo-nas-restore-ci-adopt-failed': 'The build service could not be restored.'
      };
      return known[signal] || signal;
    }
    function closeBackupDialogs(binding) {
      root(binding)?.querySelectorAll('dialog[data-backups-modal][open]').forEach(modal => {
        closeModal(modal.dataset.backupsModal, binding, { restoreFocus: false });
      });
    }
    function clearPairAsk(binding) {
      const done = backupModal('pair-ask', binding)?.querySelector('[data-pair-done-step]');
      const refreshDrive = current(binding) && done && !done.hidden && state.selectedPair && isAcceptedDrivePair(state.selectedPair);
      pairEpoch++; if (pairPoll !== null) clearInterval(pairPoll); pairPoll = null;
      pairScan?.abort();
      const pin = el('[data-pair-ask-pin]', binding);
      if (pin) pin.value = '';
      modalResult('pair-ask', '', binding);
      state.boxCandidates = [];
      state.selectedPair = null;
      if (refreshDrive) void loadBoxDrives(binding);
    }
    function openModal(name, trigger = null, binding = state.binding) {
      if (!current(binding) || !roleAuthorized()) return;
      if (name === 'add' && !canRewriteConfig(binding)) return;
      const modal = backupModal(name, binding);
      if (!modal || modal.open || (name === 'confirm' && !backupModal('ledger', binding)?.open)) return;
      const opener = trigger instanceof HTMLElement ? trigger : document.activeElement;
      if (name === 'pair-ask') {
        // Aim native showModal() at the title; Refresh is disabled during discovery.
        const title = modal.querySelector('.crown-dialog__title');
        if (title) {
          title.tabIndex = -1;
          title.autofocus = true;
        }
      }
      openOwnedCrownDialog(modal, options => closeModal(name, binding, options), opener);
      state.activeModal = name;
      if (name === 'pair-ask') return;
      if (name === 'add') resetAddModal('add', null, binding);
      if (name === 'skip') void openSkipModal(trigger?.dataset.bucket || trigger?.dataset.openSkip, binding);
      if (name === 'folders') void openFolderModal(trigger?.dataset.bucket || trigger?.dataset.openFolders, binding);
      if (name === 'schedule') void openScheduleModal(binding);
      if (name === 'ledger') {
        state.ledgerOpening++;
        state.ledgerRows = []; state.ledgerNext = null; state.ledgerFilter = 'all'; state.ledgerError = ''; state.ledgerLoading = false; state.snapshots = [];
        el('[data-snapshots-result]', binding)?.replaceChildren();
        const filter = el('[data-ledger-filter]', binding); if (filter) filter.value = 'all';
        const pager = el('[data-ledger-more-wrap]', binding); if (pager) pager.hidden = true;
        renderLedgerRows(binding); renderSnapshotPicker(binding); void loadLedgerPage(true, binding);
      }
      const yes = name === 'confirm' ? modal.querySelector('[data-snapshots-yes]') : null;
      if (yes) yes.disabled = false;
      window.setTimeout(() => {
        if (!current(binding) || !modal.open || state.activeModal !== name) return;
        const fields = modal.querySelectorAll('.crown-dialog__body :is(input:not([type="checkbox"]), select, button):not([disabled])');
        (yes || [...fields].find(field => field.getClientRects().length))?.focus();
      }, 0);
    }
    function closeModal(name, binding = state.binding, { restoreFocus = true } = {}) {
      const modal = backupModal(name, binding);
      if (!modal?.open) return;
      if (name === 'ledger') closeModal('confirm', binding, { restoreFocus: false });
      if (name === 'confirm') {
        state.activeModal = backupModal('ledger', binding)?.open ? 'ledger' : null;
        closeCrownDialog(modal, { restoreFocus });
        return;
      }
      if (name === 'pair-ask') clearPairAsk(binding);
      if (name === 'pair-remove') {
        modal?.querySelectorAll('input[type="password"]').forEach(input => { input.value = ''; });
        modalResult(name, '', binding); state.selectedPair = null;
      }

      if (name === 'add') {
        scrubAddModal(binding); state.addMode = 'add'; state.editBucket = null;
      }
      if (name === 'bucket-remove') state.pendingBucketRemoval = null;
      if (name === 'skip') scrubSkipModal(binding);
      if (name === 'folders') scrubFolderModal(binding);
      if (name === 'ledger') {
        state.ledgerRows = []; state.ledgerNext = null; state.ledgerError = ''; state.ledgerLoading = false; state.snapshots = [];
        el('[data-snapshots-result]', binding)?.replaceChildren();
        modalResult(name, '', binding);
      }
      if (state.activeModal === name) state.activeModal = null;
      closeCrownDialog(modal, { restoreFocus });
    }
    function resetAddModal(mode, bucketName, binding = state.binding) {
      const modal = backupModal('add', binding); if (!modal) return;
      state.addMode = mode; state.editBucket = bucketName;
      const title = modal.querySelector('.crown-dialog__title'), description = modal.querySelector('[data-add-description]'), link = modal.querySelector('a'), submit = modal.querySelector('[data-add-submit]');
      if (submit) submit.disabled = false;
      const bucketLabel = modal.querySelector('[data-add-bucket]')?.closest('label');
      const disclaimer = modal.querySelector('[data-add-disclaimer]');
      if (mode === 'add') {
        if (title) title.textContent = 'Backblaze B2 — Recommended';
        if (description) description.textContent = 'Encrypted cloud storage for a copy away from home.';
        if (link) link.hidden = false;
        if (bucketLabel) bucketLabel.hidden = false;
        if (disclaimer) disclaimer.hidden = false;
        if (submit) submit.textContent = 'Add';
      } else {
        if (title) title.textContent = 'Update credentials';
        if (description) description.textContent = `Enter new Backblaze credentials for ${bucketName}.`;
        if (link) link.hidden = true;
        if (bucketLabel) bucketLabel.hidden = true;
        if (disclaimer) disclaimer.hidden = true;
        if (submit) submit.textContent = 'Save credentials';
      }
      modalResult('add', '', binding);
    }
    function scrubAddModal(binding = state.binding) {
      const modal = root(binding)?.querySelector('[data-backups-modal="add"]'); if (!modal) return;
      modal.querySelectorAll('[data-add-bucket], [data-add-key], [data-add-secret]').forEach(input => { input.value = ''; });
      modalResult('add', '', binding);
    }
    function scrubSkipModal(binding = state.binding) {
      const modal = root(binding)?.querySelector('[data-backups-modal="skip"]');
      modal?.querySelector('[data-skip-input]') && (modal.querySelector('[data-skip-input]').value = '');
      modal?.querySelector('[data-skip-chips]')?.replaceChildren();
      if (modal) modal.querySelectorAll('[data-backup-local-result]').forEach(node => node.remove());
      state.skipBucket = null; state.skipDraft = []; state.skipBaseline = []; state.skipChecks.clear();
    }
    function scrubFolderModal(binding = state.binding) {
      const modal = root(binding)?.querySelector('[data-backups-modal="folders"]');
      modal?.querySelector('[data-folder-list]')?.replaceChildren();
      if (modal) modal.querySelectorAll('[data-backup-local-result]').forEach(node => node.remove());
      state.folderBucket = null; state.folderPath = '/mnt/nas'; state.folderNames = []; state.folderDraft = new Set(); state.folderBaseline = []; state.folderTruncated = false;
    }
    function scrubProtectedState(pane) {
      closeBackupDialogs({ root: pane });
      if (state.drivesRefreshTimer !== null) clearTimeout(state.drivesRefreshTimer); state.drivesRefreshTimer = null; state.drivesStale = false;
      state.mainGeneration++; state.statusPending = false; state.drivesPending = false; state.ledgerPending = false;
      state.data = null; state.statusReady = false; state.statusStale = true; state.drives = []; state.drivesReady = false; state.pairsReady = false;
      state.pairs = []; state.boxDrives.clear(); state.pairActing = false; managedMac = null; managedVerify = null;
      state.summaryRows = []; state.summaryReady = false; state.ledgerRows = []; state.ledgerNext = null; state.ledgerLoading = false; state.ledgerFilter = 'all'; state.ledgerError = '';
      state.readErrors = {}; state.scheduleBaseline = null; state.menuBucket = null; state.pendingBucketRemoval = null; state.snapshots = []; state.activeModal = null; state.addMode = 'add'; state.editBucket = null;
      scrubAddModal({ root: pane }); scrubSkipModal({ root: pane }); scrubFolderModal({ root: pane });
      clearPairAsk({ root: pane });
      if (!(pane instanceof Element) || !pane.isConnected) return;
      renderStatusNote('', { root: pane });
      pane.querySelectorAll('[data-backups-drives], [data-backups-pair-waiting], [data-backups-paired-boxes], [data-backups-buckets], [data-ledger-rows], [data-folder-list], [data-skip-chips], [data-snapshots-result]').forEach(node => node.replaceChildren());
      pane.querySelectorAll('[data-backups-happened], [data-backups-next], [data-backups-headline], [data-backups-no-nas], [data-backups-result], [data-folder-selected], [data-folder-path]').forEach(node => { node.textContent = ''; });
      pane.querySelectorAll('[data-add-bucket], [data-add-key], [data-add-secret], [data-skip-input]').forEach(node => { node.value = ''; });
      pane.querySelectorAll('[data-snapshot-bucket]').forEach(node => node.replaceChildren());
      pane.querySelectorAll('[data-backups-modal] [data-schedule-frequency]').forEach(node => { node.value = 'daily'; });
      pane.querySelectorAll('[data-backups-modal] [data-schedule-time]').forEach(node => { node.value = '02:00'; });
      pane.querySelectorAll('[data-backups-modal] [data-schedule-day]').forEach(node => { node.value = 'Mon'; });
      pane.querySelectorAll('[data-backups-modal] [data-schedule-on] input').forEach(node => { node.checked = false; });

      pane.querySelectorAll('[data-backups-open], [data-backups-sync], [data-settings-toggle], [data-bucket-action], [data-open-skip], [data-open-folders], [data-git-toggle], [data-folder-up], [data-folder-save], [data-skip-add], [data-skip-save], [data-ledger-more], [data-snapshots-ask], [data-snapshots-yes]').forEach(node => { if ('disabled' in node) node.disabled = true; });
    }
    function retireBackblaze(binding, privilegedLoss = false) {
      if (state.binding !== binding) return;
      if (state.drivesRefreshTimer !== null) clearTimeout(state.drivesRefreshTimer); state.drivesRefreshTimer = null;
      state.mainGeneration++; state.statusPending = false; state.drivesPending = false; state.ledgerPending = false;
      const roleLost = privilegedLoss || !roleAuthorized();
      actions.forEach(controller => controller.abort()); actions.clear();
      state.binding = null;
      if (roleLost) { scrubProtectedState(binding.root); return; }
      closeBackupDialogs(binding);
      if (binding.root instanceof Element) {
        binding.root.querySelectorAll('[data-add-secret], [data-add-key]').forEach(input => { input.value = ''; });
      }
    }
    function adoptBackblazeBinding() {
      const authorizedSeat = roleAuthorized() && admitted() && window.immortalFloor?.activeGuest === 'backblaze';
      // Capture can see a retired or disconnected seat still in the registry. Give
      // Retry (and ordinary reconciliation) a fresh bind against the current pane.
      const binding = authorizedSeat ? (scaffoldRegistry.capture('backblaze') || scaffoldRegistry.rebind('backblaze')) : null;
      if (!binding) {
        if (!roleAuthorized()) { if (state.binding) retireBackblaze(state.binding, true); else scrubProtectedState(document.querySelector('[data-pane-panel="backblaze"]')); }
        return null;
      }
      if (state.binding !== binding) {
        const previous = state.binding;
        if (previous) { scaffoldRegistry.retire(previous, 'Backups binding replaced'); retireBackblaze(previous); }
        state.binding = binding;
        scaffoldRegistry.onRetire(binding, () => retireBackblaze(binding));
      }
      return binding;
    }
    window.addEventListener('coronatio:privileged-state-retired', () => {
      if (state.binding) { retireBackblaze(state.binding, true); return; }
      scrubProtectedState(document.querySelector('[data-pane-panel="backblaze"]'));
    });
    window.addEventListener('coronatio:native-pane-reset', event => {
      const detail = event.detail || {}, pane = detail.pane, binding = state.binding;
      if (detail.id !== 'backblaze' || !(pane instanceof Element) || !pane.isConnected || document.querySelector('[data-pane-panel="backblaze"]') !== pane) return;
      if (binding && !pane.contains(binding.root)) return;
      actions.forEach(controller => controller.abort()); actions.clear();
      if (binding) { scaffoldRegistry.retire(binding, 'Backups pane reset'); state.binding = null; }
      scrubProtectedState(pane);
      // The skeleton owner projects synchronously after dispatching reset.
      queueMicrotask(() => {
        if (pane.isConnected && roleAuthorized() && admitted()) void hydrateBackblaze();
      });
    });
    async function hydrateBackblaze() {
      const previous = state.binding;
      const binding = adoptBackblazeBinding();
      const happened = el('[data-backups-happened]', binding)?.textContent.trim();
      if (binding && binding === previous && happened && happened !== 'Loading…') return true;
      return loadMain(binding);
    }
    function safeMainDrivePath(path) {
      return typeof path === 'string' && (path === '/mnt/nas' || path.startsWith('/mnt/nas/')) && !path.split('/').some(part => part === '.' || part === '..');
    }
    function nearestFolderPath(path) {
      if (path === '/mnt/nas') return '/mnt/nas';
      const parts = path.split('/').filter(Boolean);
      parts.pop();
      return `/${parts.join('/')}` || '/mnt/nas';
    }
    function safeFolderChild(parent, name) {
      if (typeof name !== 'string' || !name || name === '.' || name === '..' || name.includes('/') || name.includes('\\') || name.includes('\0')) return null;
      return `${parent.replace(/\/$/, '')}/${name}`;
    }
    function renderFolderList(binding = state.binding) {
      const host = el('[data-folder-list]', binding), template = el('[data-folder-row-template]', binding);
      if (!host || !template) return;
      const paths = state.folderNames.map(name => safeFolderChild(state.folderPath, name)).filter(Boolean);
      if (!paths.length) { host.innerHTML = '<p class="backup-empty">No folders here.</p>'; return; }
      host.replaceChildren(...paths.map(path => {
        const name = path.slice(path.lastIndexOf('/') + 1);
        const row = template.content.firstElementChild.cloneNode(true);
        const checkbox = row.querySelector('input[type="checkbox"]');
        checkbox.dataset.folderSelect = path;
        checkbox.checked = state.folderDraft.has(path);
        row.querySelector('label').append(name);
        const enter = row.querySelector('[data-folder-enter]');
        enter.dataset.folderEnter = path;
        enter.setAttribute('aria-label', `Pick inside ${name}`);
        return row;
      }));
    }
    function updateFolderSummary(binding = state.binding) {
      setText('[data-folder-selected]', `Selected: ${state.folderDraft.size} folders`, binding);
      setText('[data-folder-path]', state.folderPath, binding);
      const up = el('[data-folder-up]', binding); if (up) up.hidden = state.folderPath === '/mnt/nas';
    }
    async function loadFolders(path, binding = state.binding) {
      if (!current(binding) || !state.folderBucket || !safeMainDrivePath(path)) return false;
      state.folderPath = path;
      state.folderNames = [];
      renderFolderList(binding); updateFolderSummary(binding);
      modalResult('folders', 'Reading this folder from the main drive…', binding);
      return scaffoldRegistry.run(binding, 'backblaze-folders', async context => {
        const body = await readJson(context, '/api/backups/folders', { path });
        if (!context.current() || !current(binding) || state.folderPath !== path) return false;
        if (!isRecord(body) || body.ok === false || !Array.isArray(body.folders) || body.path !== path) throw new Error(body?.reason || 'Folders could not be read');
        state.folderNames = body.folders.filter(name => typeof name === 'string' && name && !name.includes('/') && name !== '.' && name !== '..');
        state.folderTruncated = body.truncated === true;
        renderFolderList(binding); updateFolderSummary(binding);
        modalResult('folders', state.folderTruncated ? 'Some folders are not shown.' : '', binding);
        return true;
      }, { slots: [], timeoutMs: 10000, slowMs: 1200, retry: false, onFailure: () => { if (current(binding) && state.folderPath === path) modalResult('folders', 'Folders could not be read from the main drive.', binding); } }).catch(() => {
        if (current(binding) && state.folderPath === path) modalResult('folders', 'Folders could not be read from the main drive.', binding);
        return false;
      });
    }
    async function openFolderModal(bucketName, binding = state.binding) {
      const bucket = bucketFor(bucketName);
      if (!bucket || !canRewriteConfig(binding) || !bucketWritable(bucket)) { closeModal('folders', binding); return; }
      state.folderBucket = bucketName;
      state.folderPath = '/mnt/nas';
      state.folderBaseline = bucket.items.map(item => item.path);
      state.folderDraft = new Set(state.folderBaseline);
      const save = root(binding)?.querySelector('[data-backups-modal="folders"] [data-folder-save]'); if (save) save.disabled = false;
      const up = el('[data-folder-up]', binding); if (up) up.disabled = false;
      await loadFolders('/mnt/nas', binding);
    }
    async function checkSkipName(name, binding = state.binding) {
      if (!current(binding) || !validSkip(name)) return null;
      const result = await scaffoldRegistry.run(binding, 'backblaze-skip-check', async context => {
        try {
          const body = await readJson(context, '/api/backups/skip-check', { name });
          if (!context.current() || !current(binding)) return null;
          if (!isRecord(body) || body.ok === false || body.name !== name || typeof body.matches !== 'boolean') return null;
          return { matches: body.matches };
        } catch (_) { return null; }
      }, { slots: [], timeoutMs: 8000, slowMs: 1000, retry: false });
      return isRecord(result) && typeof result.matches === 'boolean' ? result.matches : null;
    }
    function renderSkipChips(binding = state.binding) {
      const host = el('[data-skip-chips]', binding), template = el('[data-skip-chip-template]', binding);
      if (!host || !template) return;
      const save = root(binding)?.querySelector('[data-backups-modal="skip"] [data-skip-save]');
      const draft = el('[data-skip-input]', binding)?.value.trim() || '';
      if (save && !save.dataset.saving) save.disabled = !draft && stable(state.skipDraft) === stable(state.skipBaseline);
      if (!state.skipDraft.length) { host.innerHTML = '<p class="backup-empty">No names to skip.</p>'; return; }
      host.replaceChildren(...state.skipDraft.map((name, index) => {
        const match = state.skipChecks.get(name);
        const kind = match === true ? 'matches' : match === false ? 'misses' : match === null ? 'unavailable' : 'checking';
        const mark = match === true ? '✓' : match === false ? '!' : match === null ? '?' : '…';
        const chip = template.content.firstElementChild.cloneNode(true);
        chip.classList.add(`backup-skip-chip--${kind}`);
        chip.querySelector('span').textContent = mark;
        chip.querySelector('strong').textContent = name;
        const remove = chip.querySelector('[data-skip-remove]');
        remove.dataset.skipRemove = String(index);
        remove.setAttribute('aria-label', `Remove ${name}`);
        const note = chip.querySelector('small');
        note.textContent = match === false ? `${name} matches nothing on your Git server. Check the spelling.` : match === null ? 'Name check unavailable.' : '';
        note.hidden = !note.textContent;
        return chip;
      }));
    }
    async function openSkipModal(bucketName, binding = state.binding) {
      const bucket = bucketFor(bucketName), manager = bucket?.managers?.forgejo;
      if (!bucket || !bucketWritable(bucket) || !canRewriteConfig(binding) || !Array.isArray(manager?.skip)) { closeModal('skip', binding); return; }
      state.skipBucket = bucketName;
      state.skipDraft = [...manager.skip];
      state.skipBaseline = [...manager.skip];
      state.skipChecks = new Map(state.skipDraft.map(name => [name, undefined]));
      const add = root(binding)?.querySelector('[data-backups-modal="skip"] [data-skip-add]'); if (add) add.disabled = false;
      renderSkipChips(binding);
      await scaffoldRegistry.run(binding, 'backblaze-skip-open-checks', async context => {
        for (const name of state.skipDraft) {
          if (!context.current() || !current(binding) || state.skipBucket !== bucketName) return false;
          try {
            const body = await readJson(context, '/api/backups/skip-check', { name });
            if (!context.current() || !current(binding) || state.skipBucket !== bucketName) return false;
            if (isRecord(body) && body.ok !== false && body.name === name && typeof body.matches === 'boolean') state.skipChecks.set(name, body.matches);
            else state.skipChecks.set(name, null);
          } catch (_) { state.skipChecks.set(name, null); }
          renderSkipChips(binding);
        }
        return true;
      }, { slots: [], timeoutMs: 20000, slowMs: 1500, retry: false, onFailure: () => {
        if (!current(binding) || state.skipBucket !== bucketName) return;
        state.skipDraft.forEach(name => { if (state.skipChecks.get(name) === undefined) state.skipChecks.set(name, null); });
        renderSkipChips(binding);
      } });
    }
    function scheduleBaseFromData() {
      const nas = jobs().find(job => job.schedule_id === 'nas-sync' || job.kind === 'nas');
      const scheduled = jobs().filter(job => isRecord(job.pid2?.schedule));
      const paused = isRecord(nas?.pid2?.schedule?.paused);
      const on = nas?.pid2?.schedule?.enabled === true;
      const source = scheduled.find(job => job === nas && isRecord(job.pid2.schedule.calendar)) || scheduled.find(job => isRecord(job.pid2.schedule.calendar));
      const calendar = source?.pid2?.schedule?.calendar;
      let time = typeof calendar?.time === 'string' && /^(?:[01]\d|2[0-3]):[0-5]\d$/.test(calendar.time) ? calendar.time : scheduled.length ? '' : '02:00';
      let weekday = typeof calendar?.weekday === 'string' ? calendar.weekday : 'Mon';
      if (time && source && source !== nas) ({ time, weekday } = addMinutes(time, -1, weekday));
      const frequency = scheduled.length && scheduled.every(job => job.pid2.schedule.enabled !== true) ? 'manual' :
        isRecord(calendar) && ['daily', 'weekly'].includes(calendar.frequency) ? calendar.frequency : '';
      return { frequency, time, weekday, on, paused, nasPresent: Boolean(nas) };
    }
    function addMinutes(time, delta, weekday = 'Mon') {
      const match = /^(\d{2}):(\d{2})$/.exec(String(time || ''));
      if (!match) return { time: '02:00', weekday };
      let total = Number(match[1]) * 60 + Number(match[2]) + delta;
      let dayShift = Math.floor(total / 1440);
      total = ((total % 1440) + 1440) % 1440;
      const days = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
      let index = Math.max(0, days.indexOf(weekday));
      index = (index + dayShift + 7) % 7;
      return { time: `${String(Math.floor(total / 60)).padStart(2, '0')}:${String(total % 60).padStart(2, '0')}`, weekday: days[index] };
    }
    function renderScheduleOrder(binding = state.binding) {
      const order = el('[data-schedule-order]', binding);
      if (!order) return;
      const frequency = el('[data-schedule-frequency]', binding)?.value || '';
      const time = el('[data-schedule-time]', binding)?.value || '';
      const weekday = el('[data-schedule-day]', binding)?.selectedOptions?.[0]?.textContent || 'Monday';
      const nasPresent = driveCopySchedulable();
      const lines = [];
      if (nasPresent) lines.push('<li>Backup drives: mirror the main drive to each backup drive</li>');
      buckets().forEach(bucket => lines.push(`<li>Off-site: ${esc(bucket.bucket)} at Backblaze B2</li>`));
      const when = !frequency ? 'Choose when backups run' : frequency === 'manual' ? 'Only when I press Sync' : frequency === 'weekly' ? `Once a week on ${esc(weekday)}${time ? ` at ${esc(time)}` : ''}` : `Each day${time ? ` at ${esc(time)}` : ''}`;
      order.innerHTML = `<p>${when}${lines.length ? ', in this order:' : '.'}</p>${lines.length ? `<ol>${lines.join('')}</ol>` : ''}`;
    }
    function renderScheduleForm(binding = state.binding, initialize = true) {
      const base = scheduleBaseFromData();
      const paused = el('[data-schedule-paused]', binding);
      if (paused) paused.hidden = !base.paused;
      const on = el('[data-schedule-on] input', binding);
      const frequency = el('[data-schedule-frequency]', binding);
      const time = el('[data-schedule-time]', binding);
      const day = el('[data-schedule-day]', binding);
      if (initialize) {
        if (on) on.checked = base.on;
        if (frequency) frequency.value = base.frequency;
        if (time) time.value = base.time;
        if (day) day.value = base.weekday;
        state.scheduleOpened = { frequency: frequency?.value || '', time: time?.value || '', weekday: day?.value || '', on: on?.checked === true };
        state.schedulePausedAtOpen = jobs().find(job => job.schedule_id === 'nas-sync' || job.kind === 'nas')?.pid2?.schedule?.paused || null;
      }
      const selected = frequency?.value || '';
      const timeWrap = time?.closest('label'); if (timeWrap) timeWrap.hidden = selected === 'manual';
      const dayWrap = el('[data-schedule-day-wrap]', binding); if (dayWrap) dayWrap.hidden = selected !== 'weekly';
      renderScheduleOrder(binding);
      modalResult('schedule', state.statusStale ? 'Current schedule details are unavailable; saving is disabled.' : '', binding);
      const save = root(binding)?.querySelector('[data-backups-modal="schedule"] [data-schedule-save]');
      const hasSchedule = buckets().length > 0 || driveCopySchedulable();
      const values = { frequency: selected, time: time?.value || '', weekday: day?.value || '', on: on?.checked === true };
      if (save) save.disabled = !canUse(binding) || !hasSchedule || !state.scheduleBaseline || !selected || stable(values) === stable(state.scheduleOpened);
    }
    async function openScheduleModal(binding = state.binding) {
      state.scheduleBaseline = null;
      renderScheduleForm(binding);
      try {
        await refreshStatus(binding);
        if (current(binding) && state.activeModal === 'schedule') {
          state.scheduleBaseline = scheduleSnapshot(jobs());
          renderScheduleForm(binding);
        }
      } catch (_) { if (current(binding)) { state.statusStale = true; renderScheduleForm(binding); } }
    }
    function renderSnapshotRows(rows, binding = state.binding) {
      const host = el('[data-snapshots-result]', binding); if (!host) return;
      if (!rows.length) { host.textContent = 'No stored copies were returned.'; return; }
      host.innerHTML = `<ul class="backup-snapshot-list">${rows.map(row => `<li class="ui-setting-row ui-setting-row--ruled ui-setting-row--inline"><strong>Stored copy</strong><span>${esc(formatDate(row.time, 'Date unavailable'))}</span><span>${esc(row.status || 'Available')}</span></li>`).join('')}</ul>`;
    }
    async function listSnapshotsAfterYes(binding = state.binding) {
      const ledger = backupModal('ledger', binding), opening = state.ledgerOpening;
      const stillOpen = () => current(binding) && ledger?.open && state.ledgerOpening === opening;
      if (!stillOpen() || state.activeModal !== 'confirm' || !backupModal('confirm', binding)?.open) return;
      const bucket = el('[data-snapshot-bucket]', binding)?.value;
      if (!bucket || !bucketFor(bucket)) { modalResult('ledger', 'Choose an off-site copy first.', binding); return; }
      closeModal('confirm', binding);
      const result = el('[data-snapshots-result]', binding); if (result) result.textContent = 'Asking Backblaze to list stored copies…';
      const ask = el('[data-snapshots-ask]', binding); if (ask) ask.disabled = true;
      const controller = actionController(binding);
      try {
        const body = await getJson(`/api/backblaze/snapshots?bucket=${encodeURIComponent(bucket)}`, { signal: controller.signal }, binding);
        if (!stillOpen()) return;
        if (body?.ok !== true || !Array.isArray(body.snapshots)) throw new Error(body?.reason || 'Stored copies could not be listed');
        state.snapshots = body.snapshots.filter(isRecord).map(row => ({ time: row.time, status: row.status }));
        renderSnapshotRows(state.snapshots, binding);
      } catch (_) { if (stillOpen() && result) result.textContent = 'Stored copies could not be listed.'; }
      finally { actions.delete(controller); if (stillOpen() && ask) ask.disabled = false; }
    }
    async function ensureFreshConfig(bucket, binding, signal = null) {
      const body = await getJson('/api/backblaze/status', { signal }, binding);
      if (!current(binding) || body?.ok === false) throw new Error('The current configuration could not be read. No changes were saved.');
      const fresh = projectStatus(body), freshBucket = fresh.buckets.find(row => row.bucket === bucket.bucket);
      const baseline = configRow(bucket);
      const currentRow = configRow(freshBucket);
      if (!currentRow || stable(currentRow) !== stable(baseline)) {
        applyStatus(fresh); renderMain(binding);
        throw new Error('This copy changed elsewhere. The view was refreshed; review it before saving again.');
      }
      return { expected: baseline, fresh: freshBucket };
    }
    async function saveBucketConfig(bucketName, edit, binding = state.binding) {
      const bucket = bucketFor(bucketName);
      if (!bucket || !canRewriteConfig(binding) || !bucketWritable(bucket)) return false;
      const generation = state.binding;
      const controller = actionController(binding);
      try {
        const { expected, fresh } = await ensureFreshConfig(bucket, binding, controller.signal);
        if (!current(binding) || generation !== state.binding) return false;
        const edited = configRow(fresh);
        edit(edited);
        const body = await getJson('/api/backblaze/config', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ buckets: [edited], expected: [expected] }), signal: controller.signal }, binding);
        if (!current(binding)) return false;
        if (body?.ok !== true) throw new Error(body?.reason || 'Configuration could not be saved');
        await loadMain(binding);
        return true;
      } finally { actions.delete(controller); }
    }
    async function saveSkipNames(binding = state.binding) {
      const bucketName = state.skipBucket;
      const input = el('[data-skip-input]', binding);
      const raw = input?.value.trim() || '';
      if (!bucketName || !canRewriteConfig(binding)) return;
      if (!validSkip(raw)) { modalResult('skip', 'Use letters, numbers, hyphen, underscore, or period; one optional slash separates owner and repository.', binding); showBackupToast('Enter a valid name to skip.', 'error', binding); return; }
      if (state.skipDraft.some(name => name.toLowerCase() === raw.toLowerCase())) { modalResult('skip', 'That name is already in the list.', binding); showBackupToast('That name is already in the skip list.', 'error', binding); return; }
      const add = root(binding)?.querySelector('[data-backups-modal="skip"] [data-skip-add]'); if (add) add.disabled = true;
      try {
        const matches = await checkSkipName(raw, binding);
        if (!current(binding) || state.skipBucket !== bucketName) return;
        state.skipDraft.push(raw); state.skipChecks.set(raw, matches); if (input) input.value = '';
        renderSkipChips(binding); modalResult('skip', '', binding);
      } finally { if (add && current(binding) && state.skipBucket === bucketName) add.disabled = false; }
    }
    async function commitSkipNames(binding = state.binding) {
      const bucketName = state.skipBucket;
      if (!bucketName || !canRewriteConfig(binding)) return;
      const input = el('[data-skip-input]', binding), raw = input?.value.trim() || '';
      if (raw && !validSkip(raw)) { modalResult('skip', 'Use letters, numbers, hyphen, underscore, or period; one optional slash separates owner and repository.', binding); showBackupToast('Enter a valid name to skip.', 'error', binding); return; }
      if (raw && state.skipDraft.some(name => name.toLowerCase() === raw.toLowerCase())) { modalResult('skip', 'That name is already in the list.', binding); showBackupToast('That name is already in the skip list.', 'error', binding); return; }
      if (raw) { state.skipDraft.push(raw); state.skipChecks.set(raw, undefined); input.value = ''; renderSkipChips(binding); }
      const save = root(binding)?.querySelector('[data-backups-modal="skip"] [data-skip-save]'); if (save) { save.disabled = true; save.dataset.saving = 'true'; }
      try {
        const ok = await saveBucketConfig(bucketName, edited => {
          edited.managers = { ...edited.managers, forgejo: { ...edited.managers.forgejo, skip: [...state.skipDraft] } };
        }, binding);
        if (ok && current(binding)) { closeModal('skip', binding); setMainResult('Skip names saved.', binding); showBackupToast('Skip names saved.', 'success', binding); }
        else if (current(binding)) { modalResult('skip', 'Skip names could not be saved.', binding); showBackupToast('Skip names could not be saved.', 'error', binding); }
      } catch (error) { if (current(binding)) { modalResult('skip', error.message || 'Skip names could not be saved.', binding); showBackupToast('Skip names could not be saved.', 'error', binding); } }
      finally { if (save && current(binding)) { delete save.dataset.saving; renderSkipChips(binding); } }
    }
    async function commitFolders(binding = state.binding) {
      const bucketName = state.folderBucket, bucket = bucketFor(bucketName);
      if (!bucketName || !bucket || !canRewriteConfig(binding)) return;
      const save = root(binding)?.querySelector('[data-backups-modal="folders"] [data-folder-save]'); if (save) save.disabled = true;
      try {
        const preflight = actionController(binding);
        let freshBody;
        try { freshBody = await getJson('/api/backblaze/status', { signal: preflight.signal }, binding); }
        finally { actions.delete(preflight); }
        if (!current(binding) || freshBody?.ok === false) throw new Error('The current configuration could not be read. No changes were saved.');
        const fresh = projectStatus(freshBody), freshBucket = fresh.buckets.find(row => row.bucket === bucketName);
        const currentPaths = Array.isArray(freshBucket?.items) ? freshBucket.items.map(item => item.path) : null;
        if (!currentPaths || stable([...currentPaths].sort()) !== stable([...state.folderBaseline].sort())) {
          applyStatus(fresh); renderMain(binding);
          throw new Error('This copy changed elsewhere. The view was refreshed; review it before saving again.');
        }
        const desired = [...state.folderDraft];
        const remove = state.folderBaseline.filter(path => !state.folderDraft.has(path));
        const add = desired.filter(path => !state.folderBaseline.includes(path));
        for (const [method, paths] of [['DELETE', remove], ['POST', add]]) {
          for (const path of paths) {
            if (!current(binding) || state.folderBucket !== bucketName) return;
            const controller = actionController(binding);
            try {
              const body = await getJson(`/api/backblaze/buckets/${encodeURIComponent(bucketName)}/items`, { method, headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ path }), signal: controller.signal }, binding);
              if (!current(binding) || body?.ok !== true) throw new Error(body?.reason || 'Folder selection could not be saved');
            } finally { actions.delete(controller); }
          }
        }
        await loadMain(binding);
        if (current(binding)) { closeModal('folders', binding); setMainResult('Folders saved.', binding); showBackupToast('Folders saved.', 'success', binding); }
      } catch (error) { if (current(binding)) { modalResult('folders', error.message || 'Folders could not be saved.', binding); showBackupToast('Folders could not be saved.', 'error', binding); } }
      finally { if (save && current(binding)) save.disabled = false; }
    }
    function schedulePayload(id, frequency, time, weekday, enabled) {
      const payload = { action: 'schedule-save', schedule_id: id, frequency, enabled, timestamp: new Date().toISOString() };
      if (frequency !== 'manual') { payload.time = time; if (frequency === 'weekly') payload.weekday = weekday; }
      return payload;
    }
    async function saveSchedule(binding = state.binding) {
      if (!canUse(binding) || !state.scheduleBaseline) return;
      const frequency = el('[data-schedule-frequency]', binding)?.value || '';
      if (!frequency) { modalResult('schedule', 'Choose when backups run.', binding); showBackupToast('Choose when backups run.', 'error', binding); return; }
      const time = el('[data-schedule-time]', binding)?.value || '';
      if (frequency !== 'manual' && !/^(?:[01]\d|2[0-3]):[0-5]\d$/.test(time)) { modalResult('schedule', 'Choose a valid time.', binding); showBackupToast('Choose a valid backup time.', 'error', binding); return; }
      const weekday = el('[data-schedule-day]', binding)?.value || 'Mon';
      const nas = jobs().find(job => job.schedule_id === 'nas-sync' || job.kind === 'nas');
      const on = el('[data-schedule-on] input', binding)?.checked === true;
      const save = root(binding)?.querySelector('[data-backups-modal="schedule"] [data-schedule-save]'); if (save) save.disabled = true;
      const controller = actionController(binding);
      try {
        const freshBody = await getJson('/api/backblaze/status', { signal: controller.signal }, binding);
        if (!current(binding) || freshBody?.ok === false) throw new Error('Current schedules could not be read. Nothing was changed.');
        const fresh = projectStatus(freshBody);
        const freshPaused = fresh.jobs.find(job => job.schedule_id === 'nas-sync' || job.kind === 'nas')?.pid2?.schedule?.paused || null;
        if (stable(scheduleSnapshot(fresh.jobs)) !== stable(state.scheduleBaseline) || stable(freshPaused) !== stable(state.schedulePausedAtOpen)) {
          applyStatus(fresh); renderMain(binding); renderScheduleForm(binding);
          throw new Error('A schedule changed elsewhere. Review the current schedule before saving again.');
        }
        if (driveCopySchedulable()) {
          const nasEnabled = frequency !== 'manual' && (isRecord(nas?.pid2?.schedule?.paused) ? on : true);
          const body = await getJson('/api/backblaze/run', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(schedulePayload('nas-sync', frequency, time, weekday, nasEnabled)), signal: controller.signal }, binding);
          if (!current(binding) || body?.ok !== true) throw new Error(body?.reason || 'The drive schedule could not be saved.');
        }
        const later = addMinutes(time, 1, weekday);
        for (const bucket of buckets()) {
          const id = scheduleForBucket(bucket.bucket)?.schedule_id || `backblaze-${bucket.bucket}`;
          const enabled = frequency !== 'manual';
          const body = await getJson('/api/backblaze/run', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(schedulePayload(id, frequency, later.time, later.weekday, enabled)), signal: controller.signal }, binding);
          if (!current(binding) || body?.ok !== true) throw new Error(body?.reason || `The schedule for ${bucket.bucket} could not be saved.`);
        }
        if (current(binding)) { closeModal('schedule', binding); setMainResult('Schedule saved.', binding); showBackupToast('Backup schedule saved.', 'success', binding); await loadMain(binding); }
      } catch (error) { if (current(binding)) { modalResult('schedule', error.message || 'Schedule could not be saved.', binding); showBackupToast('Backup schedule could not be saved.', 'error', binding); } }
      finally {
        actions.delete(controller);
        if (save && current(binding)) {
          const values = { frequency: el('[data-schedule-frequency]', binding)?.value || '', time: el('[data-schedule-time]', binding)?.value || '', weekday: el('[data-schedule-day]', binding)?.value || '', on: el('[data-schedule-on] input', binding)?.checked === true };
          save.disabled = !canUse(binding) || !state.scheduleBaseline || !values.frequency || stable(values) === stable(state.scheduleOpened);
        }
      }
    }
    async function runBucket(bucketName, binding = state.binding) {
      if (!canUse(binding) || !bucketFor(bucketName)) return;
      const controller = actionController(binding);
      setMainResult(`Starting the off-site copy to ${bucketName}…`, binding);
      try {
        const body = await getJson('/api/backblaze/run', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ bucket: bucketName }), signal: controller.signal }, binding);
        if (!current(binding)) return;
        if (body?.ok !== true) throw new Error(body?.reason || 'Backup could not be started');
        setMainResult('Off-site copy queued.', binding); showBackupToast('Off-site copy queued.', 'info', binding); await loadMain(binding);
      } catch (error) { if (current(binding)) { setMainResult(error.message || 'Backup could not be started.', binding); showBackupToast('Could not start the off-site copy.', 'error', binding); } }
      finally { actions.delete(controller); }
    }
    async function syncNow(binding = state.binding) {
      if (!canUse(binding)) return;
      const nas = jobs().find(job => job.schedule_id === 'nas-sync' || job.kind === 'nas');
      if (!nas) return;
      const button = el('[data-backups-sync]', binding); if (button) button.disabled = true;
      const controller = actionController(binding);
      try {
        const first = await getJson('/api/backblaze/run', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ schedule_id: 'nas-sync' }), signal: controller.signal }, binding);
        if (!current(binding) || first?.ok !== true) throw new Error(first?.reason || 'Backup drive copy could not be started.');
        for (const bucket of buckets()) {
          const next = await getJson('/api/backblaze/run', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ bucket: bucket.bucket }), signal: controller.signal }, binding);
          if (!current(binding) || next?.ok !== true) throw new Error(next?.reason || `Off-site copy to ${bucket.bucket} could not be started.`);
        }
        if (current(binding)) { setMainResult('Backup drive copy and off-site copies queued in order.', binding); showBackupToast('Backup drive and off-site copies queued in order.', 'info', binding); await loadMain(binding); }
      } catch (error) { if (current(binding)) { setMainResult(error.message || 'Backup sequence could not be started.', binding); showBackupToast('Could not queue the backup sequence.', 'error', binding); } }
      finally { actions.delete(controller); if (current(binding) && button) button.disabled = false; }
    }
    async function addOrUpdateCredentials(binding = state.binding) {
      if (!canRewriteConfig(binding)) return;
      const mode = state.addMode;
      const bucketName = mode === 'update' ? state.editBucket : el('[data-add-bucket]', binding)?.value.trim();
      let keyId = el('[data-add-key]', binding)?.value.trim() || '';
      let applicationKey = el('[data-add-secret]', binding)?.value || '';
      if (!bucketName || !keyId || !applicationKey || (mode === 'update' && !bucketFor(bucketName))) { modalResult('add', 'Enter the bucket and both credentials.', binding); showBackupToast('Enter the bucket name and both credentials.', 'error', binding); return; }
      const submit = el('[data-add-submit]', binding); if (submit) submit.disabled = true;
      const controller = actionController(binding);
      const payload = { bucket: bucketName, keyId, applicationKey };
      scrubAddModal(binding);
      try {
        const body = await getJson('/api/backblaze/buckets', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(payload), signal: controller.signal }, binding);
        applicationKey = '';
        if (!current(binding)) return;
        if (body?.ok !== true) throw new Error(mode === 'update' ? 'Credentials could not be updated.' : 'Off-site copy could not be added.');
        closeModal('add', binding);
        const successMessage = mode === 'update' ? 'Credentials updated.' : 'Off-site copy added.';
        setMainResult(successMessage, binding); showBackupToast(successMessage, 'success', binding); await loadMain(binding);
      } catch (error) { applicationKey = ''; if (current(binding)) { modalResult('add', error.message || 'Off-site copy could not be added.', binding); showBackupToast(mode === 'update' ? 'Credentials could not be updated.' : 'Off-site copy could not be added.', 'error', binding); } }
      finally { applicationKey = ''; keyId = ''; payload.applicationKey = ''; payload.keyId = ''; actions.delete(controller); if (current(binding) && submit) submit.disabled = false; }
    }
    async function verifyBucket(bucketName, binding = state.binding) {
      if (!canUse(binding) || !bucketFor(bucketName)) return;
      const controller = actionController(binding);
      setMainResult(`Checking the connection for ${bucketName}…`, binding);
      try {
        const body = await getJson(`/api/backblaze/buckets/${encodeURIComponent(bucketName)}/verify`, { method: 'POST', signal: controller.signal }, binding);
        if (!current(binding)) return;
        if (body?.ok !== true) throw new Error(body?.reason || 'Connection check failed.');
        const message = body.connected === true ? 'Connection checked: connected.' : body.connected === false ? 'Connection checked: not connected.' : 'Connection status unavailable.';
        setMainResult(message, binding);
        showBackupToast(body.connected === true ? 'Backblaze connection checked.' : body.connected === false ? 'Backblaze bucket is not connected.' : 'Connection status unavailable.', body.connected === true ? 'success' : 'error', binding);
        await loadMain(binding);
      } catch (error) { if (current(binding)) { setMainResult(error.message || 'Connection check failed.', binding); showBackupToast('Backblaze connection check failed.', 'error', binding); } }
      finally { actions.delete(controller); }
    }
    async function removeBucket(bucketName, binding = state.binding) {
      if (!canRewriteConfig(binding) || !bucketFor(bucketName)) return false;
      const bucket = bucketFor(bucketName);
      const controller = actionController(binding);
      try {
        await ensureFreshConfig(bucket, binding, controller.signal);
        if (!current(binding)) return false;
        const body = await getJson(`/api/backblaze/buckets/${encodeURIComponent(bucketName)}`, { method: 'DELETE', signal: controller.signal }, binding);
        if (!current(binding)) return false;
        if (body?.ok !== true) throw new Error(body?.reason || 'Off-site copy could not be removed.');
        setMainResult('Off-site copy removed.', binding); showBackupToast('Off-site copy removed.', 'success', binding); await loadMain(binding);
        return true;
      } catch (error) { if (current(binding)) { modalResult('bucket-remove', error.message || 'Off-site copy could not be removed.', binding); showBackupToast('Off-site copy could not be removed.', 'error', binding); } return false; }
      finally { actions.delete(controller); }
    }
    function openBucketRemove(bucketName, trigger, binding = state.binding) {
      if (!canRewriteConfig(binding) || !bucketFor(bucketName)) return;
      state.pendingBucketRemoval = bucketName;
      setText('[data-bucket-remove-question]', `Stop backing up to "${bucketName}" from this HomeServer?`, binding);
      modalResult('bucket-remove', '', binding);
      openModal('bucket-remove', trigger, binding);
    }
    async function confirmBucketRemove(binding = state.binding) {
      const bucketName = state.pendingBucketRemoval;
      const modal = backupModal('bucket-remove', binding);
      if (!bucketName || !modal?.open || !canRewriteConfig(binding)) return;
      const confirm = el('[data-bucket-remove-submit]', binding);
      if (confirm) confirm.disabled = true;
      try {
        if (await removeBucket(bucketName, binding) && current(binding)) closeModal('bucket-remove', binding);
      } finally {
        if (current(binding) && modal.open && confirm) confirm.disabled = false;
      }
    }
    async function toggleGitServer(bucketName, checked, binding = state.binding) {
      const bucket = bucketFor(bucketName);
      if (!bucket || !canRewriteConfig(binding) || !bucketWritable(bucket)) return;
      try {
        const ok = await saveBucketConfig(bucketName, edited => { edited.managers = { ...edited.managers, forgejo: { ...edited.managers.forgejo, backblazeBackup: checked } }; }, binding);
        if (current(binding)) {
          setMainResult(ok ? 'Git server inclusion saved.' : 'Git server inclusion could not be saved.', binding);
          showBackupToast(ok ? 'Git server inclusion saved.' : 'Git server inclusion could not be saved.', ok ? 'success' : 'error', binding);
        }
      } catch (error) { if (current(binding)) { renderOffsiteCards(binding); setMainResult(error.message || 'Git server inclusion could not be saved.', binding); showBackupToast('Git server inclusion could not be saved.', 'error', binding); } }
    }
    function openAddUpdate(bucketName, binding = state.binding) {
      if (!canRewriteConfig(binding)) return;
      openModal('add', null, binding);
      resetAddModal('update', bucketName, binding);
    }
    function snapshotScheduleChanged(data) {
      return stable(scheduleSnapshot(data.jobs)) !== stable(state.scheduleBaseline || []);
    }
    function openFolderChild(path, binding = state.binding) {
      if (!safeMainDrivePath(path) || path === '/mnt/nas') return;
      void loadFolders(path, binding);
    }
    function pairMessage(signal, name) {
      const messages = {
        'nas-main-size-unknown': 'Plug in your NAS first.',
        'backup-pair-invalid': 'That did not look right. Try again.',
        'backup-pair-box-pin-required': `Type ${name}'s PIN.`,
        'pin-required': `Type ${name}'s PIN.`,
        'backup-pair-already-accepted': `${name} is already paired.`,
        'backup-pair-alert-failed': `${name} could not be asked. Try again.`,
        'backup-pair-unavailable': 'The list of boxes is not available right now.',
        'backup-pair-inlet-name-invalid': "That box's name cannot be used. Rename it and try again.",
        'exousia-pin-wrong': "This HomeServer's PIN isn't right.",
        'backup-pair-box-pin-wrong': `${name}'s PIN isn't right.`,
        'backup-pair-box-unreachable': `${name} didn't answer.`,
        'backup-pair-inlet-name-taken': 'Another box already uses that name.',
        'backup-copy-night-running': "Tonight's backup is running. Try again when it's done.",
        'pid2-schedule-fire-running': `${name} is already copying.`,
        'pin-inlet-missing': `This HomeServer no longer holds ${name}'s PIN. Remove it and pair again.`
      };
      return messages[signal] || 'Request unavailable.';
    }
    function pairStep(step, binding) {
      if (pairPoll !== null) clearInterval(pairPoll); pairPoll = null;
      const names = ['pick', 'pin', 'wait', 'done'];
      const selectors = ['[data-pair-picker-step]', '[data-pair-pin-step]', '[data-pair-wait-step]', '[data-pair-done-step]'];
      selectors.forEach((selector, index) => { const node = el(selector, binding); if (node) node.hidden = names[index] !== step; });
      root(binding)?.querySelectorAll('[data-pair-steps] [data-step-id]').forEach(node => {
        const index = names.indexOf(node.dataset.stepId), active = names.indexOf(step);
        node.dataset.stepState = index < active ? 'done' : index === active ? 'active' : 'pending';
      });
    }
    async function checkPairAcceptance(binding, epoch) {
      const pair = state.selectedPair, modal = backupModal('pair-ask', binding);
      if (!pair || !modal?.open || epoch !== pairEpoch || !current(binding) || pairChecking === epoch) return;
      pairChecking = epoch;
      try {
        await refreshPairs(binding);
        if (!modal.open || epoch !== pairEpoch || !current(binding)) return;
        const accepted = state.pairs.find(row => String(row.mac || '').toLowerCase() === String(pair.mac).toLowerCase() && row.state === 'accepted');
        if (accepted) {
          state.selectedPair = accepted; pairStep('done', binding);
          setText('[data-pair-done-message]', `${accepted.hostname || pair.hostname || pair.mac} is now in your backup pool.`, binding);
          if (pairAcceptedToastEpoch !== epoch) { pairAcceptedToastEpoch = epoch; showBackupToast('Backup box paired.', 'success', binding); }
          void loadBoxDrives(binding);
        }
      } catch (_) { if (modal.open && epoch === pairEpoch && current(binding)) modalResult('pair-ask', 'Could not check the request. Still waiting for another check.', binding); }
      finally { if (pairChecking === epoch) pairChecking = null; }
    }
    function waitForPair(pair, binding, epoch) {
      pairStep('wait', binding);
      setText('[data-pair-wait-message]', `Switch to ${pair.hostname || pair.mac} and press Yes.`, binding);
      pairPoll = setInterval(() => void checkPairAcceptance(binding, epoch), 2500);
      void checkPairAcceptance(binding, epoch);
    }
    async function reconcilePairAsk(pair, binding, epoch, message) {
      const reads = await Promise.allSettled([loadBoxDrives(binding, true), getJson('/api/backups/box-drives-verify', {method:'POST'}, binding), refreshPairs(binding)]);
      if (!current(binding) || epoch !== pairEpoch || !backupModal('pair-ask', binding)?.open) return;
      const observed = reads[2].status === 'fulfilled' && state.pairs.find(row => String(row.mac || '').toLowerCase() === String(pair.mac).toLowerCase());
      if (observed?.state === 'accepted') {
        state.selectedPair = observed; pairStep('done', binding);
        setText('[data-pair-done-message]', `${observed.hostname || pair.hostname || pair.mac} is now in your backup pool.`, binding);
        if (pairAcceptedToastEpoch !== epoch) { pairAcceptedToastEpoch = epoch; showBackupToast('Backup box paired.', 'success', binding); }
        void loadBoxDrives(binding);
      } else if (observed?.state === 'asked') {
        waitForPair(pair, binding, epoch);
        showBackupToast('Pair request sent. Waiting for the other box.', 'info', binding);
      } else {
        modalResult('pair-ask', reads.some(read => read.status === 'rejected') || reads[0].value !== true || reads[1].value?.ok === false ? 'Could not confirm the request. Check again before retrying.' : message, binding);
        showBackupToast('Could not send the pair request.', 'error', binding);
      }
    }
    function showPairPicker(binding) {
      state.selectedPair = null;
      el('[data-pair-ask-pin]', binding).value = '';
      setText('[data-pair-ask-drive]', '', binding);
      modalResult('pair-ask', '', binding);
      pairStep('pick', binding);
    }
    function openPairPicker(button, binding) {
      if (!current(binding) || !roleAuthorized() || state.pairActing) return;
      openModal('pair-ask', button, binding);
      void scanPairCandidates(binding);
    }
    function unavailablePairReason(box) {
      const { verify, card, hostname, mac, model, size, tooSmall } = box;
      const name = hostname || mac;
      if (verify?.legit === true && tooSmall) return `${model} · ${size} · smaller than your main drive`;
      switch (verify?.firstMissingSignal) {
        case 'backup-drive-locked': return `Backup drive is locked — unlock it on ${name} first`;
        case 'backup-drive-not-mounted-rw': return `Backup drive is not mounted read-write on ${name}`;
        case 'backup-drive-partlabel-mismatch':
        case 'backup-drive-not-luks2':
        case 'backup-drive-not-xfs': return `USB drive not prepared in NAS format — prepare it on ${name} first`;
        default: return Array.isArray(card?.candidates) && card.candidates.length > 0
          ? `USB drive not prepared — prepare it on ${name} first`
          : 'No USB drive plugged in';
      }
    }
    async function scanPairCandidates(binding, userRequested = false) {
      if (!current(binding) || !roleAuthorized() || state.activeModal !== 'pair-ask' || state.pairActing || (pairScan && !pairScan.signal.aborted)) return;
      showPairPicker(binding);
      state.boxCandidates = [];
      const host = el('[data-pair-candidates]', binding);
      const refresh = el('[data-pair-refresh-picker]', binding);
      const noAnswer = 'No other device answered. Check that it is on and connected to your network, then try again.';
      host.textContent = 'Checking for other devices…';
      refresh.disabled = true;
      const controller = actionController(binding);
      pairScan = controller;
      const stillScanning = () => current(binding) && roleAuthorized() && state.activeModal === 'pair-ask' && !controller.signal.aborted;
      try {
        const init = { method: 'POST', signal: controller.signal };
        const [verification, driveCards, pairs] = await Promise.allSettled([
          getJson('/api/backups/box-drives-verify', init, binding),
          getJson('/api/backups/box-drives', init, binding),
          refreshPairs(binding, controller)
        ]);
        if (!stillScanning()) return;
        if (pairs.status !== 'fulfilled') {
          host.textContent = 'The list of boxes is not available right now.';
          if (userRequested) showBackupToast('Could not scan for backup drives.', 'error', binding);
          return;
        }
        const road = result => result.status === 'fulfilled' && result.value?.ok !== false && Array.isArray(result.value?.answers) ? result.value : null;
        const sources = [['verify', road(verification)], ['card', road(driveCards)]];
        const own = new Set(sources.map(([, body]) => body?.seat?.mac).filter(mac => typeof mac === 'string' && mac).map(mac => mac.toLowerCase()));
        if (!own.size) { host.textContent = noAnswer; if (userRequested) showBackupToast('No other device answered the backup-drive scan.', 'error', binding); return; }
        const occupied = new Set(state.pairs.filter(pair => !isFolderOnlyPair(pair)).map(pair => String(pair.mac || '').toLowerCase()));
        const byMac = new Map();
        for (const [kind, body] of sources) {
          for (const row of body?.answers ?? []) {
            if (typeof row?.mac !== 'string' || !row.mac || !isRecord(row.answer)) continue;
            const key = row.mac.toLowerCase();
            if (own.has(key) || occupied.has(key)) continue;
            const box = byMac.get(key) || { mac: row.mac };
            if (!box.hostname && typeof row.hostname === 'string') box.hostname = row.hostname;
            box[kind] = row.answer;
            byMac.set(key, box);
          }
        }
        const mainSize = Number(state.drives.find(drive => drive.role === 'main' && drive.present === true)?.sizeBytes);
        state.boxCandidates = [...byMac.values()].map(box => {
          const verify = box.verify;
          const sizeBytes = Number(verify?.sizeBytes);
          const tooSmall = mainSize > 0 && sizeBytes > 0 && sizeBytes < mainSize * 0.9667;
          const ready = verify?.ok === true && verify?.legit === true && !tooSmall;
          return { ...box, ready, tooSmall, model: verify?.model || 'Model unavailable', size: formatBytes(verify?.sizeBytes) };
        }).sort((left, right) => Number(right.ready) - Number(left.ready));
        if (!state.boxCandidates.length) { host.textContent = noAnswer; if (userRequested) showBackupToast('No other backup drives were found.', 'info', binding); return; }
        host.replaceChildren(...state.boxCandidates.map(box => {
          const row = document.createElement('div');
          if (!box.ready) row.className = 'backup-muted';
          row.innerHTML = `<strong>${esc(box.hostname || box.mac)}</strong> `;
          const button = box.ready
            ? cloneBackupButton(binding, 'secondary', `${box.model} · ${box.size} · Ready`, {'data-pair-choose': box.mac})
            : cloneBackupButton(binding, 'secondary', unavailablePairReason(box), {}, true);
          row.append(button);
          return row;
        }));
        if (userRequested) showBackupToast('Backup-drive scan complete.', 'success', binding);
      } catch (_) {
        if (stillScanning()) {
          host.textContent = noAnswer;
          if (userRequested) showBackupToast('Could not scan for backup drives.', 'error', binding);
        }
      } finally {
        actions.delete(controller);
        if (pairScan === controller) { pairScan = null; refresh.disabled = false; }
      }
    }
    function choosePair(mac, binding) {
      if (!current(binding) || !roleAuthorized() || state.activeModal !== 'pair-ask' || state.pairActing) return;
      const box = state.boxCandidates.find(row => row.mac === mac);
      if (box?.ready !== true || state.pairs.some(pair => !isFolderOnlyPair(pair) && String(pair.mac || '').toLowerCase() === mac.toLowerCase())) return;
      state.selectedPair = box;
      const name = box.hostname || box.mac;
      setText('[data-pair-ask-drive]', `${name} · ${box.model} · ${box.size}`, binding);
      pairStep('pin', binding);
      setText('[data-pair-ask-label]', `Type ${name}'s PIN`, binding);
      setText('[data-pair-ask-submit]', `Ask ${name}`, binding);
      el('[data-pair-ask-pin]', binding)?.focus();
    }
    async function askPair(binding) {
      const pair = state.selectedPair, field = el('[data-pair-ask-pin]', binding);
      if (!pair || !field || state.pairActing || !current(binding) || !roleAuthorized()) { if (field) field.value = ''; return; }
      let boxPin = field.value; field.value = '';
      const name = pair.hostname || pair.mac;
      if (!boxPin) { modalResult('pair-ask', `Type ${name}'s PIN.`, binding); showBackupToast('Enter the other box’s PIN.', 'error', binding); return; }
      state.pairActing = true;
      const submit = el('[data-pair-ask-submit]', binding); if (submit) submit.disabled = true;
      const controller = actionController(binding);
      const epoch = pairEpoch;
      try {
        const body = await getJson('/api/backups/pairs/ask', {method:'POST', headers:{'Content-Type':'application/json'}, body:JSON.stringify({mac:pair.mac, boxPin}), signal:controller.signal}, binding);
        boxPin = ''; field.value = '';
        if (!current(binding) || epoch !== pairEpoch || !backupModal('pair-ask', binding)?.open) return;
        if (body?.ok === true) {
          showBackupToast('Pair request sent. Waiting for the other box.', 'info', binding);
          waitForPair(pair, binding, epoch);
        } else {
          await reconcilePairAsk(pair, binding, epoch, pairMessage(body?.signal ?? body?.firstMissingSignal, name));
        }
      } catch (_) {
        await reconcilePairAsk(pair, binding, epoch, 'Request unavailable.');
      }
      finally { boxPin = ''; field.value = ''; state.pairActing = false; if (submit) submit.disabled = false; actions.delete(controller); }
    }
    function openPair(kind, button, binding) {
      if (!current(binding) || !roleAuthorized()) return;
      const mac = button.dataset.pairCancel || button.dataset.pairRemove;
      const expected = button.dataset.pairCancel ? 'asked' : 'accepted';
      const pair = state.pairs.find(row => row.mac === mac && row.state === expected);
      if (!pair) return;
      state.selectedPair = pair;
      const question = pair.state === 'asked' ? `Stop asking ${pair.hostname || pair.mac} to hold a backup drive?`
        : isFolderOnlyPair(pair) ? `Stop saving folders from ${pair.hostname || pair.mac} to this HomeServer?`
        : `Stop backing up to ${pair.hostname || 'Box'}'s drive? The copies already on it stay there.`;
      setText('[data-pair-remove-question]', question, binding);
      openModal(kind, button, binding);
    }
    async function pairAct(kind, pair, binding = state.binding) {
      if (!pair || state.pairActing || !current(binding) || !roleAuthorized()) return;
      const managingRemoval = kind === 'revoke' && state.activeModal === 'pair-manage' && backupModal('pair-manage', binding)?.open && pair.mac === managedMac;
      state.pairActing = true;
      const controller = actionController(binding);
      try {
        const body = await getJson(`/api/backups/pairs/${kind}`, {method:'POST', headers:{'Content-Type':'application/json'}, body:JSON.stringify({mac:pair.mac}), signal:controller.signal}, binding);
        if (!current(binding)) return;
        const ok = body?.ok === true && (kind !== 'copy-now' || body.state === 'Queued');
        const cancelAsk = kind === 'revoke' && pair.state === 'asked';
        const message = ok ? (kind === 'copy-now' ? `Copy started on ${pair.hostname || 'Box'}.` : pair.state === 'asked' ? `Stopped asking ${pair.hostname || pair.mac}.` : 'Backup box removed.') : pairMessage(body?.signal ?? body?.firstMissingSignal, pair.hostname || 'Box');
        if (ok && kind === 'copy-now') showBackupToast('Copy to the other room queued.', 'info', binding);
        else if (ok && !cancelAsk) showBackupToast('Backup box removed.', 'success', binding);
        else if (!ok && !cancelAsk) showBackupToast(kind === 'copy-now' ? 'Could not start the backup-drive copy.' : 'Could not remove the backup box.', 'error', binding);
        if (kind === 'copy-now') setMainResult(message, binding);
        else if (ok && managingRemoval) { closeModal('pair-manage', binding); setMainResult(message, binding); }
        else if (ok) { closeModal('pair-remove', binding); setMainResult(message, binding); }
        else modalResult(managingRemoval ? 'pair-manage' : 'pair-remove', message, binding);
        try { await refreshPairs(binding); } catch (_) { /* The act already has its own outcome. */ }
      } catch (_) { if (current(binding)) { if (kind === 'copy-now') setMainResult('Request unavailable.', binding); else modalResult(managingRemoval ? 'pair-manage' : 'pair-remove', 'Request unavailable.', binding); if (!(kind === 'revoke' && pair.state === 'asked')) showBackupToast(kind === 'copy-now' ? 'Could not start the backup-drive copy.' : 'Could not remove the backup box.', 'error', binding); } }
      finally { state.pairActing = false; actions.delete(controller); }
    }
    function renderManagedDrive(binding) {
      const pair = state.pairs.find(row => row.mac === managedMac && isAcceptedDrivePair(row));
      if (!pair || !backupModal('pair-manage', binding)?.open) return;
      const drive = state.boxDrives.get(managedMac)?.answer, verify = managedVerify;
      const name = pair.hostname || pair.mac;
      setText('[data-pair-manage-name]', 'Backup drive', binding);
      setText('[data-pair-manage-location]', `In another room · on ${name}`, binding);
      setText('[data-pair-manage-meta]', `Last synced: ${pair.report_outcome ? formatDate(pair.report_at) : 'Not yet'}`, binding);
      const health = el('[data-pair-manage-health] .ui-status-mark', binding);
      if (health) { health.dataset.tone = drive?.health === 'passed' ? 'good' : drive?.health === 'failed' ? 'stopped' : 'idle'; health.querySelector('.ui-status-mark__word').textContent = drive?.health === 'passed' ? 'Healthy' : drive?.health === 'failed' ? 'Failing — replace soon' : 'Not checked yet'; }
      const meter = el('[data-pair-manage-meter]', binding), size = Number(drive?.sizeBytes), used = Number(drive?.usedBytes);
      const sizeKnown = Number.isFinite(size) && size > 0;
      const capacityKnown = sizeKnown && drive?.usedBytes != null && Number.isFinite(used);
      setText('[data-pair-manage-space]', capacityKnown ? `${formatBytes(used)} used · ${formatBytes(Math.max(0, size - used))} free of ${formatBytes(size)}` : sizeKnown ? formatBytes(size) : 'Capacity unavailable', binding);
      if (meter) { meter.hidden = !capacityKnown; if (!meter.hidden) { meter.max = size; meter.value = Math.max(0, Math.min(size, used)); } }
      setText('[data-pair-eject-description]', `Finishes saving on ${name} so you can safely unplug the USB cable without corrupting files.`, binding);
      setText('[data-pair-remove-description]', `Takes ${name} off your backup list. Files already on that drive stay untouched.`, binding);
      const eject = el('[data-pair-eject-row]', binding), copy = el('[data-pair-copy-row]', binding);
      if (eject) eject.hidden = verify?.legit !== true;
      if (copy) copy.hidden = verify?.legit !== true;
    }
    async function readManagedDrive(binding, mac) {
      const controller = actionController(binding);
      try {
        const results = await Promise.allSettled([
          loadBoxDrives(binding),
          getJson('/api/backups/box-drives-verify', {method:'POST', signal:controller.signal}, binding)
        ]);
        if (!current(binding) || managedMac !== mac) return null;
        const body = results[1].status === 'fulfilled' ? results[1].value : null;
        const row = body?.ok !== false && Array.isArray(body?.answers) ? body.answers.find(item => String(item.mac || '').toLowerCase() === mac.toLowerCase()) : null;
        managedVerify = row && !row.signal && isRecord(row.answer) ? row.answer : null;
        renderManagedDrive(binding);
        return results[0].status === 'fulfilled' && results[0].value === true ? managedVerify : null;
      } finally { actions.delete(controller); }
    }
    function openManagedDrive(mac, trigger, binding) {
      const pair = state.pairs.find(row => row.mac === mac && isAcceptedDrivePair(row));
      if (!pair || !current(binding) || !roleAuthorized()) return;
      managedMac = mac; managedVerify = null;
      const confirm = el('[data-pair-eject-confirm-row]', binding); if (confirm) confirm.hidden = true;
      const removeConfirm = el('[data-pair-remove-confirm-row]', binding); if (removeConfirm) removeConfirm.hidden = true;
      openModal('pair-manage', trigger, binding); renderManagedDrive(binding);
      void readManagedDrive(binding, mac);
    }
    async function changeManagedDrive(binding) {
      const mac = managedMac, pair = state.pairs.find(row => row.mac === mac && isAcceptedDrivePair(row));
      if (!pair || !current(binding) || !roleAuthorized() || state.pairActing) return;
      state.pairActing = true; const controller = actionController(binding);
      let body = null;
      try { body = await getJson('/api/backups/box-drives/eject', {method:'POST', headers:{'Content-Type':'application/json'}, body:JSON.stringify({mac}), signal:controller.signal}, binding); }
      catch (_) { body = null; }
      const verify = await readManagedDrive(binding, mac).catch(() => null);
      if (current(binding) && managedMac === mac && backupModal('pair-manage', binding)?.open) {
        const achieved = verify?.ok === true && verify.checks?.partlabel === true && verify.checks?.unlocked === false && verify.checks?.mountedRw === false;
        const signal = body?.answer?.firstMissingSignal || body?.firstMissingSignal || body?.signal || '';
        const name = pair.hostname || pair.mac;
        modalResult('pair-manage', achieved ? 'Drive ejected safely.' : signal === 'backup-drive-passphrase-required' ? `Unlock on ${name}'s Backups screen once to save its password` : 'Could not confirm the drive state. Try again.', binding);
        showBackupToast(achieved ? 'Backup drive ejected safely.' : 'Could not confirm that the backup drive was ejected.', achieved ? 'success' : 'error', binding);
        const confirm = el('[data-pair-eject-confirm-row]', binding); if (confirm) confirm.hidden = true;
      }
      state.pairActing = false; actions.delete(controller);
    }
    async function openLocalDrive(card, binding) {
      if (!current(binding) || !state.drivesReady) return;
      const role = card.dataset.localDriveManage;
      const drives = state.drives.filter(drive => drive.role === (role === 'primary' ? 'main' : 'backup') && drive.present === true);
      const drive = drives[Number(card.dataset.driveIndex)];
      if (!drive || typeof window.CrownOpenLocalDriveModal !== 'function') return;
      const last = newestNasSync(state.summaryRows);
      const opened = await window.CrownOpenLocalDriveModal({role, opener: card, health: drive.health, lastSynced: role === 'backup' ? formatDate(last?.at, 'Not yet') : undefined});
      if (!opened && current(binding)) setMainResult('Drive details are unavailable. Refresh and try again.', binding);
    }
    document.body.addEventListener('submit', event => {
      const form = event.target;
      if (!(form instanceof Element) || !form.matches('[data-pair-pin-form]') || !state.binding || !root(state.binding)?.contains(form)) return;
      event.preventDefault(); void askPair(state.binding);
    });
    document.body.addEventListener('close', event => {
      const binding = state.binding;
      if (event.target === backupModal('pair-ask', binding) && !event.target.open) clearPairAsk(binding);
    }, true);
    document.body.addEventListener('click', event => {
      const target = event.target instanceof Element ? event.target : null;
      const binding = state.binding;
      if (target?.closest('[data-backups-main-retry]')?.closest('[data-pane-panel="backblaze"].active')) {
        event.preventDefault();
        if (roleAuthorized() && admitted()) void loadMain();
        return;
      }
      if (!target || !binding || !root(binding)?.contains(target)) return;
      const localDrive = target.closest('[data-local-drive-manage]');
      if (localDrive) { event.preventDefault(); void openLocalDrive(localDrive, binding); return; }
      const picker = target.closest('[data-pair-open-picker]');
      if (picker) { openPairPicker(picker, binding); return; }
      const refreshPicker = target.closest('[data-pair-refresh-picker]');
      if (refreshPicker) { if (!refreshPicker.disabled) void scanPairCandidates(binding, true); return; }
      const drive = target.closest('[data-pair-choose]');
      if (drive) { if (!drive.disabled) choosePair(drive.dataset.pairChoose, binding); return; }
      if (target.closest('[data-pair-ask-back]')) {
        if (current(binding) && state.activeModal === 'pair-ask' && !state.pairActing) {
          showPairPicker(binding); el('[data-pair-refresh-picker]', binding)?.focus();
        }
        return;
      }
      if (target.closest('[data-pair-cancel-ask]')) { const pair = state.selectedPair; if (pair) { closeModal('pair-ask', binding); void pairAct('revoke', {...pair, state:'asked'}, binding); } return; }
      if (target.closest('[data-pair-done-copy]')) { void pairAct('copy-now', state.selectedPair, binding); return; }
      const manage = target.closest('[data-pair-manage]');
      if (manage) { openManagedDrive(manage.dataset.pairManage, manage, binding); return; }
      if (target.closest('[data-pair-manage-copy]')) { void pairAct('copy-now', state.pairs.find(row => row.mac === managedMac), binding); return; }
      if (target.closest('[data-pair-manage-eject]')) { el('[data-pair-eject-confirm-row]', binding).hidden = false; return; }
      if (target.closest('[data-pair-eject-cancel]')) { el('[data-pair-eject-confirm-row]', binding).hidden = true; return; }
      if (target.closest('[data-pair-eject-confirm]')) { void changeManagedDrive(binding); return; }
      if (target.closest('[data-pair-manage-remove]')) { const confirm = el('[data-pair-remove-confirm-row]', binding); if (confirm) confirm.hidden = false; return; }
      if (target.closest('[data-pair-manage-remove-cancel]')) { const confirm = el('[data-pair-remove-confirm-row]', binding); if (confirm) confirm.hidden = true; return; }
      if (target.closest('[data-pair-manage-remove-confirm]')) { const pair = state.pairs.find(row => row.mac === managedMac && isAcceptedDrivePair(row)); if (pair) void pairAct('revoke', pair, binding); return; }
      if (target.closest('[data-pair-cancel]')) { openPair('pair-remove', target.closest('[data-pair-cancel]'), binding); return; }
      if (target.closest('[data-pair-remove]')) { openPair('pair-remove', target.closest('[data-pair-remove]'), binding); return; }
      if (target.closest('[data-pair-remove-submit]')) { void pairAct('revoke', state.selectedPair, binding); return; }
      if (target.closest('[data-pair-copy]')) { const mac = target.closest('[data-pair-copy]').dataset.pairCopy; void pairAct('copy-now', state.pairs.find(pair => pair.mac === mac && isAcceptedDrivePair(pair)), binding); return; }
      const open = target.closest('[data-backups-open]');
      if (open) { openModal(open.dataset.backupsOpen, open, binding); return; }
      if (target.closest('[data-backups-close]')) {
        const modal = target.closest('[data-backups-modal]'); if (modal) closeModal(modal.dataset.backupsModal, binding); return;
      }
      if (target.closest('[data-backups-sync]')) { void syncNow(binding); return; }
      if (target.closest('[data-settings-toggle]')) {
        const name = target.closest('[data-settings-toggle]').dataset.settingsToggle;
        state.menuBucket = state.menuBucket === name ? null : name; renderOffsiteCards(binding); return;
      }
      if (target.closest('[data-open-skip]')) { openModal('skip', target.closest('[data-open-skip]'), binding); return; }
      if (target.closest('[data-open-folders]')) { openModal('folders', target.closest('[data-open-folders]'), binding); return; }
      if (target.closest('[data-skip-add]')) { void saveSkipNames(binding); return; }
      if (target.closest('[data-skip-remove]')) {
        const index = Number(target.closest('[data-skip-remove]').dataset.skipRemove);
        if (Number.isInteger(index) && index >= 0 && index < state.skipDraft.length) { state.skipChecks.delete(state.skipDraft[index]); state.skipDraft.splice(index, 1); renderSkipChips(binding); }
        return;
      }
      if (target.closest('[data-skip-save]')) { void commitSkipNames(binding); return; }
      if (target.closest('[data-folder-enter]')) { openFolderChild(target.closest('[data-folder-enter]').dataset.folderEnter, binding); return; }
      if (target.closest('[data-folder-up]')) { void loadFolders(nearestFolderPath(state.folderPath), binding); return; }
      if (target.closest('[data-folder-save]')) { void commitFolders(binding); return; }
      if (target.closest('[data-ledger-more]')) { void loadLedgerPage(false, binding); return; }
      if (target.closest('[data-snapshots-ask]')) { openModal('confirm', target.closest('[data-snapshots-ask]'), binding); return; }
      if (target.closest('[data-snapshots-cancel]')) { closeModal('confirm', binding); return; }
      if (target.closest('[data-snapshots-yes]')) { void listSnapshotsAfterYes(binding); return; }
      if (target.closest('[data-add-submit]')) { void addOrUpdateCredentials(binding); return; }
      if (target.closest('[data-schedule-save]')) { void saveSchedule(binding); return; }
      const action = target.closest('[data-bucket-action]');
      if (action) {
        const name = action.dataset.bucket, kind = action.dataset.bucketAction;
        state.menuBucket = null; renderOffsiteCards(binding);
        if (kind === 'run') void runBucket(name, binding);
        if (kind === 'verify') void verifyBucket(name, binding);
        if (kind === 'credentials') openAddUpdate(name, binding);
        if (kind === 'remove') openBucketRemove(name, action, binding);
        return;
      }
      if (target.closest('[data-bucket-remove-submit]')) { void confirmBucketRemove(binding); return; }
    });
    document.body.addEventListener('input', event => {
      const target = event.target, binding = state.binding;
      if (target instanceof Element && target.matches('[data-skip-input]') && binding && current(binding) && root(binding)?.contains(target)) renderSkipChips(binding);
    });
    document.body.addEventListener('change', event => {
      const target = event.target instanceof Element ? event.target : null;
      const binding = state.binding;
      if (!target || !binding || !root(binding)?.contains(target) || !current(binding)) return;
      if (target.matches('[data-git-toggle]')) { void toggleGitServer(target.dataset.gitToggle, target.checked, binding); return; }
      if (target.matches('[data-folder-select]')) {
        const path = target.dataset.folderSelect;
        if (target.checked) state.folderDraft.add(path); else state.folderDraft.delete(path);
        updateFolderSummary(binding); return;
      }
      if (target.matches('[data-ledger-filter]')) { state.ledgerFilter = target.value; renderLedgerRows(binding); return; }
      if (target.matches('[data-snapshot-bucket]')) { const result = el('[data-snapshots-result]', binding); if (result) result.replaceChildren(); return; }
      if (target.matches('[data-schedule-frequency]') || target.matches('[data-schedule-time]') || target.matches('[data-schedule-day]') || target.matches('[data-schedule-on] input')) {
        renderScheduleForm(binding, false); return;
      }
    });
    document.body.addEventListener('keydown', event => {
      const target = event.target instanceof Element ? event.target : null;
      const binding = state.binding;
      if (!target || !binding || !root(binding)?.contains(target)) return;

      if (target.matches('[data-local-drive-manage]') && (event.key === 'Enter' || event.key === ' ')) { event.preventDefault(); void openLocalDrive(target, binding); return; }
      if (event.key === 'Enter' && target.matches('[data-skip-input]')) { event.preventDefault(); void saveSkipNames(binding); }
    });

    function scrubBackblazeProtectedState(pane) { scrubProtectedState(pane); }
    return { hydrateBackblaze };
};
