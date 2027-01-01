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
    const keymanStrategies = {
      replace_primary: ['Replace the old drive password', 'Replaces the old drive password you entered with this vault key.'],
      safe_rotation: ['Keep the old drive password too (recommended)', 'Copies your current vault key onto this drive while keeping the old drive password working.'],
      flexible_addition: ['Add the vault key if possible', 'Adds this vault key without removing existing passwords when the drive allows it.'],
    };
    const keymanAdminWarnings = [
      'Changing the Owner Password changes owner sign-in, SSH sign-in, Samba/NAS shared-folder sign-in, and your personal vault unlock password.',
      'Your physical Appliance Skeleton Key sticker can still recover the vault if that recovery option is enabled.',
      'Your Appliance PIN and external drive passwords stay separate.',
      'Your FileBrowser, Forgejo, Navidrome, Piwigo, Calibre-Web, Transmission, and Vaultwarden accounts stay separate.',
    ];
    const keymanActions = {
      'create-key': { busy: 'Adding Password...', success: 'Password added to external NAS drives.', failure: 'Could not add the password to external NAS drives.' },
      'update-key': { busy: 'Syncing...', success: 'Vault key synced to drive.', failure: 'Failed to sync vault key to drive.' },
      'admin-password': { busy: 'Changing...', success: 'Owner password changed successfully.', failure: 'Could not change the Owner Password.' },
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
    function keymanFailureReason(result) {
      const signal = receiptSignal(result) || receiptSignal(result?.receipt);
      switch (signal) {
        case 'caduceus-unreachable': case 'caduceus-connect-timeout': case 'caduceus-read-timeout': case 'caduceus-write-timeout':
        case 'caduceus-upstream-failed': case 'caduceus-empty-response': case 'caduceus-read-failed': case 'caduceus-write-failed':
        case 'keyman-crown-timeout-or-unavailable':
        case 'caduceus-attendance-connect-refused': case 'caduceus-attendance-connect-failed': case 'caduceus-attendance-timeout':
        case 'caduceus-attendance-socket-config-failed': case 'caduceus-attendance-write-failed': case 'caduceus-attendance-read-failed':
        case 'caduceus-attendance-task-failed':
          return 'The HomeServer did not answer in time. Check your drives before you try again.';
        case 'keyman-device-slots-full': return 'This drive could not accept another password.';
        case 'keyman-external-device-not-mounted': return 'No NAS drive is mounted.';
        case 'keyman-device-password-invalid': return 'The current device password was not accepted.';
        case 'keyman-vault-password-invalid': return 'The current vault password was not accepted.';
        case 'keyman-current-password-required': return 'Enter the current password for every drive shown.';
        case 'keyman-admin-password-invalid': return 'The current Owner Password was not accepted.';
        case 'keyman-create-scope-not-supported': return 'This dialog can only add a password to external NAS drives.';
        case 'keyman-owner-password-invalid': return 'The current Owner Password was not accepted.';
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
        return { httpOk: false, result: { first_missing_signal: 'caduceus-unreachable' } };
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
      const lines = partial ? ['Password added successfully on some drives.'] : [copy.failure];
      if (partial) failed.forEach(({device}) => { if (keymanDeviceName(device)) lines.push(`Failed for ${device}.`); });
      if (partial && failed.some(({device}) => !keymanDeviceName(device))) lines.push('Failed for a drive that could not be identified.');
      const reason = keymanFailureReason(result);
      if (reason) lines.push(reason);
      keymanLines(modal.querySelector('[data-manager-route-state]'), lines);
    }
    function managerKeyModal(kind, opener) {
      if (!Object.hasOwn(keymanActions, kind)) return;
      const { adminDiskSnapshotCurrent, bareDiskName, getAdminDiskSnapshotOwner } = getDiskClient();
      const copy = keymanActions[kind], create = kind === 'create-key', update = kind === 'update-key';
      const modal = managerModal(kind, opener);
      if (!modal) return;
      const field = selector => modal.querySelector(selector);
      const fields = field('[data-keyman-fields]'), action = field('[data-manager-confirm]');
      const cancel = field('[data-manager-cancel]'), actionLabel = action.textContent;
      const state = field('[data-manager-route-state]');
      const strategy = field('[data-manager-strategy]'), device = field('[data-manager-device]');
      const current = field('[data-manager-current-password]'), old = field('[data-manager-old-password]');
      const currentDevices = field('[data-keyman-current-devices]');
      const createDevices = field('[data-keyman-create-devices]');
      const password = field(create ? '[data-manager-password]' : '[data-manager-new-password]');
      const confirmation = field('[data-manager-confirm-password]'), match = field('[data-keyman-match]');
      const controls = () => [...modal.querySelectorAll('input,select')];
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
        const choiceConfirmed = !reviewedCreation || reviewedCreation.readable;
        const valid = warningShown && choiceConfirmed && (create ? Boolean(matches && devicePasswordsReady())
          : update ? Boolean(currentDriveCensus() && device.value && current.value && Object.hasOwn(keymanStrategies, strategy.value)) : Boolean(old.value && matches));
        action.disabled = !valid;
        return valid;
      };
      const paintCreateDevices = () => {
        if (!Array.isArray(slotRows)) {
          currentDevices.hidden = true;
          keymanLines(createDevices, [slotRows === null ? 'Drive information could not be read.' : 'Loading mounted NAS drives...']);
          return;
        }
        const drives = slotRows.filter(row => ['nas', 'nas_backup'].includes(row?.role)
          && row?.is_luks === true && keymanDeviceName(row?.device));
        if (!drives.length) {
          currentDevices.replaceChildren();
          currentDevices.hidden = true;
          keymanLines(createDevices, ['No encrypted NAS drives are available.']);
          return;
        }
        if (!currentDevices.firstElementChild) {
          const template = document.querySelector('template[data-keyman-current-device-template]');
          for (const row of drives) {
            const shortName = keymanDeviceName(row.device);
            const fragment = template.content.cloneNode(true);
            fragment.querySelector('[data-keyman-current-device-label]').textContent = `Current Password for ${keymanDriveLabel(row, shortName)}:`;
            fragment.querySelector('[data-manager-old-device-password]').dataset.managerOldDevicePassword = row.device;
            currentDevices.append(fragment);
          }
        }
        currentDevices.hidden = false;
        keymanLines(createDevices, []);
      };
      const paintStrategy = () => {
        const choice = keymanStrategies[strategy.value]?.slice(1);
        if (choice) warningShown = keymanExplain(field('[data-keyman-strategy-line]'), 'line', ...choice);
        validate();
      };
      if (create) {
        keymanExplain(field('[data-keyman-create-intro]'), 'card', 'Add a new password to mounted external NAS drives. Existing drive passwords stay in place. Enter the current password for each drive below.');
        keymanExplain(field('[data-keyman-password-line]'), 'line', 'Password can contain any characters including letters, numbers, and special symbols.');
        paintCreateDevices();
      } else if (update) {
        keymanExplain(field('[data-keyman-update-intro]'), 'card', "Copy this HomeServer's existing NAS key from the vault onto a plugged-in encrypted drive. Enter the drive's current password so the HomeServer can enroll its key.");
        const syncDevice = () => {
          current.value = '';
          field('[data-keyman-device-password]').hidden = !device.value;
          validate();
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
          if (device.value) validate();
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
      if (strategy) { strategy.addEventListener('change', paintStrategy); paintStrategy(); }
      if (create) void keymanPost('key-status', {}).then(({ httpOk, result }) => {
        if (!modal.isConnected) return;
        const rows = result?.receipt?.details?.rows;
        slotRows = httpOk && result?.ok === true && Array.isArray(rows) ? rows : null;
        paintCreateDevices();
      });
      fields.addEventListener('input', validate);
      fields.addEventListener('change', validate);
      const showApproval = review => {
        reviewedCreation = review;
        const active = Boolean(review);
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
          const question = keymanExplain(field('[data-keyman-approval-target]'), 'line', 'Add this password to the mounted external NAS drives? Existing drive passwords will stay in place.');
          keymanLines(state, []);
          showApproval({ readable: question });
          validate();
          cancel.focus();
          return;
        }
        const payload = create ? { target: 'external', strategy: 'flexible_addition', password: password.value }
          : update ? { device: device.value, strategy: strategy.value, currentPassword: current.value }
            : { oldPassword: old.value, newPassword: password.value };
        if (create) payload.oldDevicePasswords = Object.fromEntries(devicePasswords().map(input => [input.dataset.managerOldDevicePassword, input.value]));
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
    return { managerKeyModal, managerModal };
};
