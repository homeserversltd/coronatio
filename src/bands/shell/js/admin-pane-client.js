document.currentScript.coronatioFactories.adminPane = function ({
  closeCrownDialog, currentAttendance, headerState, openOwnedCrownDialog, receiptSignal, showCoronatioToast, switchScopedTabs,
}) {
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
    const credentialRoot = '[data-admin-credential-sections]';
    const credentialPosturePath = '/admit/admin/credential-posture';
    const vaultConfirmId = 'admin-vault-auto-unlock-confirm';
    const credentialReads = new WeakMap();
    const credentialWrites = new WeakSet();

    function adminCredentialRoot(node) {
      const pane = node?.closest('[data-pane-panel="admin"]');
      return pane?.querySelector(credentialRoot);
    }
    function paintCredentialPosture(root, posture) {
      for (const [id, value, available] of [
        ['require-appliance-pin', posture?.pin_required, true],
        ['vault-auto-unlock', posture?.auto_unlock, posture?.vault_mounted === true],
      ]) {
        const input = root.querySelector(`[data-admin-credential-switch="${id}"]`);
        if (!input) continue;
        input.defaultChecked = value === true;
        input.checked = value === true;
        input.disabled = typeof value !== 'boolean' || !available;
        input.closest('label')?.classList.toggle('ui-switch--disabled', input.disabled);
      }
      root.querySelector('[data-admin-pin-status]').textContent = typeof posture?.pin_required === 'boolean'
        ? '' : 'PIN requirement unavailable.';
      root.querySelector('[data-admin-vault-status]').textContent = posture?.vault_mounted === true ? 'Vault Unlocked'
        : posture?.vault_mounted === false ? 'Vault Locked' : 'Vault Status Unavailable';
    }
    document.body.addEventListener('htmx:beforeRequest', event => {
      const { elt, target, xhr, requestConfig, pathInfo } = event.detail || {};
      if (requestConfig?.path !== credentialPosturePath) return;
      const attendance = currentAttendance();
      const root = adminCredentialRoot(elt);
      if (!root || elt !== root.querySelector('[data-admin-credential-read]') || target !== elt || !attendance || !xhr
          || requestConfig.verb !== 'get' || pathInfo?.finalRequestPath !== credentialPosturePath
          || credentialWrites.has(root)) {
        event.preventDefault();
        return;
      }
      xhr.timeout = 15000;
      credentialReads.set(xhr, { root, attendance });
    });
    document.body.addEventListener('htmx:afterRequest', event => {
      const xhr = event.detail?.xhr;
      const read = xhr && credentialReads.get(xhr);
      if (!read || !read.root.isConnected || read.attendance !== currentAttendance()
          || credentialWrites.has(read.root)) return;
      let posture;
      if (xhr.status === 200) {
        try { posture = JSON.parse(xhr.responseText).posture; } catch (_) {}
      }
      paintCredentialPosture(read.root, posture);
    });

    async function writeCredentialPosture(root, path, payload) {
      const attendance = currentAttendance();
      if (!headerState.isAdmin || !attendance || credentialWrites.has(root)) return;
      credentialWrites.add(root);
      root.querySelectorAll('[data-admin-credential-switch]').forEach(input => { input.disabled = true; });
      const current = () => root.isConnected && headerState.isAdmin && attendance === currentAttendance();
      try {
        const response = await fetch(path, {
          method: 'POST', headers: { 'Content-Type': 'application/json' }, cache: 'no-store',
          body: JSON.stringify(payload), signal: AbortSignal.timeout(150000),
        });
        if (!response.ok) throw new Error('credential-posture-request-failed');
        const result = await response.json();
        if (!current()) return;
        paintCredentialPosture(root, result.posture);
        showCoronatioToast(result.message, result.ok ? 'success' : 'error');
      } catch (_) {
        if (!current()) return;
        paintCredentialPosture(root, null);
        showCoronatioToast('Could not confirm the setting. Checking again…', 'error');
        try {
          const read = await fetch(credentialPosturePath, { cache: 'no-store', signal: AbortSignal.timeout(15000) });
          const result = read.ok ? await read.json() : null;
          if (current()) paintCredentialPosture(root, result?.posture);
        } catch (_) {}
      } finally {
        credentialWrites.delete(root);
      }
    }
    function closeVaultConfirmation(dialog, options) {
      const input = dialog.querySelector('input[name="passphrase"]');
      if (input) input.value = '';
      closeCrownDialog(dialog, options);
    }
    document.addEventListener('change', event => {
      const input = event.target;
      if (!input.matches?.('[data-admin-credential-switch]')) return;
      const desired = input.checked;
      // Only the appliance readback changes the displayed posture. Cancel has nothing to undo.
      input.checked = input.defaultChecked;
      const root = adminCredentialRoot(input);
      if (!root?.contains(input) || input.disabled || !headerState.isAdmin || !currentAttendance()
          || credentialWrites.has(root)) return;
      if (input.dataset.adminCredentialSwitch === 'require-appliance-pin') {
        void writeCredentialPosture(root, '/admit/admin/pin-required', { pin_required: desired });
      } else if (desired) {
        void writeCredentialPosture(root, `${adminUserKeysPath}/vault-auto-unlock`, { enabled: true });
      } else {
        const dialog = input.closest('[data-pane-panel="admin"]').querySelector(`dialog#${vaultConfirmId}`);
        if (dialog) openOwnedCrownDialog(dialog, options => closeVaultConfirmation(dialog, options), input);
      }
    });
    document.addEventListener('submit', event => {
      const form = event.target;
      if (!form.matches?.('form#admin-vault-auto-unlock-form')) return;
      event.preventDefault();
      const dialog = form.closest(`dialog#${vaultConfirmId}:modal`);
      const root = adminCredentialRoot(form);
      const input = form.querySelector('input[name="passphrase"]');
      const passphrase = input?.value;
      if (input) input.value = '';
      if (!dialog || !root || !passphrase) return;
      closeVaultConfirmation(dialog);
      void writeCredentialPosture(root, `${adminUserKeysPath}/vault-auto-unlock`, { enabled: false, passphrase });
    }, true);
    window.addEventListener('coronatio:native-pane-reset', event => {
      if (event.detail?.id !== 'admin') return;
      const dialog = event.detail.pane?.querySelector(`dialog#${vaultConfirmId}`);
      if (dialog) closeVaultConfirmation(dialog, { restoreFocus: false });
    });
    window.addEventListener('coronatio:privileged-state-retired', () => {
      const dialog = document.getElementById(vaultConfirmId);
      if (dialog) closeVaultConfirmation(dialog, { restoreFocus: false });
    });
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
          || !headerState.isAdmin || !currentAttendance()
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
          || !currentAttendance()) event.detail.shouldSwap = false;
    });

    // UX-MIGRATION-SLICE-09A: delegated so these bindings survive Caduceus HTMX card swaps.
    const adminActionButtonSelector = '[data-admin-action-id]:not([data-admin-action-id="view-logs"])';
    const adminActionLabels = Object.freeze({
      update: 'Update', restart: 'Restart', shutdown: 'Shutdown',
    });
    function adminActionToast(action, success) {
      const label = adminActionLabels[action] || 'System action';
      if (!success) return `${label} could not be started.`;
      return `${label} initiated.`;
    }
    function adminRefusalToast(result, message) {
      const signal = result?.querySelector('code')?.textContent;
      showCoronatioToast(signal && signal !== 'none' ? `${message} (${signal})` : message, 'error');
    }
    function waitForRestartHealth(path, timeoutMs, current = () => true, { initialDelayMs = 5000, pollMs = 1000, statusOnly = false } = {}) {
      return new Promise(resolve => {
        const deadline = performance.now() + timeoutMs;
        let poll, probe;
        const finish = healthy => {
          window.clearTimeout(start);
          window.clearInterval(poll);
          window.clearTimeout(timeout);
          probe?.abort();
          resolve(healthy);
        };
        async function check() {
          if (!current() || performance.now() >= deadline) return finish(false);
          // Do not let a stalled probe hold up subsequent attempts.
          probe?.abort();
          const controller = new AbortController();
          probe = controller;
          try {
            const response = await fetch(path, { cache: 'no-store', redirect: 'error', signal: controller.signal });
            if (response.status === 200 && (statusOnly || (await response.json())?.ok === true)
                && !controller.signal.aborted && current() && performance.now() < deadline) finish(true);
          } catch (_) { /* The listener may still be down. */ }
        }
        // Let the scheduled restart begin and give the old process time to stop.
        const start = window.setTimeout(() => {
          poll = window.setInterval(check, pollMs);
          void check();
        }, initialDelayMs);
        const timeout = window.setTimeout(() => finish(false), timeoutMs);
      });
    }
    async function waitForWebsiteRestart(status) {
      const reconnectTimeoutMs = 90000;
      status.textContent = 'Website restarting…';
      // Keep the existing toast lifetime separate from the health deadline.
      showCoronatioToast(status.textContent, 'info', 92000);
      if (await waitForRestartHealth('/health', reconnectTimeoutMs)) {
        window.location.reload();
      } else {
        status.textContent = 'The website did not come back within 90 seconds.';
        showCoronatioToast(status.textContent, 'error');
      }
    }
    async function waitForHomeServerRestart() {
      const timeoutMs = 10 * 60 * 1000;
      showCoronatioToast('HomeServer restarting…', 'info', timeoutMs);
      if (await waitForRestartHealth('/health', timeoutMs, undefined, { initialDelayMs: 30000, pollMs: 5000, statusOnly: true })) {
        window.location.reload();
      } else {
        showCoronatioToast('The HomeServer did not come back within 10 minutes.', 'error');
      }
    }
    const adminRestartOpener = 'button[data-crown-dialog-open="admin-restart"]';
    const adminRestartButton = 'button[data-admin-restart-name][data-admin-restart-kind]';
    const adminRestartReads = new WeakMap();
    function adminRestartCurrent(dialog, attendance) {
      return dialog.isConnected && headerState.isAdmin && Boolean(attendance)
        && currentAttendance() === attendance;
    }
    async function loadAdminRestartList(dialog, slot, attendance) {
      // Closing and reopening must not replace any row awaiting its reply or health.
      if (slot.querySelector(`${adminRestartButton}:disabled`)) return;
      adminRestartReads.get(dialog)?.abort();
      const controller = new AbortController();
      adminRestartReads.set(dialog, controller);
      const current = () => adminRestartCurrent(dialog, attendance) && dialog.matches(':modal') && !controller.signal.aborted;
      const notice = document.createElement('p');
      notice.className = 'crown-dialog__body';
      notice.setAttribute('role', 'status');
      notice.textContent = 'Loading restart options…';
      slot.replaceChildren(notice);
      try {
        const response = await fetch('/admit/admin/restart', { cache: 'no-store', redirect: 'error', signal: controller.signal });
        const reply = document.createElement('template');
        reply.innerHTML = await response.text();
        const list = reply.content.firstElementChild;
        if (!response.ok || !list?.matches('section[data-admin-restart-list]')) throw new Error('Restart list unavailable');
        if (current()) slot.replaceChildren(list);
      } catch (_) {
        if (current()) notice.textContent = 'Could not load the restart list. Close and try again.';
      } finally {
        if (adminRestartReads.get(dialog) === controller) adminRestartReads.delete(dialog);
      }
    }
    async function restartAdminService(button, dialog, slot, attendance) {
      const row = button.closest('.admin-restart-row');
      const label = row?.querySelector('[data-admin-restart-label]')?.textContent;
      const status = row?.querySelector('[data-admin-restart-status]');
      const confirmation = row?.querySelector('[data-admin-restart-confirmation]');
      const opener = row?.querySelector(`${adminRestartButton}[data-admin-restart-control="begin"]`);
      const cancel = row?.querySelector('[data-admin-restart-cancel]');
      const { adminRestartName: name, adminRestartKind: kind } = button.dataset;
      if (button.disabled || button.dataset.adminRestartControl !== 'confirm' || !status || !confirmation || !opener || !label || !/^[a-z0-9][a-z0-9-]*$/.test(name) || !['face', 'guest'].includes(kind)) return;
      const face = kind === 'face';
      const current = () => adminRestartCurrent(dialog, attendance) && slot.contains(button);
      if (!current()) return;
      button.disabled = true;
      if (cancel) cancel.disabled = true;
      status.textContent = '';
      const segment = encodeURIComponent(name);
      try {
        const response = await fetch(`/admit/admin/restart/${segment}`, { method: 'POST', cache: 'no-store', redirect: 'error' });
        const reply = document.createElement('template');
        reply.innerHTML = await response.text();
        const result = reply.content.querySelector('[data-admin-restart-result]');
        if (!current()) return;
        if (!response.ok || result?.dataset.ok !== 'true') {
          const signal = result?.dataset.firstMissingSignal;
          status.textContent = signal && signal !== 'none'
            ? `Could not restart ${label} (${signal}).` : `Could not confirm a restart for ${label}.`;
          showCoronatioToast(`Could not restart ${label}.`, 'error');
        } else if (face) {
          await waitForWebsiteRestart(status);
        } else {
          status.textContent = 'Restarting…';
          const healthy = await waitForRestartHealth(`/api/tabs/${segment}/health`, 60000, current);
          if (current()) {
            const message = healthy ? `${label} is back.` : `${label} did not come back within a minute.`;
            status.textContent = message;
            showCoronatioToast(message, healthy ? 'success' : 'error');
          }
        }
      } catch (_) {
        if (current()) {
          status.textContent = `Could not confirm a restart for ${label}.`;
          showCoronatioToast(`Could not restart ${label}.`, 'error');
        }
      } finally {
        button.disabled = false;
        if (slot.contains(button)) {
          confirmation.hidden = true;
          opener.hidden = false;
          if (cancel) cancel.disabled = false;
        }
      }
    }
    document.body.addEventListener('click', event => {
      const source = event.target instanceof Element ? event.target : null;
      const opener = source?.closest(adminRestartOpener);
      const button = source?.closest(adminRestartButton);
      const cancel = source?.closest('button[data-admin-restart-cancel]');
      if (!opener && !button && !cancel) return;
      const pane = source.closest('[data-pane-panel="admin"]');
      const dialog = pane?.querySelector('dialog.crown-dialog#admin-restart:modal');
      const slot = dialog?.querySelector(':scope > .crown-dialog__body > #admin-restart-slot');
      const attendance = currentAttendance();
      if (!slot || !adminRestartCurrent(dialog, attendance)) return;
      if (opener && opener === pane.querySelector(adminRestartOpener)) {
        void loadAdminRestartList(dialog, slot, attendance);
      } else if (cancel && slot.contains(cancel)) {
        const row = cancel.closest('.admin-restart-row');
        const confirmation = row?.querySelector('[data-admin-restart-confirmation]');
        const start = row?.querySelector(`${adminRestartButton}[data-admin-restart-control="begin"]`);
        if (row && confirmation && start && !row.querySelector(`${adminRestartButton}:disabled`)) {
          confirmation.hidden = true;
          start.hidden = false;
          start.focus();
        }
      } else if (button && slot.contains(button)) {
        if (button.dataset.adminRestartControl === 'begin' && !button.disabled) {
          const row = button.closest('.admin-restart-row');
          const label = row?.querySelector('[data-admin-restart-label]')?.textContent;
          const confirmation = row?.querySelector('[data-admin-restart-confirmation]');
          const message = confirmation?.querySelector('[data-admin-restart-confirm-message]');
          const submit = confirmation?.querySelector(`${adminRestartButton}[data-admin-restart-control="confirm"]`);
          if (!row || !label || !confirmation || !message || !submit) return;
          message.textContent = button.dataset.adminRestartKind === 'face'
            ? 'Restart this website now? This page will reconnect.' : `Restart ${label} now?`;
          confirmation.hidden = false;
          button.hidden = true;
          submit.focus();
        } else if (button.dataset.adminRestartControl === 'confirm') {
          void restartAdminService(button, dialog, slot, attendance);
        }
      }
    });
    function restoreAdminActionControls() {
      document.querySelectorAll(adminActionButtonSelector).forEach(button => {
        button.disabled = false;
        if (button.dataset.adminActionOriginal) {
          button.innerHTML = button.dataset.adminActionOriginal;
          delete button.dataset.adminActionOriginal;
        }
      });
    }
    function restoreAdminToggle(toggle) {
      const card = toggle?.closest?.('[data-service-card]');
      const spinner = card?.querySelector('[data-admin-toggle-spinner]');
      spinner?.remove();
      const control = card?.querySelector('.ui-toggle');
      if (control) control.hidden = false;
      card?.removeAttribute('aria-busy');
    }
    document.body.addEventListener('htmx:beforeRequest', event => {
      const source = event.detail?.elt;
      if (!(source instanceof Element)) return;
      const toggle = source.closest('[data-service-card] .ui-toggle__input');
      if (toggle) {
        const card = toggle.closest('[data-service-card]');
        const control = card?.querySelector('.ui-toggle');
        if (!card || !control) return;
        card.setAttribute('aria-busy', 'true');
        control.hidden = true;
        const spinner = document.createElement('span');
        spinner.className = 'loading-spinner small';
        spinner.dataset.adminToggleSpinner = '';
        spinner.setAttribute('role', 'progressbar');
        spinner.setAttribute('aria-label', `Updating ${card.querySelector('.ui-informed-boolean__label, h3')?.textContent || 'service'}`);
        control.after(spinner);
        return;
      }
      const actionButton = source.closest(adminActionButtonSelector);
      if (!actionButton) return;
      document.querySelectorAll(adminActionButtonSelector).forEach(button => {
        button.disabled = true;
        if (!button.dataset.adminActionOriginal) button.dataset.adminActionOriginal = button.innerHTML;
      });
      actionButton.innerHTML = '<span class="loading-spinner small" role="progressbar" aria-label="Starting action"></span><span>Starting...</span>';
    });
    document.body.addEventListener('htmx:afterSettle', event => {
      const target = event.detail?.target;
      if (!(target instanceof Element)) return;
      const actionResult = target.matches('[data-admin-action-result]') ? target.querySelector('[data-admin-action-result-fragment]') : null;
      if (actionResult) {
        const action = actionResult.dataset.adminActionResultFragment || '';
        const success = actionResult.classList.contains('success');
        if (action === 'restart' || action === 'shutdown') {
          if (!success) adminRefusalToast(actionResult, actionResult.querySelector('span')?.textContent || adminActionToast(action, false));
          else if (action === 'restart') void waitForHomeServerRestart();
          else showCoronatioToast('The HomeServer is shutting down. It will stay off until it is turned on again.', 'info', 10000);
        } else {
          showCoronatioToast(adminActionToast(action, success), success ? 'success' : 'error');
        }
        target.replaceChildren(); // OG result grammar is toast feedback, never a durable action-success panel.
      }
      const serviceCard = target.matches('[data-service-card]') ? target : target.closest('[data-service-card]');
      const mutation = serviceCard?.querySelector('[data-admin-mutation-result]');
      if (mutation) {
        const label = serviceCard.querySelector('.ui-informed-boolean__label, h3')?.textContent || 'Service';
        const success = mutation.classList.contains('success');
        const action = mutation.dataset.adminMutationResult;
        const failure = success ? '' : mutation.querySelector('span')?.textContent;
        if (!success && (action === 'ssh-password-authentication' || action === 'samba-file-sharing' || action === 'passwordless-sudo')) {
          adminRefusalToast(mutation, failure || `${label} could not be changed.`);
        } else {
          const sshFailure = action === 'ssh-service' ? failure : '';
          showCoronatioToast(sshFailure || (success ? `${label} change initiated; state re-read.` : `${label} could not be changed.`), success ? 'success' : 'error');
        }
        mutation.remove();
      }
    });
    document.body.addEventListener('htmx:afterRequest', event => {
      const source = event.detail?.elt;
      if (source instanceof Element && source.closest(adminActionButtonSelector)) restoreAdminActionControls();
      if (source instanceof Element && source.closest('[data-service-card] .ui-toggle__input')) restoreAdminToggle(source);
    });
    document.body.addEventListener('htmx:responseError', event => {
      const source = event.detail?.elt;
      const button = source instanceof Element ? source.closest(adminActionButtonSelector) : null;
      if (button) {
        restoreAdminActionControls();
        const action = button.dataset.adminActionId;
        if (action === 'restart' || action === 'shutdown') {
          // HTMX does not swap non-2xx fragments. Extract only text from the refusal.
          const reply = document.createElement('template');
          reply.innerHTML = event.detail?.xhr?.responseText || '';
          const fragment = reply.content.querySelector(`[data-admin-action-result-fragment="${action}"]`);
          const refusal = fragment || reply.content.querySelector('[data-admin-membrane-refusal]');
          adminRefusalToast(refusal, fragment?.querySelector('span')?.textContent || adminActionToast(action, false));
        } else {
          showCoronatioToast('System action could not be started.', 'error');
        }
      }
      if (source instanceof Element && source.closest('[data-service-card] .ui-toggle__input')) { restoreAdminToggle(source); showCoronatioToast('Service change could not be started.', 'error'); }
    });
    function localizeAdminLogTimes(slot) {
      slot.querySelectorAll('[data-admin-log-page] time[datetime]').forEach(time => {
        const local = new Date(time.dateTime);
        if (!Number.isNaN(local.valueOf())) time.textContent = local.toLocaleString();
      });
    }
    function closeAdminDialogsForTeardown(root) {
      const logs = root.querySelector('dialog#admin-appliance-logs:modal');
      if (logs) closeCrownDialog(logs);
      const restart = root.querySelector('dialog#admin-restart');
      if (restart) {
        adminRestartReads.get(restart)?.abort();
        if (restart.matches(':modal')) closeCrownDialog(restart);
      }
    }
    window.addEventListener('coronatio:native-pane-reset', event => {
      if (event.detail?.id === 'admin') closeAdminDialogsForTeardown(event.detail.pane);
    });
    window.addEventListener('coronatio:privileged-state-retired', () => closeAdminDialogsForTeardown(document));

    const hestiaDialogSelector = 'dialog#hestia-certificate-dialog';
    const hestiaStatusReads = new WeakMap();
    let hestiaRenewing = false;
    function detectHestiaPlatform() {
      const value = `${navigator.userAgentData?.platform || ''} ${navigator.platform || ''} ${navigator.userAgent || ''}`.toLowerCase();
      if (/iphone|ipad|ipod|\bios\b/.test(value) || (value.includes('mac') && navigator.maxTouchPoints > 1)) return 'ios';
      if (value.includes('android')) return 'android';
      if (/cros|chrome ?os/.test(value)) return 'chromeos';
      if (/windows|win32|win64/.test(value)) return 'windows';
      if (value.includes('mac')) return 'macos';
      return 'linux';
    }
    const hestiaInstallSteps = {
      windows: [
        'Download and open the .cer file, then choose Install Certificate.',
        'Choose Current User (or Local Machine for all users), then place the certificate in Trusted Root Certification Authorities.',
        'Finish the import and restart your browser.'
      ],
      macos: [
        'Download the certificate and import it into the System keychain in Keychain Access.',
        'Open the imported CA, expand Trust and set Secure Sockets Layer (SSL) to Always Trust; approve the system prompt.',
        'Restart your browser.'
      ],
      linux: [
        'Arch: copy the downloaded .crt to /etc/ca-certificates/trust-source/anchors/ and run sudo update-ca-trust extract.',
        'Debian/Ubuntu: copy the .crt to /usr/local/share/ca-certificates/ and run sudo update-ca-certificates.',
        'Fedora/RHEL: copy the .crt to /etc/pki/ca-trust/source/anchors/ and run sudo update-ca-trust extract.',
        'Restart your browser.'
      ],
      android: [
        'Download the certificate, then find Encryption & credentials in Settings under Security or Security & privacy.',
        'Choose Install a certificate → CA certificate and select the downloaded .crt; unlock the device if asked.',
        'Restart your browser. Some Android apps do not trust user-installed CAs.'
      ],
      ios: [
        'Download the certificate in Safari. In Settings, tap Profile Downloaded or open General → VPN & Device Management and install the profile.',
        'Open Settings → General → About → Certificate Trust Settings and enable full trust for this root certificate.',
        'Close and reopen your browser.'
      ],
      chromeos: [
        'Download the certificate and search Chrome settings for Manage certificates.',
        'Open Authorities, choose Import and select the downloaded .crt; allow the CA to identify websites.',
        'Restart Chrome.'
      ]
    };
    function updateHestiaDownload(dialog, platform) {
      const download = dialog.querySelector('[data-hestia-certificate-download]');
      const bundle = platform === 'ios' ? 'macos' : platform;
      download.href = `/api/admin/download-root-crt?platform=${encodeURIComponent(platform)}`;
      download.download = `homeserver-house-ca-${bundle}.${bundle === 'windows' ? 'cer' : 'crt'}`;
      const steps = dialog.querySelector('[data-hestia-certificate-steps]');
      steps.replaceChildren(...(hestiaInstallSteps[platform] || hestiaInstallSteps.linux).map(text => {
        const item = document.createElement('li');
        item.textContent = text;
        return item;
      }));
    }
    async function loadHestiaStatus(dialog) {
      hestiaStatusReads.get(dialog)?.abort();
      const request = new AbortController();
      hestiaStatusReads.set(dialog, request);
      const current = () => dialog.isConnected && dialog.open && !request.signal.aborted;
      const note = dialog.querySelector('[data-hestia-status-note]');
      const facts = dialog.querySelector('[data-hestia-status-facts]');
      note.textContent = 'Loading certificate status…';
      note.hidden = false;
      facts.hidden = true;
      try {
        const response = await fetch('/api/admin/cert/status', { cache: 'no-store', redirect: 'error', signal: request.signal });
        const status = await response.json();
        if (!response.ok || status?.ok !== true) throw new Error('Certificate status unavailable');
        if (!current()) return;
        dialog.querySelector('[data-hestia-root-expiry]').textContent = status.root_present
          ? (status.ca_not_after ? `expires ${status.ca_not_after}` : 'Expiry not reported.')
          : 'No household root certificate reported.';
        const leaf = dialog.querySelector('[data-hestia-leaf-expiry]');
        const expiry = status.nearest_leaf_not_after;
        const identity = status.nearest_leaf_identity;
        const days = status.nearest_leaf_days_remaining;
        leaf.textContent = expiry
          ? `${identity ? `${identity} · ` : ''}expires ${expiry}${Number.isInteger(days) ? ` (${days} ${days === 1 ? 'day' : 'days'} remaining)` : ''}`
          : 'No service certificate reported.';
        note.hidden = true;
        facts.hidden = false;
      } catch (_) {
        if (current()) note.textContent = 'Certificate status is unavailable. Close and reopen to try again.';
      } finally {
        if (hestiaStatusReads.get(dialog) === request) hestiaStatusReads.delete(dialog);
      }
    }
    function setHestiaRenewConfirmation(dialog, confirmed) {
      dialog.querySelector('[data-hestia-renew-open]').hidden = confirmed;
      dialog.querySelector('[data-hestia-renew-confirm-row]').hidden = !confirmed;
      dialog.querySelector('[data-hestia-renew-note]').textContent = '';
    }
    async function renewHestiaCertificate(dialog, button) {
      if (hestiaRenewing || button.disabled || !headerState.isAdmin || !currentAttendance()) return;
      hestiaRenewing = true;
      const note = dialog.querySelector('[data-hestia-renew-note]');
      const controls = dialog.querySelectorAll('button:not(:disabled)');
      const label = button.textContent;
      controls.forEach(control => { control.disabled = true; });
      button.textContent = 'Renewing…';
      note.textContent = '';
      const unconfirmed = 'Certificate renewal was requested, but its result could not be confirmed.';
      let message;
      try {
        // The document's fetch decorator supplies its current attendance. Do
        // not poll or retry this mutation after the TLS session is lost.
        const response = await fetch('/api/admin/refresh-root-crt', { method: 'POST', cache: 'no-store', redirect: 'error', keepalive: true });
        if (response.status === 401 || response.status === 403) {
          note.textContent = 'Renewal was refused. Reopen Admin Mode before trying again.';
          return;
        }
        const result = await response.json();
        const signal = receiptSignal(result);
        if (response.ok && result?.ok === true) {
          message = 'Certificate renewal initiated.';
        } else if (result?.changed === true || ['caduceus-read-timeout', 'caduceus-read-failed', 'caduceus-empty-response', 'caduceus-response-invalid', 'agathodaimon-house-ca-timeout'].includes(signal)) {
          message = unconfirmed;
        } else {
          note.textContent = 'Certificate renewal could not be started.';
          return;
        }
      } catch (_) {
        message = unconfirmed;
      } finally {
        controls.forEach(control => { control.disabled = false; });
        button.textContent = label;
        hestiaRenewing = false;
        if (!message && dialog.open) button.focus();
      }
      showCoronatioToast(`${message} Open a private or incognito window at https://home.arpa, download and install the new certificate, then close and reopen your browser. Repeat on every device that trusted the old root.`, 'warning', null);
      closeCrownDialog(dialog);
    }
    document.body.addEventListener('click', event => {
      const source = event.target instanceof Element ? event.target : null;
      const opener = source?.closest('[data-hestia-certificate-open]');
      if (opener) {
        // The Crown's delegated opener has already called showModal().
        const dialog = opener.closest('[data-pane-panel="admin"]')?.querySelector(`${hestiaDialogSelector}:modal`);
        if (!dialog) return;
        switchScopedTabs(dialog.querySelector('[data-tab-scope="hestia-certificate"] [data-tab-id="install"]'));
        setHestiaRenewConfirmation(dialog, false);
        dialog.querySelector('.crown-dialog__body').scrollTop = 0;
        const select = dialog.querySelector('[data-hestia-certificate-platform]');
        select.value = detectHestiaPlatform();
        updateHestiaDownload(dialog, select.value);
        select.focus();
        void loadHestiaStatus(dialog);
        return;
      }
      const dialog = source?.closest(`${hestiaDialogSelector}:modal`);
      if (!dialog || hestiaRenewing) return;
      if (source.closest('[data-hestia-renew-open]')) {
        setHestiaRenewConfirmation(dialog, true);
        dialog.querySelector('[data-hestia-renew-cancel]').focus();
      } else if (source.closest('[data-hestia-renew-cancel]')) {
        setHestiaRenewConfirmation(dialog, false);
        dialog.querySelector('[data-hestia-renew-open]').focus();
      } else {
        const confirm = source.closest('[data-hestia-renew-confirm-row]:not([hidden]) [data-hestia-renew-confirm]');
        if (confirm) void renewHestiaCertificate(dialog, confirm);
      }
    });
    document.body.addEventListener('change', event => {
      const picker = event.target.closest?.('[data-hestia-certificate-platform]');
      const dialog = picker?.closest(`${hestiaDialogSelector}:modal`);
      if (dialog) updateHestiaDownload(dialog, picker.value);
    });
    document.addEventListener('close', event => {
      if (event.target.matches?.(hestiaDialogSelector) && !event.target.open) hestiaStatusReads.get(event.target)?.abort();
    }, true);
    return { clearAdminUserKeysDialog, localizeAdminLogTimes };
};
