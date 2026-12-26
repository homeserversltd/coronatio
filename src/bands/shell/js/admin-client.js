// Register on the loading script, not on window. Chrome calls this factory once.
document.currentScript.installCrownAdminClients = function ({
  caduceusReceiptMatchesPath, caduceusStaffReceiptSchema, canonicalNetworkNoteMac,
  closeCrownDialog, currentAttendance, headerState, morphLivePane,
  identityLastActivityView, networkRosterPrivacy, networkRosterValue, openCrownDialog, openOwnedCrownDialog,
  scaffoldReadProjectionAllowed, scaffoldRegistry, showCoronatioToast,
  switchScopedTabs, viewportFamilyAdmitted,
}) {
__LINKER_CLIENT__
__UPDATE_MANAGER_CLIENT__
__DHCP_CLIENT__
__UNBOUND_CLIENT__
__BACKBLAZE_CLIENT__
__DEVICES_CLIENT__

  return Object.freeze({
    refreshLinker: linkerCursorClient.refresh,
    hydrateBackblaze,
    hydrateDevices,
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