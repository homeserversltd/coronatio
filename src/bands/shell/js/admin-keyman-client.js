document.currentScript.coronatioFactories.keyman = function ({ closeCrownDialog, openOwnedCrownDialog, receiptSignal, showCoronatioToast }, getDiskClient) {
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
        const { closeDriveModal, driveSnapshotCurrent } = getDiskClient();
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
      replace_primary: ['Replace sticker password', 'Copies your current vault key onto this drive and removes the sticker password from it.'],
      safe_rotation: ['Keep sticker password working too (recommended)', 'Copies your current vault key onto this drive while keeping the sticker password working.'],
      flexible_addition: ['Add vault key if a slot is free', 'Copies your current vault key onto this drive if an unused slot is available, leaving existing keys unchanged.'],
    };
    const keymanAdminWarnings = [
      'Updating the Admin Password changes owner sign-in on this HomeServer, SSH password sign-in, Samba/NAS shared-folder sign-in, and the Keyman admin key store.',
      'It also sets or updates your personal vault unlock password (LUKS slot 2).',
      'Your physical Appliance Skeleton Key sticker (slot 0) still works as a vault recovery fallback unless you separately flip the breaker.',
      'Your Admin Mode PIN and individual web app accounts stay separate: FileBrowser, Forgejo, Navidrome, Piwigo, Calibre-Web, Transmission, and Vaultwarden.',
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
    function keymanExplainAllowed(kind, text) {
      const rule = window.CrownExplainLint?.(kind, text);
      if (rule) console.warn(`explain: withheld key management ${kind} (${rule})`);
      return !rule;
    }
    function keymanExplain(node, kind, ...lines) {
      const allowed = keymanExplainAllowed(kind, lines.join(' '));
      keymanLines(node, allowed ? lines : []);
      return allowed;
    }
    function keymanReplaceLines(target) {
      const changes = {
        vault: ['What will change: The new password opens the system vault. The sticker password and other saved unlock passwords stop working there.'],
        external: ['What will change: Mounted drives use the new password. The sticker password and other saved unlock passwords stop working on them.', 'Disconnected drives are unchanged; use Sync Vault Key to Drive after reconnecting them.'],
        both: ['What will change: The system vault and mounted drives use the new password. The sticker password and other saved unlock passwords stop working on them.', 'Disconnected drives are unchanged; use Sync Vault Key to Drive after reconnecting them.'],
      };
      return [
        'Replace sticker password makes it stop opening the selected vault or drives and removes other saved unlock passwords there.',
        ...(changes[target] || []),
        'This does not change your HomeServer administrator password, shared-folder password, web app logins, or Admin Mode PIN.',
      ];
    }
    function keymanExplainCards(node, lines) {
      const shown = lines.map(line => keymanExplainAllowed('card', line)).every(Boolean);
      keymanLines(node, shown ? lines : []);
      return shown;
    }
    function keymanFailureReason(result) {
      const signal = receiptSignal(result) || receiptSignal(result?.receipt);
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
        case 'keyman-breaker-owner-password-matches-skeleton': return 'Use a personal Owner Password, not the Appliance Skeleton Key from the sticker. Update your Admin Password first.';
        case 'keyman-breaker-slot2-not-verified': return 'The Owner Password did not unlock your personal vault slot. Verify your personal vault unlock password before trying again.';
        case 'keyman-owner-password-invalid': return 'The current Owner Password was not accepted.';
        case 'keyman-breaker-vault-required': return 'The system vault must be unlocked before you can flip the breaker.';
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
    function keymanDriveLabel(row, shortName) {
      if (row?.role === 'nas') return 'Primary NAS drive';
      if (row?.role === 'nas_backup') return 'Backup NAS drive';
      for (const label of [row?.label, row?.name]) {
        if (typeof label === 'string' && label.trim()) return label.trim();
      }
      return shortName;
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
    let breakerSending = false;
    function managerBreakerModal(opener) {
      if (breakerSending) {
        showCoronatioToast('The breaker request is still in progress.', 'info');
        return;
      }
      const kind = 'flip-breaker';
      const modal = managerModal(kind, opener);
      if (!modal) return;
      const password = modal.querySelector('[data-keyman-breaker-password]');
      const ackSeat = modal.querySelector('[data-keyman-breaker-ack]');
      const confirmation = ackSeat.matches('input') ? ackSeat : ackSeat.querySelector('input[type="checkbox"]');
      const action = modal.querySelector('[data-manager-confirm]');
      const state = modal.querySelector('[data-manager-route-state]');
      const validate = () => {
        const ready = !breakerSending && password.value.trim() !== '' && confirmation.checked;
        action.disabled = !ready;
        return ready;
      };
      password.addEventListener('input', validate);
      confirmation.addEventListener('change', validate);
      action.addEventListener('click', async () => {
        if (!modal.isConnected || !validate()) return;
        const payload = { owner_password: password.value, confirm_evict_factory_skeleton_key: confirmation.checked };
        password.value = '';
        breakerSending = true;
        password.disabled = confirmation.disabled = true;
        validate();
        keymanLines(state, ['Removing the factory sticker as a recovery key…']);
        try {
          await submitKeyman(modal, kind, payload, {
            success: 'Breaker flipped. The factory sticker no longer works for device recovery.',
            failure: 'Could not confirm that the breaker was flipped.',
          });
        } finally {
          password.value = '';
          confirmation.checked = false;
          password.disabled = confirmation.disabled = false;
          breakerSending = false;
          validate();
          if (modal.isConnected) password.focus();
        }
      });
      validate();
      password.focus();
      return modal;
    }
    function managerKeyModal(kind, opener) {
      if (kind === 'flip-breaker') return managerBreakerModal(opener);
      if (!Object.hasOwn(keymanActions, kind)) return;
      const { adminDiskSnapshotCurrent, bareDiskName, getAdminDiskSnapshotOwner } = getDiskClient();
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
        const owner = getAdminDiskSnapshotOwner();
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
            drives.forEach(row => {
              const shortName = keymanDeviceName(row.device);
              lines.push(`${keymanDriveLabel(row, shortName)} key slots: ${keymanSlotCounts(row)}`);
            });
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
            fragment.querySelector('[data-keyman-current-device-label]').textContent = `Current Password for ${keymanDriveLabel(row, shortName)}:`;
            fragment.querySelector('[data-manager-old-device-password]').dataset.managerOldDevicePassword = row.device;
            currentDevices.append(fragment);
          }
        }
        paintSlots(); paintStrategy();
      };
      const paintStrategy = () => {
        const choice = create ? keymanOperations[strategy.value] : keymanStrategies[strategy.value]?.slice(1);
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
          const owner = getAdminDiskSnapshotOwner();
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
          const risk = !replace || keymanExplain(replaceWarning, 'card', `This permanent change means the device sticker password will no longer unlock ${chosen}. Extra recovery keys will be removed, and forgotten passwords cannot be recovered.`);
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
    return { managerGuideModal, managerKeyModal, managerModal };
};
