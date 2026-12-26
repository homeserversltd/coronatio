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
      if (!progressList) return;
      const uploads = Array.from(uploadState.activeUploads.values());
      progressList.hidden = uploads.length === 0;
      progressList.innerHTML = uploads.map(upload => {
        const filename = escapeHtml(upload.filename);
        const displayName = upload.status === 'completed' && upload.renamed && upload.landedFilename ? `${filename} → ${escapeHtml(upload.landedFilename)}` : upload.status === 'completed' && upload.replaced ? `${filename} (replaced)` : filename;
        return `
        <div class="upload-progress ${upload.status}" data-upload-progress="${filename}">
          <div class="upload-header"><span class="status-icon">${uploadStatusIcon(upload.status)}</span><span class="filename">${displayName}</span><button type="button" class="ui-icon-button ui-icon-button--small ui-icon-button--circle ui-icon-button--ghost ui-icon-button--danger" data-upload-remove="${filename}" aria-label="Remove upload">×</button></div>
          <div class="progress-section"><div class="progress-bar-container" role="progressbar" aria-label="${filename}: ${upload.status}" aria-valuemin="0" aria-valuemax="100" aria-valuenow="${upload.progress.toFixed(1)}"><div class="progress-bar" style="width:${upload.progress}%"><span class="progress-text">${upload.progress.toFixed(1)}%</span></div></div><div class="upload-stats"><span class="size">${uploadFormatSize(upload.uploaded)} / ${uploadFormatSize(upload.total)}</span><span class="speed">${upload.speed ? uploadFormatSize(upload.speed) + '/s' : upload.status}</span></div>${upload.error ? `<div class="error-message" role="alert">${escapeHtml(upload.error)}</div>` : ''}</div>
        </div>`;
      }).join('');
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
      if (dialog.id === 'admin-user-keys') clearAdminUserKeysDialog(dialog);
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

    const adminUserKeysPath = '/admit/admin/user-keys';
    const adminServiceCredentialsPath = `${adminUserKeysPath}/service`;
    const adminUserKeysSlotId = 'admin-user-keys-slot';
    const adminUserKeysRequests = new WeakMap();
    const isAdminUserKeysPath = path => path === adminUserKeysPath
      || path === `${adminUserKeysPath}/put` || path === `${adminUserKeysPath}/delete`
      || path === adminServiceCredentialsPath;

    function clearAdminUserKeysDialog(dialog) {
      const slot = dialog.querySelector(`#${adminUserKeysSlotId}`);
      if (!slot) return;
      const request = adminUserKeysRequests.get(slot);
      adminUserKeysRequests.delete(slot);
      slot.querySelectorAll('input[type="password"], [data-admin-service-credentials] input[name="username"]').forEach(input => { input.value = ''; });
      slot.replaceChildren();
      slot.removeAttribute('aria-busy');
      request?.abort();
    }
    document.addEventListener('close', event => {
      const dialog = event.target;
      if (!(dialog instanceof HTMLDialogElement) || dialog.open) return;
      if (dialog.id === 'admin-user-keys') clearAdminUserKeysDialog(dialog);
      if (dialog.matches(addTabDialogSelector)) closeAddTabModal(dialog);
    }, true);
    function closeAdminUserKeysIn(root) {
      const dialog = root?.querySelector('dialog#admin-user-keys');
      if (dialog) {
        dialog.querySelectorAll('[data-keys-modal-root]').forEach(root => window.CrownKeysModal?.reset(root));
        closeCrownDialog(dialog);
      }
    }
    window.addEventListener('coronatio:native-pane-reset', event => {
      if (event.detail?.id === 'admin') closeAdminUserKeysIn(event.detail.pane);
    });
    window.addEventListener('coronatio:privileged-state-retired', () => closeAdminUserKeysIn(document));

    function showAdminUserKeysNotice(slot, message) {
      const notice = document.createElement('p');
      notice.className = 'crown-dialog__body';
      notice.setAttribute('role', 'status');
      notice.textContent = message;
      slot.replaceChildren(notice);
    }
    document.addEventListener('submit', async event => {
      const form = event.target;
      if (!(form instanceof HTMLFormElement) || !form.matches('form[data-vault-auto-unlock-enable], form[data-vault-auto-unlock-disable]')) return;
      event.preventDefault();
      event.stopPropagation();
      const input = form.querySelector('input[name="passphrase"]');
      const passphrase = input?.value;
      if (input) input.value = '';
      const enabled = form.hasAttribute('data-vault-auto-unlock-enable');
      const dialog = form.closest('dialog#admin-user-keys:modal');
      const slot = dialog?.querySelector(`#${adminUserKeysSlotId}`);
      const attendance = coronatioAttendanceRuntime.currentAttendance;
      if (!slot || !slot.contains(form) || !headerState.isAdmin || !attendance || adminUserKeysRequests.has(slot)) return;
      const controller = new AbortController();
      adminUserKeysRequests.set(slot, controller);
      slot.setAttribute('aria-busy', 'true');
      try {
        const response = await fetch(`${adminUserKeysPath}/vault-auto-unlock`, {
          method: 'POST', headers: { 'Content-Type': 'application/json' }, cache: 'no-store',
          body: JSON.stringify(enabled ? { enabled: true } : { enabled: false, passphrase }), signal: controller.signal,
        });
        const markup = await response.text();
        if (adminUserKeysRequests.get(slot) !== controller || !dialog.open || !slot.isConnected
            || !headerState.isAdmin || attendance !== coronatioAttendanceRuntime.currentAttendance) return;
        if (!response.ok) throw new Error('auto-unlock-request-failed');
        slot.innerHTML = markup;
        window.htmx.process(slot);
      } catch (_) {
        if (adminUserKeysRequests.get(slot) === controller && dialog.open && slot.isConnected && headerState.isAdmin) {
          showAdminUserKeysNotice(slot, 'Your keys could not be refreshed. Close and reopen to try again.');
        }
      } finally {
        if (adminUserKeysRequests.get(slot) === controller) {
          adminUserKeysRequests.delete(slot);
          slot.removeAttribute('aria-busy');
        }
      }
    }, true);
    document.body.addEventListener('htmx:beforeRequest', event => {
      const { elt: source, target, xhr, requestConfig, pathInfo } = event.detail || {};
      const path = requestConfig?.path;
      if (target?.id !== adminUserKeysSlotId && !isAdminUserKeysPath(path)) return;
      const pane = source?.closest('[data-pane-panel="admin"]');
      const dialog = pane?.querySelector('dialog#admin-user-keys');
      const slot = dialog?.querySelector(`#${adminUserKeysSlotId}`);
      const opener = pane?.querySelector('button[data-crown-dialog-open="admin-user-keys"]');
      const read = path === adminUserKeysPath && requestConfig.verb === 'get'
        && source === opener && opener?.getAttribute('hx-get') === path;
      const write = requestConfig?.verb === 'post' && source?.getAttribute('hx-post') === path
        && dialog?.matches(':modal') && slot?.contains(source)
        && ((path === `${adminUserKeysPath}/put` && source.matches('form[data-admin-user-key-put]'))
          || (path === `${adminUserKeysPath}/delete` && source.matches('form[data-admin-user-key-delete]'))
          || (path === adminServiceCredentialsPath && source.matches('form[data-admin-service-credentials]')));
      if (!xhr || !slot || target !== slot || pathInfo?.finalRequestPath !== path
          || !headerState.isAdmin || !coronatioAttendanceRuntime.currentAttendance
          || !(read || write) || source.getAttribute('hx-swap') !== 'innerHTML'
          || adminUserKeysRequests.has(slot)) {
        event.preventDefault();
        if (slot && opener && source === opener && headerState.isAdmin && !adminUserKeysRequests.has(slot)) {
          showAdminUserKeysNotice(slot, 'Your keys are unavailable. Close and try again.');
        }
        return;
      }
      if (read) showAdminUserKeysNotice(slot, 'Loading your keys…');
      else {
        // HTMX has collected the form parameters; keep the credentials out of the DOM.
        source.querySelectorAll('input[type="password"], [data-admin-service-credentials] input[name="username"]').forEach(input => { input.value = ''; });
        const status = slot.querySelector('[data-admin-user-keys-status]');
        if (status) status.textContent = path === adminServiceCredentialsPath ? 'Updating service credentials…' : 'Updating your keys…';
      }
      adminUserKeysRequests.set(slot, xhr);
      slot.setAttribute('aria-busy', 'true');
      // Service replacement may wait for a native restart and the presence reread.
      xhr.timeout = path === adminServiceCredentialsPath ? 240000 : 120000;
      xhr.addEventListener('loadend', () => {
        if (adminUserKeysRequests.get(slot) !== xhr) return;
        adminUserKeysRequests.delete(slot);
        slot.removeAttribute('aria-busy');
        if (xhr.status !== 200 && dialog.open && slot.isConnected && headerState.isAdmin) {
          showAdminUserKeysNotice(slot, 'Your keys could not be refreshed. Close and reopen to try again.');
        }
      }, { once: true });
    });
    document.body.addEventListener('htmx:beforeSwap', event => {
      const { target, xhr, requestConfig } = event.detail || {};
      if (target?.id !== adminUserKeysSlotId && !isAdminUserKeysPath(requestConfig?.path)) return;
      if (!xhr || target?.id !== adminUserKeysSlotId || adminUserKeysRequests.get(target) !== xhr
          || !target.closest('dialog#admin-user-keys:modal') || !headerState.isAdmin
          || !coronatioAttendanceRuntime.currentAttendance) event.detail.shouldSwap = false;
    });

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
