(() => {
  const script = document.currentScript;
  const factories = script.coronatioFactories;
  delete script.coronatioFactories;

  // Chrome calls this once. The bundle registers no listeners before admission.
  script.installCrownAdminClients = function (context) {
    const { refresh: refreshLinker } = factories.linker();
    factories.updateManager(context);
    // Identity reads refresh the Devices view after all clients are installed.
    const identity = factories.dhcp(context, binding => renderDeviceTiles(binding));
    const dns = factories.unbound(identity);
    const { hydrateBackblaze } = factories.backblaze(context);
    const { hydrateDevices, renderDeviceTiles } = factories.devices(context, identity, dns);
    const { clearAdminUserKeysDialog, localizeAdminLogTimes } = factories.adminPane(context);
    const keyman = factories.keyman(context, () => disk);
    const disk = factories.disk(context, keyman);
    const { retireAdminDiskSnapshot, reconcileAdminDiskSnapshot } = disk;
    const { identityState } = identity;

    return Object.freeze({
      refreshLinker,
      hydrateBackblaze,
      hydrateDevices,
      clearAdminUserKeysDialog,
      localizeAdminLogTimes,
      retireAdminDiskSnapshot,
      reconcileAdminDiskSnapshot,
      acceptStatsRoster(roster, notes) {
        identityState.roster = roster;
        identityState.notes = notes;
        identityState.ready.roster = true;
      },
      updateStatsRosterNote(mac, note) {
        const { roster, notes } = identityState;
        if (mac) notes[mac] = note;
        return { roster, notes };
      },
    });
  };
})();