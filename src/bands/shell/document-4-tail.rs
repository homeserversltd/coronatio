fn shell_document_4_tail() -> &'static str {
    static TAIL: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
        SHELL_DOCUMENT_4_TAIL.replace("__DRIVE_LIFECYCLE_TEMPLATES__", &(drive_lifecycle_templates() + &drive_sheet_template()))
    });
    TAIL.as_str()
}

fn drive_lifecycle_templates() -> String {
    use maud::{html, Render};
    use xenia_kit::{
        composite::{DangerCallout, DangerCalloutSeats},
        fragment::DataSeat,
        ux::{ActionRow, Button, ButtonTone, Dialog, DialogId, DialogSeats, DialogSize, Input, Size},
    };

    let seat = |name| vec![DataSeat::new(name, None).expect("valid drive lifecycle seat")];
    let button = |text: &str, tone| Button {
        tone: Some(tone), size: Some(Size::Small), button_type: true, ..Button::new(text)
    };
    let input = |label: &str, kind: &str, key| Input {
        label: Some(label.into()), kind: Some(kind.into()), autocomplete: Some("off".into()),
        size: Some(Size::Medium), seats: seat(key), ..Input::default()
    };
    let mut actions = ActionRow::new(
        Button { modal_dismiss: true, ..button("Cancel", ButtonTone::Secondary) },
        Button { disabled: true, ..button("Confirm", ButtonTone::Danger) },
    );
    actions.seats.confirm = seat("data-manager-confirm");
    let dialog = Dialog::new(
        DialogId::new("drive-lifecycle-confirmation").expect("valid drive confirmation id"),
        "Confirm drive action",
        DialogSize::Small,
        html! {
            (DangerCallout {
                title: "ALL DATA WILL BE PERMANENTLY LOST".into(),
                body: "This makes ALL data on this drive inaccessible and cannot be undone. It is not a secure erase. Back up anything you want to keep before continuing.".into(),
                hidden: true,
                seats: DangerCalloutSeats { root: seat("data-drive-confirm-danger"), ..Default::default() },
                ..Default::default()
            })
            p data-drive-confirm-description {}
            p { "Type " code data-drive-confirm-phrase {} " exactly to confirm." }
            (input("Confirm text", "text", "data-drive-confirm-text"))
            (input("Enter your PIN", "password", "data-drive-confirm-pin"))
            p data-drive-confirm-state role="status" aria-live="polite" {}
        },
    )
    .with_seats(DialogSeats { title: seat("data-drive-confirm-title"), ..DialogSeats::default() })
    .with_action_row(actions);
    html! {
        template data-drive-option-template { (button("", ButtonTone::Secondary)) }
        template data-drive-danger-option-template { (button("", ButtonTone::Danger)) }
        template data-drive-confirm-template { (dialog.render()) }
    }.into_string()
}

const SHELL_DOCUMENT_4_TAIL: &str = r####"    // modal open/close/backdrop clicks handled by the delegated body click listener above (survives HTMX swaps)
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
        && coronatioAttendanceRuntime.currentAttendance === attendance;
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
        } else if (face) {
          await waitForWebsiteRestart(status);
        } else {
          status.textContent = 'Restarting…';
          const healthy = await waitForRestartHealth(`/api/tabs/${segment}/health`, 60000, current);
          if (current()) status.textContent = healthy ? `${label} is back` : `${label} did not come back within a minute.`;
        }
      } catch (_) {
        if (current()) status.textContent = `Could not confirm a restart for ${label}.`;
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
      const attendance = coronatioAttendanceRuntime.currentAttendance;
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
      document.querySelectorAll('[data-coronatio-toast-stack] [data-coronatio-toast-request]').forEach(request => {
        const message = request.textContent;
        const variant = request.getAttribute('data-toast-kind');
        const timeout = Number(request.getAttribute('data-toast-timeout-ms'));
        request.remove();
        showCoronatioToast(message, variant, timeout);
      });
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
        if (!success && (action === 'ssh-password-authentication' || action === 'samba-file-sharing')) {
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
    function hestiaExpiry(days, date, identity) {
      if (days < 0) return ['Expired', identity, date].filter(Boolean).join(' · ');
      const remaining = Number.isInteger(days) ? `${days} ${days === 1 ? 'day' : 'days'} left` : '';
      return [remaining, identity, date && `expires ${date}`].filter(Boolean).join(' · ') || 'Expiry not reported.';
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
          ? hestiaExpiry(status.ca_days_remaining, status.ca_not_after)
          : 'No household root certificate reported.';
        dialog.querySelector('[data-hestia-leaf-expiry]').textContent = status.nearest_leaf_identity
          || status.nearest_leaf_not_after || Number.isInteger(status.nearest_leaf_days_remaining)
          ? hestiaExpiry(status.nearest_leaf_days_remaining, status.nearest_leaf_not_after, status.nearest_leaf_identity)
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
      if (hestiaRenewing || button.disabled || !headerState.isAdmin || !coronatioAttendanceRuntime.currentAttendance) return;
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
        const signal = result?.firstMissingSignal || result?.first_missing_signal;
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
    // Key Management is carried by the attended Crown-to-Caduceus membrane.
    function managerModal(kind, opener) {
      const template = document.querySelector(`template[data-manager-dialog-template="${CSS.escape(kind)}"]`);
      const dialog = template?.content.firstElementChild?.cloneNode(true);
      if (!(dialog instanceof HTMLDialogElement) || document.getElementById(dialog.id)) return null;
      dialog.dataset.managerClone = '';
      const drive = opener?.closest('dialog[data-drive-modal]:modal');
      const owner = drive ? drive._driveOwner : null;
      const devices = owner?.devices;
      const close = options => {
        if (drive?.open && (!driveSnapshotCurrent(owner) || !owner.dataReady || owner.stale || owner.devices !== devices)) {
          closeDriveModal(drive);
          closeManagerModal(dialog, { restoreFocus: false });
        } else closeManagerModal(dialog, options);
      };
      dialog.addEventListener('click', event => {
        if (event.target.closest('[data-manager-close]')) close();
      });
      dialog.addEventListener('close', () => {
        if (dialog.isConnected && !dialog.open) close();
      });
      document.body.append(dialog);
      openOwnedCrownDialog(dialog, close, opener);
      return dialog;
    }
    function closeManagerModal(dialog, options) {
      dialog.querySelectorAll('input[type="password"]').forEach(input => { input.value = ''; });
      closeCrownDialog(dialog, options);
      dialog.remove();
    }
    window.addEventListener('coronatio:privileged-state-retired', () => {
      for (const dialog of [...document.querySelectorAll('dialog[data-manager-clone]')].reverse()) {
        closeManagerModal(dialog, { restoreFocus: false });
      }
    });
    const keymanTargets = {
      external: ['Write the new password to mounted external NAS drives.', 'external drives'],
      vault: ['Write the new password to the system vault.', 'the system vault'],
      both: ['Write the new password to both mounted NAS drives and the system vault.', 'both external drives and system vault'],
    };
    const keymanOperations = {
      replace_primary: ['The new password replaces the sticker password on selected targets. Other saved unlock passwords there are removed too.'],
      safe_rotation: ['Adds the new password and keeps the sticker password working on selected targets.'],
      flexible_addition: ['Adds another password. A drive with no room for another password is left unchanged.'],
    };
    const keymanStrategies = {
      replace_primary: ['Replace sticker password', 'This makes the new password replace the sticker password on the selected targets.'],
      safe_rotation: ['Keep old password working too (recommended)', 'Adds the new password while keeping the sticker password working on selected targets.'],
      flexible_addition: ['Add another password', 'Adds another password to the selected targets. A drive that has no room for it is left unchanged.'],
    };
    const keymanAdminWarnings = [
      'Changing the administrator password also changes how you sign in to this HomeServer and use SSH password sign-in.',
      'Keep the new password somewhere safe. If you forget it, you may need physical access to the HomeServer and help to regain access.',
      'Use a password you can safely keep and retrieve. This password is for administrator access, not for unlocking encrypted drives.',
      'Changing this password also updates the password used for shared folders, so the new password works for both.',
    ];
    const keymanActions = {
      'create-key': { busy: 'Setting Key...', success: 'Encryption key set successfully. Remember to securely store this key!', failure: 'Failed to set encryption key' },
      'update-key': { busy: 'Syncing...', success: 'Vault key synced to drive.', failure: 'Failed to sync vault key to drive.' },
      'admin-password': { busy: 'Updating...', success: 'Admin password updated successfully', failure: 'Failed to update admin password' },
    };
    function keymanLines(node, lines) {
      node.replaceChildren();
      lines.forEach((line, index) => {
        if (index) node.append(document.createElement('br'));
        node.append(document.createTextNode(line));
      });
      node.hidden = !lines.length;
    }
    function keymanExplain(node, kind, ...lines) {
      const rule = window.CrownExplainLint?.(kind, lines.join(' '));
      if (rule) console.warn(`explain: withheld key management ${kind} (${rule})`);
      keymanLines(node, rule ? [] : lines);
      return !rule;
    }
    function keymanReplaceLines(target) {
      const changes = {
        vault: ['What will change: The new password opens the system vault. The sticker password and other saved unlock passwords stop working there.'],
        external: ['What will change: Mounted drives use the new password. The sticker password and other saved unlock passwords stop working on them.', 'Disconnected drives are unchanged; use Sync Vault Key to Drive after reconnecting them.'],
        both: ['What will change: The system vault and mounted drives use the new password. The sticker password and other saved unlock passwords stop working on them.', 'Disconnected drives are unchanged; use Sync Vault Key to Drive after reconnecting them.'],
      };
      return [
        'WARNING: Replace sticker password makes it stop opening the selected vault or drives and removes other saved unlock passwords there.',
        ...(changes[target] || []),
        'This does not change your HomeServer administrator password, shared-folder password, web app logins, or Admin Mode PIN.',
      ];
    }
    function keymanExplainCards(node, lines) {
      node.replaceChildren();
      const shown = lines.map(line => {
        const part = document.createElement('p');
        node.append(part);
        return keymanExplain(part, 'card', line);
      }).every(Boolean);
      node.hidden = !shown;
      return shown;
    }
    function keymanFailureReason(result) {
      const signal = [result?.firstMissingSignal, result?.receipt?.firstMissingSignal, result?.receipt?.first_missing_signal]
        .find(value => typeof value === 'string' && value && value !== 'none');
      switch (signal) {
        case 'caduceus-unreachable': case 'caduceus-connect-timeout': case 'caduceus-read-timeout': case 'caduceus-write-timeout':
        case 'caduceus-upstream-failed': case 'caduceus-empty-response': case 'caduceus-read-failed': case 'caduceus-write-failed':
        case 'keyman-crown-timeout-or-unavailable':
        case 'caduceus-attendance-connect-refused': case 'caduceus-attendance-connect-failed': case 'caduceus-attendance-timeout':
        case 'caduceus-attendance-socket-config-failed': case 'caduceus-attendance-write-failed': case 'caduceus-attendance-read-failed':
        case 'caduceus-attendance-task-failed':
          return 'The HomeServer did not answer in time. Check the key slots before you try again.';
        case 'keyman-device-slots-full': return 'This drive has no free key slot.';
        case 'keyman-external-device-not-mounted': return 'No NAS drive is mounted.';
        case 'keyman-device-password-invalid': return 'The current device password was not accepted.';
        case 'keyman-vault-password-invalid': return 'The current vault password was not accepted.';
        case 'keyman-current-password-required': return 'Enter the current password for every selected target.';
        case 'keyman-admin-password-invalid': return 'The current admin password was not accepted.';
        default:
          if (signal && (/^(?:caduceus-attendance-|exousia-pin-)/.test(signal) || ['caduceus-access-refused', 'caduceus-stale-incarnation'].includes(signal))) {
            return 'Admin Mode has ended. Enter Admin Mode and try again.';
          }
          return '';
      }
    }
    async function keymanPost(verb, payload) {
      try {
        const response = await fetch(`/api/caduceus/keyman/${verb}`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(payload) });
        return { httpOk: response.ok, result: await response.json().catch(() => null) };
      } catch (_) {
        return { httpOk: false, result: { firstMissingSignal: 'caduceus-unreachable' } };
      }
    }
    function keymanDeviceName(device) {
      return typeof device === 'string' && /^\/dev\/(?:[A-Za-z0-9][\w.+:@-]*\/)*[A-Za-z0-9][\w.+:@-]*$/.test(device) ? device.split('/').pop() : '';
    }
    function keymanSlotCounts(row) {
      const slots = row?.slots;
      if (row?.is_luks !== true || !slots || ![slots.used, slots.available, slots.total].every(count => Number.isSafeInteger(count) && count >= 0)) return '';
      return `${slots.used} used, ${slots.available} available (total: ${slots.total})`;
    }
    async function submitKeyman(modal, kind, payload, copy) {
      const { httpOk, result } = await keymanPost(kind, payload);
      if (!modal.isConnected) return;
      const rows = result?.receipt?.details?.devices;
      const devices = kind === 'create-key' && Array.isArray(rows) ? rows : [];
      const failed = devices.filter(row => row?.ok === false);
      const allDevicesOk = devices.length > 0 && devices.every(row => row?.ok === true);
      if (httpOk && result?.ok === true && (kind !== 'create-key' || allDevicesOk)) {
        showCoronatioToast(copy.success, 'success');
        closeManagerModal(modal);
        return;
      }
      const partial = failed.length > 0 && devices.some(row => row?.ok === true);
      const lines = partial ? ['Keys created successfully for some devices.'] : [copy.failure];
      if (partial) failed.forEach(({device}) => { if (keymanDeviceName(device)) lines.push(`Failed for ${device}.`); });
      if (partial && failed.some(({device}) => !keymanDeviceName(device))) lines.push('Failed for a drive that could not be identified.');
      const reason = keymanFailureReason(result);
      if (reason) lines.push(reason);
      keymanLines(modal.querySelector('[data-manager-route-state]'), lines);
    }
    function managerKeyModal(kind, opener) {
      if (!Object.hasOwn(keymanActions, kind)) return;
      const copy = keymanActions[kind], create = kind === 'create-key', update = kind === 'update-key';
      const modal = managerModal(kind, opener);
      if (!modal) return;
      const field = selector => modal.querySelector(selector);
      const fields = field('[data-keyman-fields]'), action = field('[data-manager-confirm]');
      const cancel = field('[data-manager-cancel]'), actionLabel = action.textContent;
      const state = field('[data-manager-route-state]'), target = field('[data-manager-target]');
      const strategy = field('[data-manager-strategy]'), device = field('[data-manager-device]');
      const current = field('[data-manager-current-password]'), old = field('[data-manager-old-password]');
      const oldVault = field('[data-manager-old-vault-password]'), currentDevices = field('[data-keyman-current-devices]');
      const password = field(create ? '[data-manager-password]' : '[data-manager-new-password]');
      const confirmation = field('[data-manager-confirm-password]'), match = field('[data-keyman-match]');
      const replaceAckWrap = field('[data-keyman-replace-ack-wrap]');
      const ackSeat = field('[data-keyman-replace-ack]');
      const replaceAck = ackSeat?.matches('input[type="checkbox"]') ? ackSeat : ackSeat?.querySelector('input[type="checkbox"]');
      const controls = () => [...modal.querySelectorAll('input,select')];
      const needsVaultPassword = () => target.value === 'vault' || target.value === 'both';
      const needsDevicePasswords = () => target.value === 'external' || target.value === 'both';
      const devicePasswords = () => [...modal.querySelectorAll('[data-manager-old-device-password]')];
      const devicePasswordsReady = () => {
        const inputs = devicePasswords();
        return Array.isArray(slotRows) && inputs.length > 0 && inputs.every(input => input.value !== '');
      };
      let sending = false, reviewedCreation = null, slotRows, warningShown = true, refreshDriveChoices;
      const currentDriveCensus = () => {
        const owner = adminDiskSnapshotOwner;
        return adminDiskSnapshotCurrent(owner) && owner.dataReady && !owner.stale;
      };
      const validate = () => {
        if (sending) return false;
        const both = Boolean(password?.value && confirmation?.value);
        const matches = both && password.value === confirmation.value;
        if (match) {
          const line = !both ? '' : create ? (matches ? '' : 'Passwords do not match') : matches ? '✓ Passwords match' : '✗ Passwords do not match';
          keymanLines(match, line ? [line] : []);
        }
        const choiceConfirmed = !reviewedCreation || (reviewedCreation.readable && reviewedCreation.target === target.value && reviewedCreation.strategy === strategy.value
          && (strategy.value !== 'replace_primary' || replaceAck?.checked === true));
        const valid = warningShown && choiceConfirmed && (create ? Boolean(matches && Object.hasOwn(keymanTargets, target.value) && Object.hasOwn(keymanOperations, strategy.value)
          && (!needsVaultPassword() || oldVault.value) && (!needsDevicePasswords() || devicePasswordsReady()))
          : update ? Boolean(currentDriveCensus() && device.value && current.value && Object.hasOwn(keymanStrategies, strategy.value)) : Boolean(old.value && matches));
        action.disabled = !valid;
        return valid;
      };
      const paintSlots = () => {
        const node = field('[data-keyman-slots]');
        const lines = [];
        if (create) {
          if (slotRows === undefined) return keymanLines(node, ['Loading key slot information...']);
          if (slotRows === null) return keymanExplain(node, 'refusal', 'Key slot information could not be read.');
          if (target.value !== 'external') {
            const vault = slotRows.find(row => row?.role === 'vault');
            const counts = keymanSlotCounts(vault);
            if (counts) lines.push(`System Vault key slots: ${counts}`);
          }
          if (target.value !== 'vault') {
            const drives = slotRows.filter(row => ['nas', 'nas_backup'].includes(row?.role) && keymanDeviceName(row?.device) && keymanSlotCounts(row));
            drives.forEach(row => lines.push(`${keymanDeviceName(row.device)} key slots: ${keymanSlotCounts(row)}`));
            if (!drives.length) lines.push('No eligible encrypted devices found. Devices must be encrypted and unlocked.');
          }
        } else {
          const counts = keymanSlotCounts(slotRows?.find(row => row?.device === device.value));
          if (counts) lines.push(`Key slots: ${counts}`);
        }
        keymanLines(node, lines);
      };
      const paintTarget = () => {
        const choice = keymanTargets[target.value];
        if (choice) keymanExplain(field('[data-keyman-target-line]'), 'line', choice[0]);
        field('[data-keyman-current-vault]').hidden = !needsVaultPassword();
        currentDevices.hidden = !needsDevicePasswords();
        // The modal reads key status once. Keep the inputs when the target changes so their values survive.
        if (!currentDevices.hidden && Array.isArray(slotRows) && !currentDevices.firstElementChild) {
          const template = document.querySelector('template[data-keyman-current-device-template]');
          for (const row of slotRows) {
            const shortName = keymanDeviceName(row?.device);
            if (row?.role === 'vault' || !shortName) continue;
            const fragment = template.content.cloneNode(true);
            fragment.querySelector('[data-keyman-current-device-label]').textContent = `Current Password for ${shortName}:`;
            fragment.querySelector('[data-manager-old-device-password]').dataset.managerOldDevicePassword = row.device;
            currentDevices.append(fragment);
          }
        }
        paintSlots(); paintStrategy();
      };
      const paintStrategy = () => {
        const choice = (create ? keymanOperations : keymanStrategies)[strategy.value];
        const inline = field('[data-keyman-replace-inline]');
        if (create && strategy.value === 'replace_primary') {
          keymanLines(field('[data-keyman-strategy-line]'), []);
          warningShown = keymanExplainCards(field('[data-keyman-replace-lines]'), keymanReplaceLines(target.value));
          inline.hidden = !warningShown;
        } else {
          if (inline) { field('[data-keyman-replace-lines]').replaceChildren(); inline.hidden = true; }
          if (choice) warningShown = keymanExplain(field('[data-keyman-strategy-line]'), 'line', ...choice);
        }
        validate();
      };
      if (create) {
        keymanExplain(field('[data-keyman-create-intro]'), 'card', 'Choose a new encryption password and write it to the system vault, your mounted NAS drives, or both. Enter your current password(s) below to authorize the change.');
        keymanExplain(field('[data-keyman-password-line]'), 'line', 'Password can contain any characters including letters, numbers, and special symbols.');
        target.addEventListener('change', () => { if (replaceAck) replaceAck.checked = false; paintTarget(); }); paintTarget();
      } else if (update) {
        keymanExplain(field('[data-keyman-update-intro]'), 'card', "Copy this HomeServer's existing NAS key from the vault onto a plugged-in encrypted drive. Enter the drive's current password so the HomeServer can enroll its key.");
        const syncDevice = () => {
          current.value = '';
          field('[data-keyman-device-password]').hidden = !device.value;
          paintSlots(); validate();
        };
        let offeredDrives;
        refreshDriveChoices = () => {
          if (!modal.isConnected) return false;
          const owner = adminDiskSnapshotOwner;
          const drives = owner?.hasSnapshot ? owner.devices : null;
          if (drives && offeredDrives === drives) { validate(); return currentDriveCensus(); }
          offeredDrives = drives;
          const selected = device.value;
          device.options.length = 1;
          const notice = field('[data-keyman-devices]');
          if (!drives) {
            device.value = '';
            syncDevice();
            keymanLines(notice, owner?.error ? [] : ['Loading available devices...']);
            return false;
          }
          for (const row of drives) {
            const encrypted = row.encryption?.state;
            if (encrypted !== 'locked' && encrypted !== 'unlocked') continue;
            const path = '/dev/' + bareDiskName((typeof row.partition === 'string' && row.partition) || row.name);
            if (!keymanDeviceName(path)) continue;
            const model = typeof row.model === 'string' && row.model ? ` (${row.model})` : '';
            device.add(new Option(`${row.name}${model} - ${encrypted === 'locked' ? '🔒 Locked' : '🔓 Unlocked'}`, path));
          }
          device.value = [...device.options].some(option => option.value === selected) ? selected : '';
          if (device.value) { paintSlots(); validate(); }
          else syncDevice();
          if (device.options.length === 1) keymanExplain(notice, 'empty', 'No eligible devices found. Devices must be encrypted and either locked or unlocked.');
          else keymanLines(notice, []);
          return false;
        };
        modal.addEventListener('coronatio:admin-disk-census', refreshDriveChoices);
        refreshDriveChoices();
        device.addEventListener('change', syncDevice);
      } else {
        warningShown = [...modal.querySelectorAll('[data-keyman-admin-warning]')].map((node, index) =>
          keymanExplain(node, 'card', keymanAdminWarnings[index])).every(Boolean);
      }
      if (strategy) { strategy.addEventListener('change', () => { if (replaceAck) replaceAck.checked = false; paintStrategy(); }); paintStrategy(); }
      if (create || update) void keymanPost('key-status', {}).then(({ httpOk, result }) => {
        if (!modal.isConnected) return;
        const rows = result?.receipt?.details?.rows;
        slotRows = httpOk && result?.ok === true && Array.isArray(rows) ? rows : null;
        if (create) paintTarget();
        else paintSlots();
      });
      fields.addEventListener('input', validate);
      fields.addEventListener('change', validate);
      replaceAck?.addEventListener('change', validate);
      const showApproval = review => {
        reviewedCreation = review;
        const active = Boolean(review);
        if (replaceAck) replaceAck.checked = false;
        if (replaceAckWrap) replaceAckWrap.hidden = !(active && review.strategy === 'replace_primary');
        fields.hidden = active;
        field('[data-keyman-approval]').hidden = !active;
        action.textContent = active ? 'Confirm' : actionLabel;
      };
      cancel.addEventListener('click', event => {
        if (!reviewedCreation || sending) return;
        event.stopPropagation(); showApproval(null); validate(); action.focus();
      });
      action.addEventListener('click', async () => {
        if (!modal.isConnected || (update && !refreshDriveChoices()) || !validate()) return;
        if (create && !reviewedCreation) {
          const chosen = keymanTargets[target.value][1];
          const question = keymanExplain(field('[data-keyman-approval-target]'), 'line', `Are you sure you want to set a new encryption key for ${chosen}?`);
          const permanent = keymanExplain(field('[data-keyman-permanent]'), 'line', 'This action is permanent with no backups available.');
          const replaceWarning = field('[data-keyman-replace-warning]');
          const replaceWarningWrap = field('[data-keyman-replace-warning-wrap]');
          const replace = strategy.value === 'replace_primary';
          if (!replace) keymanLines(replaceWarning, []);
          const risk = !replace || keymanExplain(replaceWarning, 'card', `WARNING: This permanent change means the device sticker password will no longer unlock ${chosen}. Extra recovery keys will be removed, and forgotten passwords cannot be recovered.`);
          replaceWarningWrap.hidden = !replace || !risk;
          keymanLines(state, []);
          showApproval({ target: target.value, strategy: strategy.value, readable: question && permanent && risk });
          validate();
          cancel.focus();
          return;
        }
        const payload = create ? { target: target.value, strategy: strategy.value, password: password.value }
          : update ? { device: device.value, strategy: strategy.value, currentPassword: current.value }
            : { oldPassword: old.value, newPassword: password.value };
        if (create && needsVaultPassword()) payload.oldVaultPassword = oldVault.value;
        if (create && needsDevicePasswords()) payload.oldDevicePasswords = Object.fromEntries(devicePasswords().map(input => [input.dataset.managerOldDevicePassword, input.value]));
        sending = true;
        controls().forEach(control => { control.disabled = true; });
        action.disabled = true; action.textContent = copy.busy;
        keymanLines(state, create ? ['This may take up to 5 minutes for multiple devices'] : []);
        try { await submitKeyman(modal, kind, payload, copy); }
        finally {
          modal.querySelectorAll('input[type="password"]').forEach(input => { input.value = ''; });
          sending = false;
          controls().forEach(control => { control.disabled = false; });
          if (create) showApproval(null);
          else action.textContent = actionLabel;
          validate();
          if (modal.isConnected) (current || old || password).focus();
        }
      });
      keymanLines(state, []); validate(); field('input,select')?.focus();
      return modal;
    }
    function managerGuideModal(opener) {
      const modal = managerModal('key-guide', opener);
      if (!modal) return;
      const action = modal.querySelector('[data-manager-confirm]');
      if (action) {
        action.disabled = false;
        action.addEventListener('click', () => closeManagerModal(modal));
      }
    }
    function escapeDiskHtml(value) { const node = document.createElement('span'); node.textContent = String(value); return node.innerHTML; }
    const adminNasSetupRequests = new Set();
    let adminNasSetupInFlight = false;
    function diskCensusDeviceName(device) { return typeof device?.name === 'string' ? device.name : ''; }
    function diskDisplayValue(value) { if (value === null || value === undefined || value === '') return '—'; return typeof value === 'object' ? JSON.stringify(value) : String(value); }
    function diskFormatBytes(bytes) {
      const units = ['B', 'KB', 'MB', 'GB', 'TB', 'PB'];
      let scaled = bytes;
      let unit = 0;
      while (scaled >= 1024 && unit < units.length - 1) {
        scaled /= 1024;
        unit += 1;
      }
      return `${scaled.toFixed(1)} ${units[unit]}`;
    }
    function diskSpaceDisplayValue(value) {
      if (!value || typeof value !== 'object' || Array.isArray(value)) return diskDisplayValue(value);
      const availableBytes = value.availableBytes;
      const sizeBytes = value.sizeBytes;
      if (typeof availableBytes !== 'number' || !Number.isFinite(availableBytes) || availableBytes < 0
          || typeof sizeBytes !== 'number' || !Number.isFinite(sizeBytes) || sizeBytes < 0) {
        return diskDisplayValue(value);
      }
      return `${diskFormatBytes(availableBytes)} free of ${diskFormatBytes(sizeBytes)}`;
    }
    function diskNameCanNormalize(name) { const bare = name.startsWith('/dev/') ? name.slice(5) : name; return bare !== '.' && bare !== '..' && /^[A-Za-z0-9_.-]+$/.test(bare); }
    function diskRowMounted(device) { return (typeof device?.mountpoint === 'string' && device.mountpoint.length > 0) || device?.mounted === true || device?.isMounted === true; }
    function bareDiskName(name) { return typeof name === 'string' ? (name.startsWith('/dev/') ? name.slice(5) : name) : ''; }
    function diskIdentity(name) { return bareDiskName(name); }
    function mountedNameSharesParent(mounted, device) {
      const mountedName = diskIdentity(mounted);
      const parentName = diskIdentity(diskCensusDeviceName(device));
      if (!mountedName || !parentName) return false;
      if (mountedName === parentName) return true;
      const partitionName = diskIdentity(typeof device?.partition === 'string' ? device.partition : '');
      if (partitionName && mountedName === partitionName) return true;
      if (!mountedName.startsWith(parentName)) return false;
      const suffix = mountedName.slice(parentName.length);
      const digits = suffix.startsWith('p') ? suffix.slice(1) : suffix;
      return digits.length > 0 && [...digits].every(digit => digit >= '0' && digit <= '9');
    }
    function diskMetadataProtected(device, { protectNasLabels = true } = {}) {
      const metadata = [device, device?.device, device?.metadata, device?.partitionMetadata].filter(value => value && typeof value === 'object');
      const protectedFlags = ['protected', 'isProtected', 'is_protected', 'system', 'isSystem', 'is_system', 'isSystemDevice', 'isSystemDisk', 'isRoot', 'is_root', 'root', 'rootDevice', 'root_device', 'isVault', 'is_vault', 'vault', 'vaultDevice', 'vault_device', 'isBoot', 'is_boot', 'boot', 'bootDevice', 'boot_device'];
      if (metadata.some(item => protectedFlags.some(flag => item[flag] === true))) return true;
      const identities = metadata.flatMap(item => ['name', 'label', 'path', 'device', 'role', 'id', 'identity'].map(key => item[key]));
      const text = [device?.name, device?.label, device?.device, device?.path, ...identities]
        .filter(value => typeof value === 'string').join(' ').toLowerCase();
      if (/(^|[^a-z0-9])(system|root|vault|boot|efi)([^a-z0-9]|$)/.test(text)) return true;
      if (protectNasLabels && (/homeserver-(primary|backup)-nas/.test(text) || /(^|[^a-z0-9])nas([^a-z0-9]|$)/.test(String(device?.label || '').toLowerCase()))) return true;
      const mapper = device?.encryption?.mapper;
      return typeof mapper === 'string' && mapper.trim().length > 0;
    }
    function protectedDiskParents(devices) {
      const protectedParents = new Set();
      for (const device of devices) {
        const name = diskCensusDeviceName(device);
        if (!name) continue;
        if (diskRowMounted(device) || diskMetadataProtected(device)) protectedParents.add(diskIdentity(name));
        const mountedName = diskCensusDeviceName(device);
        if (diskRowMounted(device) && mountedName) {
          for (const candidate of devices) {
            if (mountedNameSharesParent(mountedName, candidate)) protectedParents.add(diskIdentity(diskCensusDeviceName(candidate)));
          }
        }
      }
      return protectedParents;
    }
    function mountedNasDestinations(owner) {
      return [...new Set(owner.devices.map(device => device?.mountpoint).filter(value => value === '/mnt/nas' || value === '/mnt/nas_backup'))];
    }
    const driveKeyProbes = new Map();
    function driveProbeKey(row) { return `${row?.partition || ''}\u0000${row?.serial || ''}`; }
    function driveKindOf(row) {
      const label = String(row?.label || '').toLowerCase();
      if (driveKeyProbes.get(driveProbeKey(row)) === 'foreign') return 'nas-foreign';
      if (label.includes('homeserver-primary-nas') || row?.mountpoint === '/mnt/nas') return 'nas-primary';
      if (label.includes('homeserver-backup-nas') || row?.mountpoint === '/mnt/nas_backup') return 'nas-backup';
      if (row?.encryption?.state === 'locked') return 'locked-foreign';
      if (row?.blank === true) return 'blank';
      return 'data';
    }
    function driveRoleHeld(census, role) { return census.some(row => row?.label === `homeserver-${role}-nas` || attachedAt(row, role)); }
    function primaryAttached(census) { return census.some(row => row?.mountpoint === '/mnt/nas'); }
    function attachedAt(row, role) { return row?.mountpoint === (role === 'primary' ? '/mnt/nas' : '/mnt/nas_backup'); }
    function makeRoleFor(census) {
      if (!driveRoleHeld(census, 'primary')) return { key: 'make-nas', role: 'primary' };
      if (!driveRoleHeld(census, 'backup')) return { key: 'make-backup', role: 'backup' };
      return null;
    }
    function driveConnectionWord(row) {
      const transport = typeof row?.transport === 'string' ? row.transport.toLowerCase() : '';
      return transport === 'usb' ? 'USB' : transport ? 'internal' : '';
    }
    function driveSizeText(row) {
      if (typeof row?.sizeHuman === 'string' && row.sizeHuman.length > 0) return row.sizeHuman;
      if (typeof row?.sizeBytes === 'number' && Number.isFinite(row.sizeBytes) && row.sizeBytes >= 0) return diskFormatBytes(row.sizeBytes);
      return '—';
    }
    function driveStatusLine(row) {
      const kind = driveKindOf(row);
      if (driveKeyProbes.get(driveProbeKey(row)) === 'duplicate') return "Two drives have the same role. Unplug this HomeServer's NAS first.";
      if (kind === 'nas-foreign') return 'From another HomeServer. Locked with its password.';
      if (kind === 'nas-primary') return attachedAt(row, 'primary') ? 'Your NAS. Ready at /mnt/nas.' : 'Your NAS. Not mounted.';
      if (kind === 'nas-backup') return attachedAt(row, 'backup') ? 'Your backup NAS. Ready at /mnt/nas_backup.' : 'Your backup NAS. Not mounted.';
      if (kind === 'blank') return 'Empty. Nothing on it yet.';
      if (kind === 'locked-foreign') return 'Encrypted and locked. Not a HomeServer drive.';
      return diskRowMounted(row) ? `Mounted at ${row.mountpoint}.` : 'Has data. Not mounted.';
    }
    function driveHintLine(row, census) {
      if (driveKindOf(row) !== 'blank') return '';
      const role = makeRoleFor(census)?.role;
      return role === 'primary' ? 'Tap to set up as your NAS' : role === 'backup' ? 'Tap to set up as your backup' : '';
    }
    function driveOptionsFor(row, census, prefire = null) {
      if (driveKeyProbes.get(driveProbeKey(row)) === 'duplicate') return [];
      const kind = driveKindOf(row);
      const mounted = diskRowMounted(row);
      const diskMounted = row?.diskMounted === true;
      const disk = diskIdentity(diskCensusDeviceName(row));
      const mapper = row?.encryption?.mapper;
      const idle = !mounted && !diskMounted && !mapper;
      const make = makeRoleFor(census);
      const eraseAllowed = prefire?.ok === true && prefire?.lockedIn === false && (make?.role === 'primary' || prefire?.fits === true)
        && typeof prefire?.blank === 'boolean' && !mounted && !diskMounted && !(typeof mapper === 'string' && mapper.trim().length > 0)
        && !diskMetadataProtected(row) && !protectedDiskParents(census).has(disk) && diskNameCanNormalize(diskCensusDeviceName(row)) && make !== null;
      const eraseKey = eraseAllowed ? (prefire.blank ? make.key : 'flash-backup') : null;
      const options = ['drive-health'];
      if (kind === 'nas-foreign') {
        options.push('unlock-foreign');
      } else if (kind === 'nas-primary' || kind === 'nas-backup') {
        const role = kind === 'nas-primary' ? 'primary' : 'backup';
        if (attachedAt(row, role)) {
          options.push('eject-nas');
          if (primaryAttached(census) && census.some(other => attachedAt(other, 'backup'))) options.push('swap-nas');
          if (role === 'primary') options.push('restore-forge');
          return options;
        }
        options.push('try-again');
        if (idle && row.label === `homeserver-${role}-nas`) options.push('unassign-nas');
      } else if (kind === 'data') {
        options.push('open');
        if (primaryAttached(census) && !mounted) options.push('copy-nas');
        if (eraseKey) options.push(eraseKey);
        if (mounted && typeof row?.mountpoint === 'string' && row.mountpoint.startsWith('/mnt/') && row.mountpoint !== '/mnt/nas' && row.mountpoint !== '/mnt/nas_backup') options.push('eject-drive');
      } else if (eraseKey) {
        options.push(eraseKey);
      }
      // The census can show several partitions of the same disk. A sibling may hold it open.
      const protectedForWipe = device => diskRowMounted(device) || device?.diskMounted === true
        || device?.encryption?.mapper || diskMetadataProtected(device, { protectNasLabels: false });
      if (idle && diskNameCanNormalize(disk) && !protectedForWipe(row)
          && !census.some(other => diskIdentity(diskCensusDeviceName(other)) === disk && protectedForWipe(other))) options.push('wipe-drive');
      return options;
    }
    function censusHasPrimaryNas(devices) { return driveRoleHeld(devices, 'primary'); }
    function censusHasMountedNas(devices) {
      return devices.some(device => diskRowMounted(device) && (device?.mountpoint === '/mnt/nas' || device?.mountpoint === '/mnt/nas_backup' || /homeserver-(primary|backup)-nas/.test(String(device?.label || '').toLowerCase())));
    }
    function updateAdminNasStatus(owner) {
      if (!adminDiskSnapshotCurrent(owner)) return;
      const pane = owner.host.closest('[data-pane-panel="admin"]');
      const status = pane?.querySelector('[data-admin-nas-status]');
      if (!status) return;
      const mounts = mountedNasDestinations(owner);
      owner.primaryNasExists = censusHasPrimaryNas(owner.devices) || mounts.includes('/mnt/nas');
      const anyNasMounted = censusHasMountedNas(owner.devices) || mounts.includes('/mnt/nas') || mounts.includes('/mnt/nas_backup');
      status.textContent = anyNasMounted ? 'NAS is ready.' : 'No NAS yet';
      status.dataset.state = anyNasMounted ? 'mounted' : 'empty';
    }
    function setAdminNasSetupStatus(owner, message, state, allowRefresh = false) {
      if (!adminDiskSnapshotCurrent(owner)) return;
      const status = owner.host.closest('[data-pane-panel="admin"]')?.querySelector('[data-admin-nas-status]');
      if (!status) return;
      status.textContent = message;
      status.dataset.state = state;
      if (allowRefresh) {
        const template = owner.host.closest('[data-pane-panel="admin"]')?.querySelector('template[data-nas-census-refresh-template]');
        const refresh = template?.content.firstElementChild?.cloneNode(true);
        if (!refresh) throw new Error('Disk status refresh template unavailable.');
        status.append(document.createTextNode(' '), refresh);
      }
    }
    function renderDriveCard(device, owner) {
      const template = owner.host.closest('[data-pane-panel="admin"]')?.querySelector('template[data-drive-card-template]');
      const card = template?.content.firstElementChild?.cloneNode(true);
      if (!card) throw new Error('Drive card template unavailable.');
      const name = diskCensusDeviceName(device);
      const label = typeof device?.label === 'string' && device.label ? device.label : 'Unlabelled disk';
      const connection = driveConnectionWord(device);
      const hint = driveHintLine(device, owner.devices);
      const space = device?.space;
      const hasSpace = Number.isFinite(space?.availableBytes) && Number.isFinite(space?.sizeBytes) && space.sizeBytes > 0;
      const used = hasSpace ? Math.max(0, Math.min(100, Math.round(100 * (space.sizeBytes - space.availableBytes) / space.sizeBytes))) : 0;
      card.classList.add('disk-item', 'drive-card');
      card.setAttribute('role', 'button'); card.setAttribute('tabindex', '0'); card.setAttribute('aria-haspopup', 'dialog');
      card.dataset.driveDevice = name; card.dataset.driveKind = driveKindOf(device); card.dataset.diskParent = name;
      card.dataset.scaffoldKey = `disk-census-${name || label}`;
      card.querySelector('.disk-name').textContent = label;
      card.querySelector('.drive-card-facts').textContent = `${name}${connection ? ` · ${connection}` : ''}`;
      card.querySelector('.drive-card-status').textContent = driveStatusLine(device);
      const spaceNode = card.querySelector('.drive-card-space'), bar = card.querySelector('.drive-space-bar');
      spaceNode.hidden = !hasSpace; bar.hidden = !hasSpace;
      if (hasSpace) { spaceNode.textContent = diskSpaceDisplayValue(space); card.querySelector('.drive-space-fill').style.width = `${used}%`; }
      const hintNode = card.querySelector('.drive-card-hint'); hintNode.hidden = !hint; hintNode.textContent = hint;
      return card;
    }
    function admittedAdminDiskHost() {
      const family = adminDiskSnapshotFamily;
      if (adminDiskPageHidden || family.authClass !== 'admin' || !headerState.isAdmin || !coronatioAttendanceRuntime.currentAttendance || !sessionLawfulTab(family.paneId) || !viewportFamilyAdmitted(family.paneId)) return null;
      const pane = document.querySelector(`[data-pane-panel="${family.paneId}"]`);
      if (!pane?.isConnected || !pane.classList.contains('active') || pane.hidden || pane.getAttribute('aria-hidden') === 'true' || pane.dataset.viewportFaulted === 'true') return null;
      return pane.querySelector('[data-disk-census-readback]');
    }
    function adminDiskSnapshotCurrent(owner, context = null) {
      return Boolean(owner && adminDiskSnapshotOwner === owner && owner.binding && (!context || context.current()) && scaffoldRegistry.current(owner.binding) && owner.binding.root?.contains(owner.host) && owner.host.isConnected && admittedAdminDiskHost() === owner.host && owner.attendance === coronatioAttendanceRuntime.currentAttendance);
    }
    function driveSnapshotCurrent(owner) {
      if (!owner?.backupOwner) return adminDiskSnapshotCurrent(owner);
      const pane = owner.binding?.root;
      return Boolean(backupDriveOwner === owner && !adminDiskPageHidden && headerState.isAdmin && owner.attendance && owner.attendance === coronatioAttendanceRuntime.currentAttendance && viewportFamilyAdmitted('backblaze') && scaffoldRegistry.current(owner.binding) && pane?.isConnected && pane.contains(owner.host) && owner.host.isConnected);
    }
    let backupDriveOwner = null;
    function refreshAdminKeyDriveChoices() {
      document.querySelectorAll('[data-manager-modal="update-key"]').forEach(modal => modal.dispatchEvent(new Event('coronatio:admin-disk-census')));
    }
    function clearAdminDiskReask(owner) {
      if (owner.reaskTimer !== null) clearTimeout(owner.reaskTimer);
      owner.reaskTimer = null;
    }
    function retireAdminDiskSnapshot() {
      if (!document.querySelector('[data-drive-modal]')?._driveOwner?.backupOwner) closeDriveModal();
      const owner = adminDiskSnapshotOwner;
      adminDiskSnapshotOwner = null; // Revoke write ownership before any old response can settle.
      if (!headerState.isAdmin || !coronatioAttendanceRuntime.currentAttendance || (adminDiskSnapshotLastGood && adminDiskSnapshotLastGood.attendance !== coronatioAttendanceRuntime.currentAttendance)) adminDiskSnapshotLastGood = null;
      if (!owner) return;
      clearAdminDiskReask(owner);
      owner.dataReady = false; owner.stale = true;
      const status = owner.statusNode;
      if (status) {
        status.dataset.state = owner.hasSnapshot ? 'stale' : 'unavailable';
        status.textContent = owner.hasSnapshot
          ? 'Showing the last successful disk status. Refresh it before setup.'
          : 'Disk census ended before a current device list was available.';
      }
      const nasStatus = owner.host?.closest('[data-pane-panel="admin"]')?.querySelector('[data-admin-nas-status]');
      if (nasStatus) {
        nasStatus.textContent = owner.hasSnapshot
          ? 'NAS status may be stale; refresh the disk status before setup.'
          : 'NAS status is unavailable until a disk census completes.';
        nasStatus.dataset.state = owner.hasSnapshot ? 'stale' : 'unknown';
      }
      if (owner.binding) scaffoldRegistry.clearRetry(owner.binding, 'admin-disk-census');
      owner.devices = [];
      owner.protectedParents?.clear();
      owner.primaryNasExists = false;
      owner.hasSnapshot = false;
      owner.binding = null;
      owner.host = null;
      owner.attendance = null;
      owner.promise = null;
      owner.task = null;
      owner.onFailure = null;
      refreshAdminKeyDriveChoices();
    }
    function scrubAdminDiskSnapshot() {
      closeDriveModal();
      const owner = adminDiskSnapshotOwner;
      const retainedHost = owner?.host;
      adminDiskSnapshotOwner = null;
      adminDiskSnapshotLastGood = null;
      scaffoldRegistry.retire('admin', 'Admin authority lost');
      if (owner) {
        clearAdminDiskReask(owner);
        owner.dataReady = false;
        owner.stale = true;
        owner.devices = [];
        owner.protectedParents?.clear();
        owner.primaryNasExists = false;
        owner.hasSnapshot = false;
        owner.error = '';
        owner.binding = null;
        owner.host = null;
        owner.attendance = null;
        owner.promise = null;
        owner.task = null;
        owner.onFailure = null;
      }
      refreshAdminKeyDriveChoices();
      const pane = document.querySelector('[data-pane-panel="admin"]');
      const hosts = new Set([retainedHost, ...(pane?.querySelectorAll('[data-disk-census-readback]') || [])].filter(Boolean));
      hosts.forEach(host => {
        if (host.previousElementSibling?.matches('[data-admin-disk-read-status]')) host.previousElementSibling.remove();
        host.replaceChildren();
        const status = document.createElement('p');
        status.dataset.adminDiskReadStatus = '';
        status.dataset.state = 'unavailable';
        status.setAttribute('role', 'status');
        status.textContent = 'Admin access ended; disk observations were cleared.';
        host.appendChild(status);
      });
      pane?.querySelectorAll('[data-admin-nas-status]').forEach(node => {
        node.textContent = 'Admin access ended; NAS status is unavailable.';
        node.dataset.state = 'unknown';
      });
    }
    window.addEventListener('coronatio:privileged-state-retired', scrubAdminDiskSnapshot);
    window.addEventListener('coronatio:native-pane-reset', event => {
      const detail = event.detail || {}, pane = detail.pane, owner = adminDiskSnapshotOwner;
      if (detail.id !== 'admin' || !(pane instanceof Element) || !pane.isConnected || document.querySelector('[data-pane-panel="admin"]') !== pane) return;
      if (owner && adminDiskSnapshotCurrent(owner)) return;
      if (owner?.host?.isConnected && owner.host.closest('[data-pane-panel="admin"]') !== pane) return;
      adminDiskSnapshotLastGood = null;
      retireAdminDiskSnapshot();
    });
    function adminDiskReadStatus(owner, message, state = 'pending', retry = false) {
      if (!adminDiskSnapshotCurrent(owner)) return;
      let node = owner.statusNode;
      if (!node && owner.host.previousElementSibling?.matches('[data-admin-disk-read-status]')) node = owner.host.previousElementSibling;
      if (!message) { node?.remove(); owner.statusNode = null; return; }
      if (!node) { node = document.createElement('p'); node.dataset.adminDiskReadStatus = ''; node.setAttribute('role', 'status'); node.setAttribute('aria-live', 'polite'); owner.host.insertAdjacentElement('beforebegin', node); }
      owner.statusNode = node;
      node.dataset.state = state; node.textContent = message;
      node.querySelectorAll('[data-native-read-retry]').forEach(button => button.remove());
      if (retry) { const button = document.createElement('button'); button.type = 'button'; button.dataset.nativeReadGuest = 'admin'; button.dataset.nativeReadRetry = 'admin-disk-census'; button.textContent = 'Retry'; node.append(document.createTextNode(' '), button); }
    }
    function diskCensusScalar(value) {
      if (typeof value === 'string' || typeof value === 'boolean') return value;
      if (typeof value === 'number' && Number.isFinite(value)) return value;
      return null;
    }
    const diskCensusProtectionFlags = ['protected', 'isProtected', 'is_protected', 'system', 'isSystem', 'is_system', 'isSystemDevice', 'isSystemDisk', 'isRoot', 'is_root', 'root', 'rootDevice', 'root_device', 'isVault', 'is_vault', 'vault', 'vaultDevice', 'vault_device', 'isBoot', 'is_boot', 'boot', 'bootDevice', 'boot_device'];
    const diskCensusIdentityFields = ['name', 'label', 'path', 'device', 'role', 'id', 'identity'];
    function diskCensusMetadata(value) {
      if (!value || typeof value !== 'object' || Array.isArray(value)) return null;
      const normalized = {};
      diskCensusProtectionFlags.forEach(key => { if (value[key] === true) normalized[key] = true; });
      diskCensusIdentityFields.forEach(key => { if (typeof value[key] === 'string') normalized[key] = value[key]; });
      return normalized;
    }
    function diskCensusDevices(payload) {
      if (!Array.isArray(payload?.devices)) throw new Error('Available devices could not be read: device list missing.');
      return payload.devices.map(device => {
        if (!device || typeof device !== 'object' || Array.isArray(device)) throw new Error('Available devices could not be read: a device row is invalid.');
        const encryption = device.encryption && typeof device.encryption === 'object' && !Array.isArray(device.encryption) ? device.encryption : {};
        const space = device.space && typeof device.space === 'object' && !Array.isArray(device.space) ? device.space : null;
        const normalized = {
          name: typeof device.name === 'string' ? device.name : '', label: diskCensusScalar(device.label),
          partition: typeof device.partition === 'string' ? device.partition : diskCensusMetadata(device.partition),
          foreign: diskCensusScalar(device.foreign), fstype: diskCensusScalar(device.fstype), sizeBytes: diskCensusScalar(device.sizeBytes),
          blank: diskCensusScalar(device.blank), model: diskCensusScalar(device.model), transport: diskCensusScalar(device.transport),
          serial: diskCensusScalar(device.serial), sizeHuman: diskCensusScalar(device.sizeHuman),
          mountpoint: diskCensusScalar(device.mountpoint), mounted: device.mounted === true, isMounted: device.isMounted === true, diskMounted: device.diskMounted === true,
          encryption: { state: diskCensusScalar(encryption.state), mapper: diskCensusScalar(encryption.mapper) },
          space: space ? { availableBytes: diskCensusScalar(space.availableBytes), sizeBytes: diskCensusScalar(space.sizeBytes) } : diskCensusScalar(device.space),
          device: typeof device.device === 'string' ? device.device : diskCensusMetadata(device.device),
          metadata: diskCensusMetadata(device.metadata), partitionMetadata: diskCensusMetadata(device.partitionMetadata)
        };
        diskCensusProtectionFlags.forEach(key => { if (device[key] === true) normalized[key] = true; });
        diskCensusIdentityFields.forEach(key => { if (typeof device[key] === 'string') normalized[key] = device[key]; });
        return normalized;
      });
    }
    function copyDiskCensusDevices(devices) {
      return devices.map(device => ({
        ...device,
        partition: device.partition && typeof device.partition === 'object' ? { ...device.partition } : device.partition,
        encryption: { ...(device.encryption || {}) },
        space: device.space && typeof device.space === 'object' ? { ...device.space } : device.space,
        device: device.device && typeof device.device === 'object' ? { ...device.device } : device.device,
        metadata: device.metadata ? { ...device.metadata } : device.metadata,
        partitionMetadata: device.partitionMetadata ? { ...device.partitionMetadata } : device.partitionMetadata
      }));
    }
    function adminDiskCensusMarkup(owner) {
      const fragment = document.createDocumentFragment();
      if (owner.devices.length) owner.devices.forEach(device => fragment.appendChild(renderDriveCard(device, owner)));
      else {
        const template = owner.host.closest('[data-pane-panel="admin"]')?.querySelector('template[data-drive-empty-template]');
        const card = template?.content.firstElementChild?.cloneNode(true);
        if (!card) throw new Error('Empty drive template unavailable.');
        card.classList.add('disk-item', 'empty'); card.dataset.scaffoldKey = 'disk-census-empty';
        fragment.appendChild(card);
      }
      return fragment;
    }
    function reconcileAdminDiskSnapshot() {
      const host = admittedAdminDiskHost();
      if (adminDiskSnapshotOwner && (!host || !adminDiskSnapshotCurrent(adminDiskSnapshotOwner))) retireAdminDiskSnapshot();
      if (host) return hydrateDiskCensus();
      return Promise.resolve([]);
    }
    function runAdminDiskCensus(owner, supersede = false) {
      const reask = () => {
        if (owner.reaskTimer !== null) return;
        owner.reaskTimer = setTimeout(() => {
          owner.reaskTimer = null;
          if (owner.lastAnswerStale && adminDiskSnapshotCurrent(owner)) void runAdminDiskCensus(owner);
        }, 2500);
      };
      const task = async context => {
        if (!adminDiskSnapshotCurrent(owner, context)) return true;
        clearAdminDiskReask(owner);
        owner.dataReady = false; owner.stale = true; owner.error = '';
        if (!owner.lastAnswerStale) {
          owner.host.setAttribute('aria-busy', 'true');
          adminDiskReadStatus(owner, 'Reading current disk status…');
          if (!adminDiskSnapshotCurrent(owner, context)) return true;
          const nasStatus = owner.host.closest('[data-pane-panel="admin"]')?.querySelector('[data-admin-nas-status]');
          if (nasStatus) { nasStatus.textContent = 'Reading current disk status…'; nasStatus.dataset.state = 'pending'; }
        }
        refreshAdminKeyDriveChoices();
        if (!adminDiskSnapshotCurrent(owner, context)) return true;
        const path = adminDiskSnapshotFamily.snapshotRoutes[0];
        const payload = await context.fetchJson(path);
        if (!adminDiskSnapshotCurrent(owner, context)) return true;
        if (payload?.schema !== 'caduceus.disk.census.v1' && !caduceusReceiptMatchesPath(payload, '/api/v1/storage/disk-census/read-the-filtered-block-device-census-of-this-body-with-its-space-usage')) throw new Error('Available devices could not be read: unexpected response schema.');
        const devices = diskCensusDevices(payload);
        const stale = payload.stale === true;
        if (!stale) {
          await probeForeignDrives(devices);
          if (!adminDiskSnapshotCurrent(owner, context)) return true;
        }
        owner.devices = devices; owner.protectedParents = protectedDiskParents(devices);
        owner.dataReady = !stale; owner.stale = stale; owner.hasSnapshot = true; owner.error = '';
        owner.lastAnswerStale = stale;
        owner.observedAt = stale ? (payload.observedAt ?? null) : Date.now();
        if (!adminDiskSnapshotCurrent(owner, context)) return true;
        if (!stale) {
          owner.nasSetupStateUnknown = false;
          updateAdminNasStatus(owner);
        }
        if (!adminDiskSnapshotCurrent(owner, context)) return true;
        morphLivePane(owner.host, adminDiskCensusMarkup(owner));
        if (!adminDiskSnapshotCurrent(owner, context)) return true;
        owner.host.dataset.scaffoldState = 'ready';
        delete owner.host.dataset.scaffoldPending;
        owner.host.setAttribute('aria-busy', 'false');
        adminDiskReadStatus(owner, stale ? 'Showing the drives last seen. Checking for changes…' : '', stale ? 'stale' : 'ready');
        if (!adminDiskSnapshotCurrent(owner, context)) return true;
        if (stale) reask();
        else adminDiskSnapshotLastGood = { attendance: owner.attendance, devices: copyDiskCensusDevices(owner.devices), protectedParents: new Set(owner.protectedParents), primaryNasExists: owner.primaryNasExists, hasSnapshot: true, observedAt: owner.observedAt };
        refreshAdminKeyDriveChoices();
        return devices;
      };
      const onFailure = ({ current, reason }) => {
        if (!current() || !adminDiskSnapshotCurrent(owner)) return;
        if (owner.lastAnswerStale) { reask(); return; }
        owner.dataReady = false; owner.stale = true; owner.error = reason || 'Read failed';
        if (!owner.hasSnapshot) { owner.host.replaceChildren(); owner.host.dataset.scaffoldState = 'fault'; }
        delete owner.host.dataset.scaffoldPending;
        owner.host.setAttribute('aria-busy', 'false');
        adminDiskReadStatus(owner, owner.error, 'fault', true);
        if (!adminDiskSnapshotCurrent(owner)) return;
        const nasStatus = owner.host.closest('[data-pane-panel="admin"]')?.querySelector('[data-admin-nas-status]');
        if (!adminDiskSnapshotCurrent(owner)) return;
        if (nasStatus) { nasStatus.textContent = 'NAS status unknown until the disk census refreshes.'; nasStatus.dataset.state = 'unknown'; }
        refreshAdminKeyDriveChoices();
      };
      owner.task = task; owner.onFailure = onFailure;
      owner.promise = scaffoldRegistry.run(owner.binding, 'admin-disk-census', task, { slots: [], timeoutMs: adminDiskSnapshotFamily.timeoutMs, slowMs: 750, supersede, onFailure });
      return owner.promise;
    }
    function hydrateDiskCensus() {
      const host = admittedAdminDiskHost();
      if (!host) { retireAdminDiskSnapshot(); return Promise.resolve([]); }
      const binding = scaffoldRegistry.capture('admin');
      if (!binding || !binding.root?.contains(host)) return Promise.resolve([]);
      if (adminDiskSnapshotCurrent(adminDiskSnapshotOwner)) return adminDiskSnapshotOwner.promise;
      retireAdminDiskSnapshot();
      const attendance = coronatioAttendanceRuntime.currentAttendance;
      if (adminDiskSnapshotLastGood && adminDiskSnapshotLastGood.attendance !== attendance) adminDiskSnapshotLastGood = null;
      const retained = adminDiskSnapshotLastGood?.attendance === attendance ? adminDiskSnapshotLastGood : null;
      const owner = { binding, host, attendance, devices: retained ? copyDiskCensusDevices(retained.devices) : [], protectedParents: new Set(retained?.protectedParents || []), primaryNasExists: retained?.primaryNasExists === true, hasSnapshot: retained?.hasSnapshot === true, observedAt: retained?.observedAt || null, dataReady: false, stale: true, lastAnswerStale: false, reaskTimer: null, error: '', promise: null, task: null, onFailure: null, nasSetupStateUnknown: false };
      adminDiskSnapshotOwner = owner;
      return runAdminDiskCensus(owner, Boolean(binding.runs.has('admin-disk-census')));
    }
    function refreshAdminDiskCensus() {
      const owner = adminDiskSnapshotOwner;
      if (adminDiskSnapshotCurrent(owner)) return runAdminDiskCensus(owner, false);
      return hydrateDiskCensus();
    }
    const adminDiskHostObserver = new MutationObserver(records => {
      if (backupDriveOwner && !driveSnapshotCurrent(backupDriveOwner)) { closeDriveModal(); backupDriveOwner = null; }
      const owner = adminDiskSnapshotOwner;
      if (owner && records.some(record => [...record.removedNodes].some(node => node === owner.host || node.contains?.(owner.host)))) retireAdminDiskSnapshot();
      reconcileAdminDiskSnapshot();
    });
    if (immortalFloorGuestSlot) adminDiskHostObserver.observe(immortalFloorGuestSlot, { childList: true, subtree: true, attributes: true, attributeFilter: ['class', 'hidden', 'aria-hidden', 'data-viewport-faulted'] });
    document.body.addEventListener('htmx:beforeCleanupElement', event => {
      const target = event.detail?.elt;
      const host = adminDiskSnapshotOwner?.host;
      if (host && (target === host || target?.contains?.(host))) retireAdminDiskSnapshot();
    });
    window.addEventListener('pagehide', () => { adminDiskPageHidden = true; retireAdminDiskSnapshot(); });
    window.addEventListener('pageshow', () => { adminDiskPageHidden = false; reconcileAdminDiskSnapshot(); });
    function nasReceiptHasFailure(result) {
      const negative = result?.ok === false || result?.success === false || result?.converged === false || result?.rolledBack === true;
      const failure = result?.failure !== undefined && result.failure !== null && result.failure !== false && result.failure !== '';
      const failedStep = Array.isArray(result?.steps) && result.steps.some(step => step?.ok === false);
      return negative || failure || failedStep;
    }
    const nasSetupPath = '/api/v1/storage/nas/setup';
    function nasReceiptSucceeded(result, responseOk) {
      if (!responseOk) return false;
      let projection;
      if (result?.schema === 'caduceus.chord.receipt.v1') {
        const failure = result.failure !== undefined && result.failure !== null && result.failure !== false && result.failure !== '';
        if (result.routine_id !== 'storage/nas/setup' || result.ok !== true || result.success === false || result.converged === false || result.rolledBack === true || failure || (result.failedStage != null && result.failedStage !== '')) return false;
        projection = result.face;
        if (projection?.schema !== 'caduceus.nas.setup.v1') return false;
      } else {
        if (result?.schema !== 'caduceus.nas.setup.v1' && !caduceusReceiptMatchesPath(result, nasSetupPath)) return false;
        projection = result;
      }
      return (projection.ok === true || projection.success === true) && !nasReceiptHasFailure(projection);
    }
    function receiptFieldText(value) {
      if (value === undefined) return 'not reported';
      if (value === null) return 'null';
      return typeof value === 'object' ? JSON.stringify(value) : String(value);
    }
    function renderNasSetupReceipt(owner, result, responseOk, responseStatus) {
      if (!adminDiskSnapshotCurrent(owner)) return;
      const pane = owner.host.closest('[data-pane-panel="admin"]');
      const target = pane?.querySelector('[data-admin-nas-setup-result]');
      if (!target) return;
      const success = nasReceiptSucceeded(result, responseOk);
      target.replaceChildren();
      target.dataset.state = success ? 'success' : 'error';
      const summary = document.createElement('p');
      summary.className = success ? 'nas-setup-outcome success' : 'nas-setup-outcome error';
      summary.textContent = success ? 'NAS is ready.' : 'NAS setup could not finish.';
      target.appendChild(summary);
      const faceSteps = result?.face?.steps;
      let steps = Array.isArray(faceSteps) ? faceSteps : [];
      if (!steps.length && Array.isArray(result?.stages)) {
        steps = result.stages.flatMap(stage =>
          Array.isArray(stage?.receipt?.steps) ? stage.receipt.steps : []);
      }
      if (steps.length) {
        const list = document.createElement('ol');
        list.className = 'nas-setup-steps';
        for (const item of steps) {
          const row = document.createElement('li');
          row.dataset.state = item?.ok === true ? 'success' : item?.ok === false ? 'failure' : 'unknown';
          const title = document.createElement('strong');
          const stepName = typeof item?.step === 'string' && item.step.trim() ? item.step : 'Unidentified step';
          title.textContent = item?.ok === true ? `Passed — ${stepName}` : item?.ok === false ? `Failed — ${stepName}` : `Not confirmed — ${stepName}`;
          row.appendChild(title);
          list.appendChild(row);
        }
        target.appendChild(list);
      } else {
        const missing = document.createElement('p');
        missing.textContent = 'The receipt contained no step readbacks.';
        target.appendChild(missing);
      }
      const details = document.createElement('details');
      const summaryNode = document.createElement('summary');
      summaryNode.textContent = 'Receipt details';
      const facts = document.createElement('p');
      facts.className = 'nas-setup-root-facts';
      facts.textContent = `HTTP ${responseStatus || 'unavailable'} · ok=${receiptFieldText(result?.ok)} · success=${receiptFieldText(result?.success)} · converged=${receiptFieldText(result?.converged)} · failure=${receiptFieldText(result?.failure)} · rolledBack=${receiptFieldText(result?.rolledBack)}`;
      const raw = document.createElement('pre');
      raw.textContent = result === null ? 'No JSON receipt was returned.' : JSON.stringify(result, null, 2);
      details.append(summaryNode, facts, raw);
      target.appendChild(details);
    }

    function openNasSetupConfirmation(owner, name, requestedRole = null, flash = false) {
      if (!driveSnapshotCurrent(owner) || !owner.dataReady || owner.stale || adminNasSetupInFlight || adminNasSetupRequests.has(diskIdentity(name))) return;
      const device = owner.devices.find(item => diskCensusDeviceName(item) === name);
      if (!device || !owner.dataReady || owner.stale || owner.nasSetupStateUnknown || owner.protectedParents.has(diskIdentity(name)) || !diskNameCanNormalize(name)) return;
      const role = requestedRole || (owner.primaryNasExists ? 'backup' : 'primary');
      const opener = owner.host.querySelector(`[data-drive-card][data-drive-device="${CSS.escape(name)}"]`);
      closeDriveModal();
      const modal = managerModal('nas-setup', opener);
      if (!modal) return;
      const foreignFilesystem = typeof device.foreign === 'string' && device.foreign ? ` (${device.foreign})` : '';
      modal.querySelector('[data-nas-setup-device]').textContent = name;
      modal.querySelector('[data-nas-setup-filesystem]').textContent = foreignFilesystem;
      modal.querySelector('[data-nas-setup-role]').textContent = role;
      const input = modal.querySelector('[data-nas-setup-confirmation]');
      const pin = modal.querySelector('[data-nas-setup-pin]');
      const confirm = modal.querySelector('[data-manager-confirm]');
      const state = modal.querySelector('[data-nas-setup-state]');
      if (flash) confirm.textContent = 'Flash it';
      let pinVerificationInFlight = false;
      const current = () => modal.isConnected && modal.open && driveSnapshotCurrent(owner) && owner.dataReady
        && !owner.stale && !owner.nasSetupStateUnknown && !adminNasSetupInFlight
        && !adminNasSetupRequests.has(diskIdentity(name));
      const validate = () => {
        confirm.disabled = input.value !== name || !pin.value || !current()
          || pinVerificationInFlight || modal.dataset.setupStarted === 'true';
      };
      input.addEventListener('input', validate);
      pin.addEventListener('input', validate);
      confirm.addEventListener('click', async () => {
        if (modal.dataset.setupStarted === 'true' || pinVerificationInFlight || input.value !== name || !pin.value || !current()) return;
        pinVerificationInFlight = true;
        input.disabled = true;
        pin.disabled = true;
        confirm.disabled = true;
        state.textContent = 'Checking PIN…';
        try {
          const verifyResponse = await fetch('/api/v1/exousia/verify', {method:'POST', headers:{'Content-Type':'application/json'}, body:(() => { const json = JSON.stringify({pin:pin.value}); pin.value = ''; return json; })()});
          const verified = await verifyResponse.json().catch(() => null);
          if (verified?.unavailable || !verifyResponse.ok) { state.textContent = "The PIN check isn't available right now."; return; }
          if (verified?.verified !== true) { state.textContent = "That PIN isn't right."; return; }
          if (!current() || input.value !== name) return;
          await sendSetup();
        } catch (_) { state.textContent = "The PIN check isn't available right now."; }
        finally {
          pin.value = '';
          pinVerificationInFlight = false;
          if (modal.dataset.setupStarted !== 'true') { input.disabled = false; pin.disabled = false; }
          validate();
        }
      });
      async function sendSetup() {
        if (modal.dataset.setupStarted === 'true' || input.value !== name || !current()) return;
        modal.dataset.setupStarted = 'true';
        input.disabled = true;
        pin.disabled = true;
        confirm.disabled = true;
        adminNasSetupRequests.add(diskIdentity(name));
        adminNasSetupInFlight = true;
        state.textContent = 'Preparing this disk…';
        let result = null;
        let responseOk = false;
        let responseStatus = 0;
        try {
          const response = await fetch(nasSetupPath, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ device: '/dev/' + bareDiskName(name), role, confirmation: '/dev/' + bareDiskName(input.value), flash }) });
          responseStatus = response.status;
          responseOk = response.ok;
          result = await response.json().catch(() => null);
          const success = nasReceiptSucceeded(result, responseOk);
          state.textContent = success ? 'NAS is ready.' : driveSignalWords(result?.firstMissingSignal);
          if (role === 'primary' && success) owner.primaryNasExists = true;
          if (!success) owner.nasSetupStateUnknown = true;
          renderNasSetupReceipt(owner, result, responseOk, responseStatus);
          setAdminNasSetupStatus(owner, success ? 'NAS is ready.' : 'NAS setup could not finish. Disk status is unknown; read it again before another setup.', success ? 'ready' : 'unknown', !success);
        } catch (_) {
          result = { schema: 'coronatio.storage.nas.setup.transport-error.v1', ok: false, failure: 'No setup receipt was returned.' };
          state.textContent = 'NAS setup could not finish.';
          owner.nasSetupStateUnknown = true;
          renderNasSetupReceipt(owner, result, false, 0);
          setAdminNasSetupStatus(owner, 'NAS setup could not finish. Disk status is unknown; read it again before another setup.', 'unknown', true);
        } finally {
          adminNasSetupInFlight = false;
          modal.querySelectorAll('[data-manager-close]').forEach(button => { button.disabled = false; });
          if (admittedAdminDiskHost() === owner.host && owner.attendance === coronatioAttendanceRuntime.currentAttendance) {
            refreshAdminDiskCensus();
          }
        }
      }
      validate();
      input.focus();
    }
    let driveRequestInFlight = false;
    function closeDriveModal(modal = document.querySelector('[data-drive-modal]')) {
      if (!modal) return;
      modal.querySelector('dialog#drive-lifecycle-confirmation [data-modal-dismiss]')?.click();
      if (modal instanceof HTMLDialogElement && modal.open) modal.close();
      modal.remove();
      if (!document.querySelector('dialog.crown-dialog:modal')) document.body.classList.remove('crown-dialog-open');
    }
    function driveReceiptLine(status, body) {
      try {
        if (status === 0) return 'The drive action did not reach the crown.';
        if (status === 501 && body?.firstMissingSignal === 'coronatio-caduceus-route-translation-required') return 'This drive action is not available yet.';
        if (body?.ok === true && body?.started === true) return typeof body.unit === 'string' ? `Started as ${body.unit}.` : 'Started.';
        if (body?.ok === true) return 'Done.';
        const signal = typeof body?.firstMissingSignal === 'string' && body.firstMissingSignal ? ` Refused: ${body.firstMissingSignal}.` : '';
        return `The drive did not answer ok; the receipt is below.${signal}`;
      } catch (_) { return 'The drive action did not reach the crown.'; }
    }
    function driveShowReceipt(modal, body) {
      const container = modal.querySelector('[data-drive-receipt]');
      container.replaceChildren();
      const details = document.createElement('details');
      const summary = document.createElement('summary');
      summary.textContent = 'Receipt details';
      const raw = document.createElement('pre');
      raw.textContent = JSON.stringify(body, null, 2);
      details.append(summary, raw);
      container.appendChild(details);
    }
    function driveShowShare(modal, body) {
      const container = modal.querySelector('[data-drive-share]');
      container.replaceChildren();
      const title = document.createElement('p');
      title.textContent = 'Share address';
      container.appendChild(title);
      for (const value of [body?.uri, body?.unc]) {
        const line = document.createElement('p');
        const address = typeof value === 'string' ? value : '—';
        const text = document.createElement('span');
        text.textContent = address;
        line.appendChild(text);
        if (typeof value === 'string' && value) {
          const template = document.querySelector('template[data-drive-copy-template]');
          const copy = template?.content.firstElementChild?.cloneNode(true);
          if (!copy) throw new Error('Drive copy template unavailable.');
          copy.addEventListener('click', async () => { try { await navigator.clipboard.writeText(address); } catch (_) {} });
          line.append(document.createTextNode(' '), copy);
        }
        container.appendChild(line);
      }
      if (body?.viewer?.state === 'opened') {
        const screen = document.createElement('p');
        screen.textContent = 'Opening on this screen…';
        container.appendChild(screen);
      }
    }
    async function drivePost(path, body) {
      const response = await fetch(path, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });
      return { response, body: await response.json() };
    }
    async function probeForeignDrives(devices) {
      for (const row of devices) {
        const label = String(row?.label || '');
        const role = label === 'homeserver-primary-nas' ? 'primary' : label === 'homeserver-backup-nas' ? 'backup' : '';
        if (!role || diskRowMounted(row) || row?.encryption?.state !== 'locked' || typeof row.partition !== 'string' || !row.partition || driveKeyProbes.has(driveProbeKey(row))) continue;
        let classification = 'unknown';
        try {
          const first = await drivePost('/api/v1/storage/nas/key/probe', { key_role: role, partition: '/dev/' + row.partition });
          if (String(first.body?.firstMissingSignal || '').includes('partlabel-duplicate')) classification = 'duplicate';
          else if (first.body?.state === 'key-mismatched') {
            const second = await drivePost('/api/v1/storage/nas/key/probe', { key_role: role === 'primary' ? 'backup' : 'primary', partition: '/dev/' + row.partition });
            if (String(second.body?.firstMissingSignal || '').includes('partlabel-duplicate')) classification = 'duplicate';
            else if (second.body?.state === 'key-mismatched') classification = 'foreign';
          }
        } catch (_) { /* an unobserved key leaves today's card unchanged */ }
        driveKeyProbes.set(driveProbeKey(row), classification);
      }
    }
    function driveSignalWords(signal) {
      const messages = {
        'nas-drive-not-blank': 'This drive holds files. Flash it to use it.',
        'nas-backup-too-small': 'This drive is too small for your NAS.',
        'nas-main-size-unknown': 'Plug in your NAS first.',
        'nas-prefire-unavailable': "The drive check isn't available right now.",
        'nas-rekey-old-password-mismatched': "That password doesn't open this drive.",
        'nas-rekey-no-free-slot': 'This drive has no room for another password.',
        'nas-rekey-drive-busy': 'The drive is busy. Try again in a moment.',
        'nas-rekey-own-key-unavailable': "This HomeServer's keys aren't available. Unlock the vault first.",
        'agathodaimon-nas-partlabel-already-taken': 'Another drive already has that role. Unplug it first.',
        'agathodaimon-nas-partlabel-duplicate': 'Another drive already has that role. Unplug it first.',
        'forgejo-nas-restore-forge-holds-own-work': 'Your Git server already holds your own repositories, so nothing was replaced.',
        'forgejo-nas-restore-busy': 'Another backup is using the drive. Try again in a few minutes.',
        'forgejo-nas-restore-source-missing': "This HomeServer's NAS isn't attached.",
        'forgejo-nas-restore-source-invalid': 'The saved Git server copy could not be read.',
        'forgejo-nas-restore-stop-failed': 'The Git server could not be stopped.',
        'forgejo-nas-restore-db-failed': 'The Git server database could not be restored.',
        'forgejo-nas-restore-copy-failed': 'The Git server files could not be restored.',
        'forgejo-nas-restore-start-failed': 'The Git server could not be started.',
        'forgejo-nas-restore-launch-failed': 'The restore could not be started.',
        'forgejo-nas-restore-forge-unobserved': 'The Git server could not be checked.',
        'forgejo-nas-restore-owner-rekey-failed': 'The Git server owner could not be updated.',
        'forgejo-nas-restore-ci-adopt-failed': 'The build service could not be restored.'
      };
      return messages[signal] || signal || 'The drive did not answer.';
    }
    function openForeignUnlock(owner, row, opener) {
      const taken = role => owner.devices.some(other => other !== row && other.label === `homeserver-${role}-nas`);
      const primary = taken('primary'), backup = taken('backup');
      const modal = managerModal('nas-foreign-unlock', opener);
      if (!modal) return;
      const password = modal.querySelector('[data-foreign-password]'), role = modal.querySelector('[data-foreign-role]'), confirm = modal.querySelector('[data-manager-confirm]');
      for (const [value, occupied, caption] of [['primary', primary, 'NAS'], ['backup', backup, 'backup drive']]) {
        const option = role.querySelector(`option[value="${value}"]`);
        option.disabled = occupied;
        if (occupied) option.textContent += ` — Unplug this HomeServer's ${caption} first`;
      }
      if (!primary) role.value = 'primary';
      const validate = () => { confirm.disabled = !password.value || !role.value || taken(role.value) || driveRequestInFlight; };
      password.addEventListener('input', validate); role.addEventListener('change', validate); validate();
      confirm.addEventListener('click', async () => {
        if (!driveSnapshotCurrent(owner) || !owner.dataReady || owner.stale || !password.value || !role.value || taken(role.value) || driveRequestInFlight) return;
        const chosen = role.value, steps = modal.querySelector('[data-foreign-steps]');
        const status = modal.querySelector('[data-manager-route-state]');
        driveKeyProbes.delete(driveProbeKey(row)); driveRequestInFlight = true; confirm.disabled = true;
        const step = (name, message) => { const item = document.createElement('li'); item.textContent = `${name}: ${message}`; steps.appendChild(item); };
        try {
          const response = await fetch('/api/v1/storage/nas/key/rekey', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: (() => { const json = JSON.stringify({key_role: chosen, partition: '/dev/' + row.partition, oldPassword: password.value, keepOld: modal.querySelector('[data-foreign-keep] input').checked}); password.value = ''; return json; })() });
          const result = await response.json();
          if (!response.ok || result?.ok !== true) { const text = driveSignalWords(result?.firstMissingSignal); step('Unlock', text); status.textContent = text; return; }
          step('Unlock', 'Done.');
          const target = `homeserver-${chosen}-nas`;
          if (row.label !== target) {
            const assigned = await drivePost('/api/v1/storage/disk/partlabel/assign', {current_label: row.label, label: target});
            if (!assigned.response.ok || assigned.body?.ok !== true) { const text = driveSignalWords(assigned.body?.firstMissingSignal); step('Set role', text); status.textContent = text; return; }
            step('Set role', 'Done.');
          }
          const attached = await drivePost('/api/v1/storage/nas/attach', {role: chosen});
          if (!attached.response.ok || attached.body?.ok !== true) { const text = driveSignalWords(attached.body?.firstMissingSignal); step('Attach', text); status.textContent = text; return; }
          step('Attach', 'Done.'); status.textContent = 'Drive is ready.'; refreshAdminDiskCensus();
        } catch (_) { status.textContent = 'The drive did not answer.'; }
        finally { password.value = ''; driveRequestInFlight = false; validate(); }
      });
      password.focus();
    }
    async function newestForgeRestore() {
      const result = await drivePost('/api/backups/ledger', {limit: 50});
      if (!result.response.ok || !Array.isArray(result.body?.rows)) throw new Error('ledger-unavailable');
      return result.body.rows.filter(row => row?.verb === 'forgejo-nas-restore').sort((a, b) => String(b.at).localeCompare(String(a.at)))[0] || null;
    }
    async function waitForForgeRestoreResult(modal, baseline, state, button) {
      const current = () => modal.open && modal.isConnected;
      while (current()) {
        await new Promise(resolve => window.setTimeout(resolve, 3000));
        if (!current()) return;
        try {
          const latest = await newestForgeRestore();
          if (!current()) return;
          if (!latest || (baseline && String(latest.at) <= String(baseline.at))) {
            state.textContent = 'Restore is still running. Checking again soon.';
            continue;
          }
          state.textContent = String(latest.outcome).toLowerCase() === 'ok' ? 'Restore complete.' : driveSignalWords(latest.signal);
          button.textContent = 'Restore finished';
          modal.removeAttribute('aria-busy');
          return;
        } catch (_) {
          if (current()) state.textContent = 'Restore is still running. Checking again soon.';
        }
      }
    }
    function openForgeRestore(owner, row, opener) {
      const modal = managerModal('nas-forge-restore', opener);
      if (!modal) return;
      const button = modal.querySelector('[data-manager-confirm]'), pin = modal.querySelector('[data-restore-pin]'), state = modal.querySelector('[data-manager-route-state]');
      let restoreStarted = false;
      let restoreAccepted = false;
      const current = () => modal.open && modal.isConnected && driveSnapshotCurrent(owner)
        && owner.dataReady && !owner.stale && attachedAt(row, 'primary');
      const validate = () => { button.disabled = restoreStarted || driveRequestInFlight || !pin.value || !current(); };
      button.textContent = 'Restore';
      pin.addEventListener('input', validate);
      button.addEventListener('click', async () => {
        if (restoreStarted || !pin.value || !current() || driveRequestInFlight) return;
        restoreStarted = true;
        driveRequestInFlight = true;
        pin.disabled = true;
        button.disabled = true;
        button.textContent = 'Checking PIN…';
        driveKeyProbes.delete(driveProbeKey(row));
        try {
          const verifyResponse = await fetch('/api/v1/exousia/verify', {method:'POST',headers:{'Content-Type':'application/json'},body:(() => { const json = JSON.stringify({pin:pin.value}); pin.value = ''; return json; })()});
          const verified = await verifyResponse.json().catch(() => null);
          if (verified?.unavailable || !verifyResponse.ok) { state.textContent = "The PIN check isn't available right now."; return; }
          if (verified?.verified !== true) { state.textContent = "That PIN isn't right."; return; }
          if (!current()) return;
          const baseline = await newestForgeRestore();
          if (!current()) return;
          const restore = await drivePost('/api/v1/storage/backup/forgejo/nas-restore', {});
          if (!restore.response.ok || restore.body?.ok !== true || restore.body?.status !== 'accepted') { state.textContent = driveSignalWords(restore.body?.firstMissingSignal); return; }
          restoreAccepted = true;
          button.textContent = 'Restoring…';
          modal.setAttribute('aria-busy', 'true');
          state.textContent = 'Restore accepted. Checking for completion…';
          await waitForForgeRestoreResult(modal, baseline, state, button);
        } catch (_) { state.textContent = 'The restore could not be started.'; }
        finally {
          pin.value = '';
          driveRequestInFlight = false;
          if (!restoreAccepted) {
            restoreStarted = false;
            pin.disabled = false;
            button.textContent = 'Restore';
            validate();
          }
        }
      });
      validate();
    }
    const driveLifecycleConfirmations = {
      'swap-nas': ['/api/v1/storage/nas/role/swap', 'This switches the roles of your primary and backup NAS drives.'],
      'unassign-nas': ['/api/v1/storage/disk/partlabel/unassign', 'This removes the NAS role from this drive without erasing its files.'],
      'wipe-drive': ['/api/v1/storage/disk/wipe', 'This can make all data on the drive inaccessible. It is not a secure erase.']
    };
    function openDriveLifecycleConfirmation(drive, opener, key, name, row, eligible) {
      if (!eligible() || adminNasSetupInFlight || drive.querySelector('dialog#drive-lifecycle-confirmation')) return;
      const dialog = document.querySelector('template[data-drive-confirm-template]')?.content.firstElementChild?.cloneNode(true);
      if (!(dialog instanceof HTMLDialogElement)) return;
      const [path, description] = driveLifecycleConfirmations[key];
      const expected = key === 'swap-nas' ? 'SWAP' : name;
      const payload = key === 'swap-nas' ? {} : key === 'unassign-nas'
        ? { current_label: row.label } : { device: '/dev/' + bareDiskName(name) };
      const typed = dialog.querySelector('[data-drive-confirm-text]');
      const pin = dialog.querySelector('[data-drive-confirm-pin]');
      const confirm = dialog.querySelector('[data-manager-confirm]');
      const state = dialog.querySelector('[data-drive-confirm-state]');
      const danger = dialog.querySelector('[data-drive-confirm-danger]');
      if (danger) danger.hidden = key !== 'wipe-drive';
      dialog.querySelector('[data-drive-confirm-title]').textContent = opener.textContent;
      dialog.querySelector('[data-drive-confirm-description]').textContent = description;
      dialog.querySelector('[data-drive-confirm-phrase]').textContent = expected;
      confirm.textContent = opener.textContent;
      const dismiss = () => { pin.value = ''; closeCrownDialog(dialog); dialog.remove(); };
      dialog.querySelectorAll('[data-modal-dismiss]').forEach(button => button.addEventListener('click', dismiss));
      dialog.addEventListener('close', () => { if (dialog.isConnected && !dialog.open) dismiss(); });
      let submitted = false;
      const ready = () => eligible() && dialog.isConnected && dialog.open && typed.value === expected;
      const update = () => { confirm.disabled = submitted || driveRequestInFlight || adminNasSetupInFlight || !ready() || !pin.value; };
      typed.addEventListener('input', update);
      pin.addEventListener('input', update);
      confirm.addEventListener('click', async () => {
        if (submitted || driveRequestInFlight || adminNasSetupInFlight || !ready() || !pin.value) return;
        driveRequestInFlight = true;
        typed.disabled = pin.disabled = true;
        update();
        state.textContent = 'Checking your PIN…';
        try {
          const verified = await drivePost('/api/v1/exousia/verify', { pin: (() => { const value = pin.value; pin.value = ''; return value; })() });
          if (verified.body?.unavailable || !verified.response.ok) { state.textContent = "The PIN check isn't available right now."; return; }
          if (verified.body?.verified !== true) { state.textContent = "That PIN isn't right."; return; }
          if (!ready() || adminNasSetupInFlight) { state.textContent = 'Drive status changed. Open the drive again.'; return; }
          state.textContent = 'Working…';
          submitted = true;
          const result = await drivePost(path, payload);
          if (!result.response.ok || result.body?.ok !== true) {
            state.textContent = result.response.status === 501 ? 'This drive action is not available yet.' : 'The drive action did not complete. Check the drive list before trying again.';
            return;
          }
          if (key === 'swap-nas') driveKeyProbes.clear();
          else driveKeyProbes.delete(driveProbeKey(row));
          dismiss();
          closeDriveModal(drive);
        } catch (_) {
          state.textContent = submitted ? 'No drive action result was returned. Check the drive list before trying again.' : "The PIN check isn't available right now.";
        } finally {
          driveRequestInFlight = false;
          pin.value = '';
          typed.disabled = pin.disabled = submitted;
          update();
          if (submitted) refreshAdminDiskCensus();
        }
      });
      drive.appendChild(dialog);
      openCrownDialog(dialog, opener);
      typed.focus();
    }
    function driveHealthLine(body) {
      const lines = [body.status === 'passed' ? 'SMART passed.' : body.status === 'failed' ? 'SMART reports a problem.' : 'SMART is unavailable for this drive.'];
      if (Number.isFinite(body.temperatureC)) lines.push(`Temperature: ${body.temperatureC} °C.`);
      if (Number.isFinite(body.powerOnHours)) lines.push(`Power-on hours: ${body.powerOnHours}.`);
      if (Number.isFinite(body.reallocatedSectors)) lines.push(`Reallocated sectors: ${body.reallocatedSectors}.`);
      if (Number.isFinite(body.ioErrorCount)) lines.push(`I/O errors: ${body.ioErrorCount}.`);
      return lines.join(' ');
    }
    async function driveSubmit(modal, key, name, row) {
      if (driveRequestInFlight) { modal.querySelector('[data-drive-result]').textContent = 'Working…'; return; }
      const role = driveKindOf(row) === 'nas-primary' ? 'primary' : 'backup';
      const actions = {
        'open': ['/api/v1/storage/drive/add', { device: '/dev/' + name }],
        'copy-nas': ['/api/v1/storage/nas-import/run', { device: '/dev/' + name }],
        'eject-drive': ['/api/v1/storage/drive/remove', { device: '/dev/' + name }],
        'eject-nas': ['/api/v1/storage/nas/detach', { role }],
        'try-again': ['/api/v1/storage/nas/attach', { role }],
        'copy-now': ['/api/backblaze/run', { schedule_id: 'nas-sync' }],
        'drive-health': ['/api/v1/storage/disk/health', { device: '/dev/' + bareDiskName(name) }]
      };
      const action = actions[key];
      if (!action) return;
      const health = key === 'drive-health';
      if (!health && key !== 'copy-now') driveKeyProbes.delete(driveProbeKey(row));
      driveRequestInFlight = true;
      const result = modal.querySelector('[data-drive-result]');
      result.textContent = health ? 'Reading drive health…' : 'Working…';
      modal.querySelector('[data-drive-share]').replaceChildren();
      modal.querySelector('[data-drive-receipt]').replaceChildren();
      try {
        const { response, body } = await drivePost(...action);
        if (health) {
          result.textContent = response.ok && body?.ok === true ? driveHealthLine(body) : 'Drive health is unavailable right now.';
          return;
        }
        result.textContent = driveReceiptLine(response.status, body);
        driveShowReceipt(modal, body);
        if (body?.ok === true && key === 'open') driveShowShare(modal, body);
        if (body?.ok === true && ['open', 'eject-drive', 'eject-nas', 'try-again'].includes(key)) {
          if (key !== 'open' && document.querySelector('[data-drive-modal]') === modal) closeDriveModal();
          refreshAdminDiskCensus();
        }
      } catch (_) { result.textContent = health ? 'Drive health is unavailable right now.' : driveReceiptLine(0, null); }
      finally { driveRequestInFlight = false; }
    }
    function openDriveModal(owner, name, details = {}) {
      const row = owner?.devices?.find(item => diskCensusDeviceName(item) === name);
      if (!row) return;
      closeDriveModal();
      const template = document.querySelector('template[data-drive-sheet]');
      const modal = template?.content.cloneNode(true).querySelector('dialog[data-drive-modal]');
      if (!(modal instanceof HTMLDialogElement)) return;
      modal._driveOwner = owner;
      const opener = details.opener || owner.host?.querySelector(`[data-drive-card][data-drive-device="${CSS.escape(name)}"]`);
      const dismiss = () => {
        closeDriveModal(modal);
        if (opener?.isConnected && opener.getClientRects().length && !document.querySelector('dialog.crown-dialog:modal')) opener.focus();
      };
      modal.dataset.driveDevice = name;
      const kind = driveKindOf(row);
      const title = kind === 'nas-primary' ? 'Main drive' : kind === 'nas-backup' ? 'Backup drive' : row.label || name;
      modal.querySelector('[data-drive-dialog-title]').textContent = title;
      const sheetName = modal.querySelector('[data-drive-sheet-name]');
      sheetName.textContent = title;
      sheetName.hidden = true; // Keep the sheet seat without showing the heading twice.
      const isAttachedNas = (kind === 'nas-primary' && attachedAt(row, 'primary')) || (kind === 'nas-backup' && attachedAt(row, 'backup'));
      modal.querySelector('[data-drive-location]').textContent = `Plugged into this HomeServer${driveConnectionWord(row) ? ' · ' + driveConnectionWord(row) : ''}`;
      const mark = modal.querySelector('[data-drive-health] .ui-status-mark');
      const rawHealth = details.health || row.lastHealth;
      const health = typeof rawHealth === 'string' ? rawHealth : rawHealth?.status;
      mark.dataset.tone = health === 'passed' ? 'good' : health === 'failed' ? 'stopped' : 'idle';
      mark.querySelector('.ui-status-mark__word').textContent = health === 'passed' ? 'Healthy' : health === 'failed' ? 'Failing — replace soon' : 'Not checked yet';
      modal.querySelector('[data-drive-meta]').textContent = kind === 'nas-backup' && details.lastSynced ? `Last synced: ${details.lastSynced}` : [row.model, driveSizeText(row)].filter(part => typeof part === 'string' && part && part !== '—').join(' · ');
      const space = row.space;
      const meter = modal.querySelector('[data-drive-meter]');
      if (Number.isFinite(space?.sizeBytes) && space.sizeBytes > 0 && Number.isFinite(space.availableBytes)) {
        const used = Math.max(0, space.sizeBytes - space.availableBytes);
        const reading = `${diskFormatBytes(used)} used · ${diskFormatBytes(space.availableBytes)} free of ${diskFormatBytes(space.sizeBytes)}`;
        modal.querySelector('[data-drive-space]').textContent = reading;
        meter.hidden = false;
        meter.setAttribute('aria-label', reading); meter.max = space.sizeBytes; meter.value = space.sizeBytes - space.availableBytes;
      } else {
        meter.hidden = true; modal.querySelector('[data-drive-space]').textContent = 'Capacity unavailable';
      }
      const facts = { device: name, partition: diskDisplayValue(row.partition), serial: diskDisplayValue(row.serial),
        filesystem: typeof row.foreign === 'string' && row.foreign ? `${row.foreign} (will be erased)` : diskDisplayValue(row.fstype),
        encryption: diskDisplayValue(row.encryption?.state), mount: diskDisplayValue(row.mountpoint) };
      Object.entries(facts).forEach(([key, value]) => { modal.querySelector(`[data-drive-fact="${key}"]`).textContent = value; });
      modal.querySelector('[data-manager-close]').addEventListener('click', dismiss);
      const options = modal.querySelector('[data-drive-options]');
      const optionsSection = options.closest('.ui-explained-actions') || options;
      const danger = modal.querySelector('[data-drive-danger]');
      const prefireNote = modal.querySelector('[data-drive-prefire]');
      const dangerOptions = modal.querySelector('[data-drive-danger-options]');
      for (const [tag, key] of [['p', 'driveResult'], ['div', 'driveShare'], ['div', 'driveReceipt']]) {
        const node = document.createElement(tag); node.dataset[key] = '';
        if (key === 'driveResult') { node.setAttribute('role', 'status'); node.setAttribute('aria-live', 'polite'); }
        danger.before(node);
      }
      optionsSection.hidden = true;
      danger.hidden = true;
      const labels = { 'copy-now': 'Copy now', 'open': 'Open', 'copy-nas': 'Copy into NAS', 'unlock-foreign': 'Unlock with the old password', 'restore-forge': 'Restore my Forgejo from this drive', 'eject-drive': 'Eject safely', 'eject-nas': 'Eject safely', 'try-again': 'Attach', 'make-nas': 'Make this my NAS', 'make-backup': 'Use as backup drive', 'flash-backup': 'Flash it', 'drive-health': 'Drive health', 'swap-nas': 'Swap Primary & Backup', 'unassign-nas': 'Unassign NAS role', 'wipe-drive': 'Wipe drive' };
      const education = {
        'copy-now': ['Send a fresh copy now', 'Copies new and changed files to this drive right now instead of waiting for the next schedule.'],
        'open': ['Browse files on this drive', 'Makes the files on this drive available to open and copy.'],
        'copy-nas': ['Import files into your HomeServer', 'Copies everything from this drive into your main HomeServer drive.'],
        'eject-drive': ['Unplug without losing files', 'Finishes saving and disconnects this drive cleanly so you can pull the cable without corrupting files.'],
        'eject-nas': ['Unplug without losing files', 'Finishes saving and disconnects this drive cleanly so you can pull the cable without corrupting files.'],
        'try-again': ['Connect this drive again', 'Reconnects this drive so your HomeServer can read and save files to it again.']
      };
      const secondaryButton = document.querySelector('template[data-drive-option-template]')?.content.firstElementChild;
      const dangerButton = document.querySelector('template[data-drive-danger-option-template]')?.content.firstElementChild;
      const snapshot = owner.devices;
      const prefireRole = driveRoleHeld(snapshot, 'primary') ? 'backup' : 'primary';
      const current = () => modal.isConnected && modal.open && driveSnapshotCurrent(owner) && owner.dataReady && !owner.stale && owner.devices === snapshot;
      const renderOptions = prefire => {
        options.replaceChildren();
        dangerOptions.replaceChildren();
        const available = driveOptionsFor(row, snapshot, prefire);
        if (kind === 'nas-backup' && isAttachedNas && primaryAttached(snapshot)) available.unshift('copy-now');
        for (const key of available) {
          const requiresConfirmation = Object.hasOwn(driveLifecycleConfirmations, key);
          const destructive = requiresConfirmation || key === 'restore-forge' || key === 'flash-backup';
          const advanced = destructive || key === 'drive-health' || key === 'make-nas' || key === 'make-backup' || key === 'unlock-foreign';
          const button = (destructive ? dangerButton : secondaryButton)?.cloneNode(true);
          if (!button) continue;
          button.dataset.driveOption = key; button.textContent = labels[key];
          button.addEventListener('click', () => {
            if (driveRequestInFlight) { modal.querySelector('[data-drive-result]').textContent = 'Working…'; return; }
            if (!current()) return;
            if (requiresConfirmation) {
              openDriveLifecycleConfirmation(modal, button, key, name, row, () => current() && driveOptionsFor(row, snapshot, prefire).includes(key));
              return;
            }
            if (key === 'unlock-foreign') { openForeignUnlock(owner, row, button); return; }
            if (key === 'restore-forge') { openForgeRestore(owner, row, button); return; }
            if (key === 'make-nas' || key === 'make-backup' || key === 'flash-backup') { openNasSetupConfirmation(owner, name, key === 'make-nas' ? 'primary' : key === 'make-backup' ? 'backup' : prefireRole, key === 'flash-backup'); return; }
            driveSubmit(modal, key, name, row);
          });
          if (advanced) dangerOptions.appendChild(button);
          else {
            const action = document.querySelector('template[data-drive-action-row-template]')?.content.firstElementChild?.cloneNode(true);
            if (!action || !education[key]) continue;
            action.querySelector('[data-drive-action-title]').textContent = education[key][0];
            action.querySelector('[data-drive-action-description]').textContent = education[key][1];
            action.querySelector('[data-drive-action-control]').appendChild(button);
            options.appendChild(action);
          }
        }
        optionsSection.hidden = options.childElementCount === 0;
        danger.hidden = false;
      };
      modal.addEventListener('close', () => { if (modal.isConnected && !modal.open) dismiss(); });
      document.body.appendChild(modal);
      modal.showModal();
      document.body.classList.add('crown-dialog-open');
      if (!current()) return;
      if (!isAttachedNas) prefireNote.textContent = 'Checking drive…';
      renderOptions(null);
      if (!isAttachedNas) {
        drivePost('/api/v1/storage/nas/prefire', {device: '/dev/' + bareDiskName(name), role: prefireRole}).then(({response, body}) => {
          if (!current()) return;
          if (body?.lockedIn === true) prefireNote.textContent = 'Locked in';
          else if (body?.firstMissingSignal === 'nas-main-size-unknown') prefireNote.textContent = driveSignalWords(body.firstMissingSignal);
          else if (body?.fits === false && Number.isFinite(body?.mainSizeBytes)) prefireNote.textContent = `Too small for your NAS (needs at least ${diskFormatBytes(body.mainSizeBytes * 0.9667)})`;
          else if (!response.ok || body?.ok !== true) prefireNote.textContent = driveSignalWords(body?.firstMissingSignal || 'nas-prefire-unavailable');
          else {
            const parts = Array.isArray(body.contents) ? body.contents.map(item => [item?.partlabel || 'Unlabelled', item?.type || 'Unknown type', Number.isFinite(item?.sizeBytes) ? diskFormatBytes(item.sizeBytes) : 'Unknown size'].join(' · ')).join('; ') : '';
            prefireNote.textContent = `${prefireRole === 'backup' ? 'Fits your NAS. ' : ''}${body.blank ? 'Blank drive.' : (parts || 'This drive holds something.')}`;
          }
          renderOptions(response.ok ? body : null);
        }).catch(() => { if (current()) prefireNote.textContent = driveSignalWords('nas-prefire-unavailable'); });
      }
    }
    window.CrownOpenLocalDriveModal = async details => {
      if (!details || !['primary', 'backup'].includes(details.role)) return false;
      const binding = scaffoldRegistry.capture('backblaze');
      const host = details.opener || binding?.root;
      if (!(host instanceof Element) || !binding?.root?.contains(host)) return false;
      const owner = { backupOwner: true, binding, host, attendance: coronatioAttendanceRuntime.currentAttendance, devices: [], protectedParents: new Set(), primaryNasExists: false, dataReady: false, stale: true, nasSetupStateUnknown: false };
      backupDriveOwner = owner;
      if (!driveSnapshotCurrent(owner)) return false;
      try {
        const response = await fetch('/api/v1/storage/disk/census', { method: 'GET', cache: 'no-store' });
        if (!driveSnapshotCurrent(owner) || !response.ok) return false;
        const body = await response.json();
        if (!driveSnapshotCurrent(owner) || body?.stale === true) return false;
        if (body?.schema !== 'caduceus.disk.census.v1' && !caduceusReceiptMatchesPath(body, '/api/v1/storage/disk-census/read-the-filtered-block-device-census-of-this-body-with-its-space-usage')) return false;
        const devices = diskCensusDevices(body);
        await probeForeignDrives(devices);
        if (!driveSnapshotCurrent(owner)) return false;
        const matches = devices.filter(row => row.label === `homeserver-${details.role}-nas` || attachedAt(row, details.role));
        if (matches.length !== 1) return false;
        owner.devices = devices; owner.protectedParents = protectedDiskParents(devices);
        owner.primaryNasExists = censusHasPrimaryNas(devices); owner.dataReady = true; owner.stale = false;
        openDriveModal(owner, diskCensusDeviceName(matches[0]), details);
        return true;
      } catch (_) { return false; }
    };
    document.body.addEventListener('click', event => {
      const target = event.target instanceof Element ? event.target : null;
      const card = target?.closest('[data-drive-card]');
      if (card) {
        event.preventDefault();
        openDriveModal(adminDiskSnapshotOwner, card.dataset.driveDevice || '');
        return;
      }
      if (target?.closest('[data-nas-census-refresh]')) {
        event.preventDefault();
        refreshAdminDiskCensus();
        return;
      }
      const manager = target?.closest('[data-manager-open]');
      if (manager && headerState.isAdmin) {
        const kind = manager.dataset.managerOpen;
        if (kind === 'key-guide') managerGuideModal(manager); else managerKeyModal(kind, manager);
      }
    });
    document.body.addEventListener('keydown', event => {
      const card = event.target instanceof Element && event.target.matches('[data-drive-card]') ? event.target : null;
      if (!card || (event.key !== 'Enter' && event.key !== ' ')) return;
      event.preventDefault();
      openDriveModal(adminDiskSnapshotOwner, card.dataset.driveDevice || '');
    });
    __UPDATE_MANAGER_CLIENT__
    __EXPLAIN_CLIENT__
__CHOICE_CLIENT__
__FOLDER_PICKER_CLIENT__
__SCHEDULE_MODAL_CLIENT__
__TABLE_SORT_CLIENT__
__MODAL_DISMISS_CLIENT__
    __DHCP_CLIENT__
    __UNBOUND_CLIENT__
    __DEVICES_CLIENT__
    hydrateFavoriteManifest(); hydrateThemeTruth(); hydrateThemeTokenLab();
    hydrateUptime();
    setInterval(tickUptime, 1000);

  </script>
  __DRIVE_LIFECYCLE_TEMPLATES__
</body>
</html>"####;
