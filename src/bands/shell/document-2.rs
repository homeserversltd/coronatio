fn shell_document_2() -> &'static str {
    static DOCUMENT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    DOCUMENT.get_or_init(|| {
    let template = r####"  </style>
  <link rel="stylesheet" href="/static/vendor/fontawesome/css/all.min.css" data-icon-substrate="fontawesome-free-5.15.4">
  <script src="/static/vendor/chart.umd.min.js" data-chart-dependency="chartjs-4.4.0"></script>
  <script src="/static/vendor/chartjs-plugin-datalabels.min.js" data-chart-dependency="chartjs-plugin-datalabels-2.2.0"></script>
</head>
<body>
  <main class="app" data-product="Coronatio" data-source-material="homeserver-main-site" data-admin-mode="false">
    <header class="top-bar header" data-flask-react-quarry="Header">
      <div class="header-top-row">
        <div class="header-left"><span class="uptime" data-uptime-indicator title="Server uptime">connecting...</span></div>
        <div class="header-center">
          <div class="status-indicators" aria-label="Status indicators" data-indicator-spine="coronatio.indicators.v1">__INDICATOR_SPINE__</div>
        </div>
        <div class="header-right">
          <button type="button" class="theme-button" data-theme-button data-admin-only="true" hidden title="Current theme: light. Click to switch theme."><span>light</span></button>
          <button type="button" class="change-admin-pin-button" data-change-pin-button data-admin-only="true" hidden>Change PIN</button>
          <button type="button" class="admin-button" data-admin-button data-admin-state="logged-out">Enter Admin Mode</button>
        </div>
      </div>
    </header>
    <div class="modal-backdrop" data-pin-modal-backdrop aria-hidden="true">
      <section class="modal" role="dialog" aria-modal="true" aria-labelledby="pin-modal-title">
        <h2 id="pin-modal-title">Enter Admin Mode</h2>
        <form class="pin-modal" data-pin-modal-form>
          <input type="text" autocomplete="username" value="admin" readonly style="display:none" aria-hidden="true">
          <input data-pin-current type="password" placeholder="Enter PIN" autocomplete="current-password">
          <input data-pin-change-current type="password" placeholder="Current PIN" autocomplete="current-password" hidden>
          <input data-pin-new type="password" placeholder="New PIN" autocomplete="new-password" hidden>
          <input data-pin-confirm type="password" placeholder="Confirm new PIN" autocomplete="new-password" hidden>
        </form>
        <div class="toast-slot" data-pin-modal-message></div>
        <div class="modal-actions"><button type="button" class="secondary" data-pin-cancel data-modal-dismiss>Cancel</button><button type="button" data-pin-confirm-button>Confirm</button></div>
      </section>
    </div>
    __INFO_DIALOG__
    <nav class="tab-bar" aria-label="Coronatio primary tabs" role="tablist" data-admin-mode="false" data-hidden="false">__NAV__</nav>
    <section class="content" data-immortal-floor-shell data-startup-phase="Booting">
      <div class="immortal-floor-underlay" data-immortal-floor-layer="0" aria-hidden="true"></div>
      <aside class="immortal-floor-admission-frame" data-immortal-floor-layer="1" aria-live="polite">
        <div class="immortal-floor-underlay-card">
          <span class="immortal-floor-loader" aria-hidden="true"></span>
          <div>
            <strong>HOMESERVER</strong>
            <span data-immortal-floor-message>Preparing your controls…</span>
            <button type="button" class="ui-button ui-button--secondary ui-button--medium" data-immortal-floor-refresh hidden>Refresh</button>
          </div>
        </div>
      </aside>
      <div class="immortal-floor-guest-slot" data-immortal-floor-layer="2" data-slot-empty="true">
      <section class="pane" id="pane-headless" data-pane-panel="headless" data-view-panel="headless" role="tabpanel" aria-label="Disconnected">
        <article class="headless-tablet" data-crown-headless-viewport>
          <img class="headless-tablet-logo" src="data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSIxNjAiIGhlaWdodD0iMTYwIiB2aWV3Qm94PSIwIDAgMTYwIDE2MCI+PHJlY3Qgd2lkdGg9IjE2MCIgaGVpZ2h0PSIxNjAiIHJ4PSIzMiIgZmlsbD0iIzFmMjkzNyIvPjxwYXRoIGQ9Ik0yOCA4MiA4MCAzNGw1MiA0OHY0NEgyOHoiIGZpbGw9IiM2MGE1ZmEiLz48cGF0aCBkPSJNNTkgMTI2Vjg2aDQydjQwIiBmaWxsPSIjMWYyOTM3Ii8+PHRleHQgeD0iODAiIHk9IjE1MSIgZmlsbD0id2hpdGUiIGZvbnQtZmFtaWx5PSJzYW5zLXNlcmlmIiBmb250LXNpemU9IjEzIiBmb250LXdlaWdodD0iNzAwIiB0ZXh0LWFuY2hvcj0ibWlkZGxlIj5IT01FU0VSVkVSPC90ZXh0Pjwvc3ZnPg==" alt="HomeServer logo">
          <h1>You have been disconnected due to inactivity.</h1>
          <button type="button" class="ui-button ui-button--secondary ui-button--medium" data-crown-headless-reload>Reload Page</button>
          <small>Product of HOMESERVER LLC</small>
        </article>
      </section>
      <section class="pane active" id="pane-stats" data-pane-panel="stats" data-view-panel="stats" data-scaffold-root data-guest-id="stats" data-scaffold-version="1" role="tabpanel" aria-label="Stats">
        <div class="stats-tablet" data-stats-viewport data-react-quarry="StatsTablet" data-identity-standard="one-to-one">
          __STATS_ELEMENTS_FRAGMENT__
        </div>
      </section>
      <section class="pane" id="pane-portals" data-pane-panel="portals" data-view-panel="portals" role="tabpanel" aria-label="Portals">
        <div class="portals-tablet" data-portals-viewport data-react-quarry="PortalsTablet" data-identity-standard="one-to-one">
          <div class="portals-grid" data-portals-grid data-portals-source="/api/portals/elements" data-portals-fragment="/api/portals/elements">
            <article class="portal-card portal-loading" data-portals-loading><div><h2>Admitted services</h2><p>Reading homeserver.json portal entries.</p></div></article>
          </div>
        </div>
      </section>
      <section class="pane" id="pane-upload" data-pane-panel="upload" data-view-panel="upload" data-scaffold-root data-guest-id="upload" data-scaffold-version="1" role="tabpanel" aria-label="Upload">
        <div class="upload-tablet" data-upload-viewport data-react-quarry="UploadTablet" data-identity-standard="one-to-one">
          <div class="upload-progress-list" data-upload-progress-list hidden></div>
          <div class="upload-controls">
            <div class="directory-browser" data-upload-regular="directory-browser" data-directory-browser>
              <div class="directory-browser-header">
                <button type="button" class="ui-button ui-button--secondary ui-button--small" data-upload-refresh title="Refresh Directory Tree">🔄</button>
                <button type="button" class="ui-button ui-button--secondary ui-button--small" data-admin-only data-admin-viewport="upload" data-upload-set-default title="Set as Default Directory (Admin)">📌 Default</button>
                <button type="button" class="ui-button ui-button--secondary ui-button--small" data-admin-only data-admin-viewport="upload" data-upload-blacklist title="Manage Blacklist (Admin)">🚫 Blacklist</button>
                <button type="button" class="ui-button ui-button--secondary ui-button--small" data-admin-only data-admin-viewport="upload" data-upload-history title="View Upload History (Admin)">📜 History</button>
                <button type="button" class="toggle-pin-button" data-admin-only data-admin-viewport="upload" data-upload-pin-toggle title="Enable PIN requirement for uploads (Currently Off)" aria-label="Toggle PIN requirement (currently disabled)"><span class="loading-spinner" data-upload-pin-spinner hidden role="progressbar" aria-label="Saving PIN requirement"></span></button>
              </div>
              <div class="directory-breadcrumb-container">
                <div class="breadcrumb-navigation" data-upload-breadcrumbs><button type="button" class="breadcrumb-item current" data-upload-breadcrumb-path="/mnt/nas" aria-current="page">nas</button></div>
              </div>
              <div class="directory-loading-initial" data-upload-directory-loading hidden><span class="loading-spinner large" role="progressbar" aria-label="Loading directory tree"></span></div>
              <div class="directory-tree-container" data-upload-tree data-scaffold-slot="upload-tree" data-scaffold-placeholder="directory entries" role="tree">__UPLOAD_TREE_FRAGMENT__</div>
            </div>
            <div class="file-upload-section" data-upload-regular="file-ingress" data-upload-file-section>
              <input type="file" multiple data-upload-file aria-label="Upload files">
              <button type="button" class="ui-button ui-button--primary ui-button--medium" data-upload-submit disabled>Upload Selected Files</button>
            </div>
          </div>
          <dialog class="crown-dialog" data-size="large" data-upload-history-backdrop data-upload-history-modal aria-labelledby="upload-history-title">
            <button type="button" class="crown-dialog__close" data-upload-modal-close data-modal-dismiss aria-label="Close">×</button>
            <h2 class="crown-dialog__title" id="upload-history-title">Upload History</h2>
            <div class="crown-dialog__body" tabindex="0" aria-label="Upload history entries">
              <div data-upload-history-empty hidden><div class="uploadHistoryModal empty"><div class="upload-history-empty-message">No upload history available</div></div></div>
              <div data-upload-history-list hidden></div>
            </div>
            <div class="crown-dialog__actions">__UPLOAD_HISTORY_ACTION_ROW__</div>
          </dialog>
          <div class="modal-overlay" data-upload-blacklist-backdrop data-upload-blacklist-modal aria-hidden="true" hidden>
            <section class="modal" role="dialog" aria-modal="true" aria-labelledby="upload-blacklist-title">
              <button type="button" class="modal-close" data-upload-modal-close data-modal-dismiss aria-label="Close modal">×</button><h2 class="modal-title" id="upload-blacklist-title">Manage Blacklist</h2>
              <div class="modal-content"><div class="blacklist-manager"><div class="blacklist-entries" data-upload-blacklist-entries></div><div class="blacklist-controls"><form class="add-entry" data-upload-blacklist-form><input type="text" class="entry-input" placeholder="Enter path to blacklist" data-upload-blacklist-input><button type="button" class="ui-button ui-button--secondary ui-button--small" data-upload-blacklist-add>New</button></form></div></div></div>
              __BLACKLIST_ACTION_ROW__
            </section>
          </div>
          <div class="modal-overlay" data-upload-pin-backdrop data-upload-pin-modal aria-hidden="true" hidden>
            <section class="modal" role="dialog" aria-modal="true" aria-labelledby="upload-pin-title">
              <button type="button" class="modal-close" data-upload-pin-cancel data-modal-dismiss aria-label="Close modal">×</button><h2 class="modal-title" id="upload-pin-title">Admin PIN Required</h2>
              <div class="modal-content"><form class="pin-modal-form" data-upload-pin-form><p>Please enter the admin PIN to proceed with the upload.</p><input type="text" name="username" autocomplete="username" style="position:absolute;left:-9999px;opacity:0" tabindex="-1" aria-hidden="true"><input type="password" placeholder="Admin PIN" aria-label="Admin PIN" class="pin-input" autocomplete="new-password" data-upload-pin-input><p data-upload-pin-message role="alert" aria-live="polite"></p></form></div>
              <div class="modal-buttons"><button type="button" class="secondary" data-upload-pin-cancel data-modal-dismiss>Cancel</button><button type="button" data-upload-pin-confirm>Confirm</button></div>
            </section>
          </div>
          <pre class="readout admin-quarry-note" id="upload-readout" data-upload-receipt-readout>Upload Caduceus receipts are diagnostic evidence, not the visible progress UI.</pre>
        </div>
      </section>
      <section class="pane" id="pane-backblaze" data-pane-panel="backblaze" data-view-panel="backblaze" data-admin-only-pane="true" data-scaffold-root data-guest-id="backblaze" data-scaffold-version="1" role="tabpanel" aria-label="Backups">
        <article class="backblaze-tablet" data-backblaze-tablet>
          <div class="backblaze-ribbon" data-backblaze-ribbon><div>Happened <span data-backups-happened>Loading…</span></div><div>Next <span data-backups-next>Loading…</span></div><button type="button" class="ui-button ui-button--secondary ui-button--small" data-backups-open="schedule">Change times</button><button type="button" class="ui-button ui-button--secondary ui-button--small" data-backups-open="ledger">≡ Ledger</button></div>
          <div class="backup-places" data-backblaze-panel="main">
            <section class="backup-place" data-backup-place="box"><div class="backup-place-label"><strong>In this box</strong>__BACKUPS_BOX_EXPLAIN__</div><div class="backup-place-body"><div class="backup-heading"><strong data-backups-headline>Checking your backup schedule…</strong><div><button type="button" class="ui-button ui-button--secondary ui-button--small" data-backups-sync hidden>Sync now</button><button type="button" class="ui-button ui-button--secondary ui-button--small" data-backups-open="schedule">Schedule</button></div></div><div class="backup-drives" data-backups-drives></div><p data-backups-no-nas hidden>Copying to your backup drive is not scheduled yet. Press Schedule to choose when.</p></div></section>
            <section class="backup-place" data-backup-place="room"><div class="backup-place-label"><strong>In another room</strong>__BACKUPS_PAIR_EXPLAIN__</div><div class="backup-place-body"><button type="button" class="ui-button ui-button--secondary ui-button--small" data-pair-open-picker>Add a drive in another room</button><div data-backups-pair-waiting></div><div class="backup-drives" data-backups-paired-boxes></div><div data-backups-room-empty hidden>__BACKUPS_ROOM_EMPTY__</div></div></section>
            <section class="backup-place" data-backup-place="away"><div class="backup-place-label"><strong>Away from home</strong>__BACKUPS_AWAY_EXPLAIN__</div><div class="backup-place-body"><button type="button" class="ui-button ui-button--secondary ui-button--small" data-backups-open="add">+ Add off-site copy</button><div data-backups-buckets></div></div></section>
          </div><p data-backups-result role="status"></p>
          __BACKUPS_PAIR_ASK_DIALOG__
          <div class="backup-overlay" data-backups-modal="pair-remove" hidden><section class="backup-dialog" role="dialog" aria-modal="true" aria-label="Remove backup box"><p data-pair-remove-question></p>__BACKUPS_PAIR_REMOVE_ROW__</section></div>
          <div class="backup-overlay" data-backups-modal="add" data-modal-sticky hidden><section class="backup-dialog" role="dialog" aria-modal="true" aria-label="Add off-site copy"><h2>Backblaze B2 — Recommended</h2><p>Encrypted cloud storage for a copy away from home.</p><a href="https://www.backblaze.com/sign-up/cloud-storage" target="_blank" rel="noopener noreferrer">Create a Backblaze account</a><label>Bucket <input data-add-bucket></label><label>Key ID <input data-add-key autocomplete="off"></label><label>Application key <input data-add-secret type="password" autocomplete="new-password"></label><div class="backup-muted">S3-compatible storage — coming later</div><div class="backup-muted">A server you run (SFTP) — coming later</div><p>HomeServer is not affiliated with Backblaze. Backblaze and B2 are trademarks of Backblaze, Inc.</p>__BACKUPS_ADD_ROW__</section></div>
          <div class="backup-overlay" data-backups-modal="skip" hidden><section class="backup-dialog" role="dialog" aria-modal="true" aria-label="Skip repositories in this off-site copy"><h2>Skip repositories in this off-site copy</h2><p>Everything on your Git server is included. Name anything you don't need off-site, like copies of other people's projects that you can download again.</p><div class="backup-note"><strong>What to type</strong><p>Copy the name from the repository's web address on your Git server:</p><code>git.home.arpa/owner/repository</code><p>owner = skips every repository of that person or organization<br>owner/repository = skips just that one repository</p><p>Letters, numbers, - _ and . only. Capitals don't matter.</p></div><label>Add a name <input data-skip-input></label><button type="button" class="ui-button ui-button--secondary ui-button--small" data-skip-add>Add</button><div data-skip-chips></div><p>Each name is checked against this box's own Git server when you add it. Nothing is listed or kept.</p><p class="backup-note">Skipped repositories are not uploaded. Your Git server's own records of them stay in the copy, so after a restore they come back empty and you can download them again.</p>__BACKUPS_SKIP_ROW__</section></div>
          <div class="backup-overlay" data-backups-modal="folders" hidden><section class="backup-dialog" role="dialog" aria-modal="true" aria-label="Folders in this off-site copy"><h2>Folders in this off-site copy</h2><p>Your whole drive is already mirrored at home. Off-site is for what you could not stand to lose if the house is lost: pick those folders here. This list is read live from your main drive each time you open it.</p><p>Main drive <span data-folder-path>/mnt/nas</span></p><button type="button" class="ui-button ui-button--secondary ui-button--small" data-folder-up>Back</button><div data-folder-list></div><p data-folder-selected>Selected: 0 folders</p><p class="backup-note">The first upload sends all of it; after that only what changed goes up each time backups run. Your provider bills you for what is stored.</p>__BACKUPS_FOLDERS_ROW__</section></div>
          <div class="backup-overlay" data-backups-modal="schedule" hidden><section class="backup-dialog" role="dialog" aria-modal="true" aria-label="When backups run"><h2>When backups run</h2><p>One schedule for everything, run in order, one at a time.</p><div class="backup-note" data-schedule-paused hidden>Backups are paused after a drive swap — The copy direction may have changed. Check your drives, then turn them back on. <label>On <input type="checkbox" data-schedule-on></label></div><label>How often <select data-schedule-frequency><option value="">Choose…</option><option value="daily">Every day</option><option value="weekly">Once a week</option><option value="manual">Only when I press Sync</option></select></label><label>Time <input type="time" value="02:00" data-schedule-time></label><label data-schedule-day-wrap>Day <select data-schedule-day><option value="Mon">Monday</option><option value="Tue">Tuesday</option><option value="Wed">Wednesday</option><option value="Thu">Thursday</option><option value="Fri">Friday</option><option value="Sat">Saturday</option><option value="Sun">Sunday</option></select></label><div data-schedule-order></div><p class="backup-note">If the box is off at that time, or loses power during a backup, it catches up once when it is back.</p>__BACKUPS_SCHEDULE_ROW__</section></div>
          <div class="backup-overlay" data-backups-modal="ledger" hidden><section class="backup-dialog backup-dialog-wide" role="dialog" aria-modal="true" aria-label="Everything your backups have done"><h2>Everything your backups have done</h2><p>Newest first. Kept on this box; reading it costs nothing.</p><label>Filter <select data-ledger-filter><option value="all">All</option><option value="drives">Backup drives</option><option value="offsite">Off-site</option><option value="problems">Problems only</option></select></label><div class="backup-table-wrap ui-table ui-table--ruled ui-table--stack-grid"><table><thead><tr><th>When</th><th>What</th><th>Result</th><th>Took</th></tr></thead><tbody data-ledger-rows></tbody></table></div><button type="button" class="ui-button ui-button--secondary ui-button--small" data-ledger-more hidden>Show older</button><div class="backup-note"><strong>Listing anything from Backblaze can cost you money</strong><p>Every list is a request to Backblaze, and Backblaze bills for requests on your account. This box never lists on its own. It asks only when you press the button below and confirm. Everything else on this page is read from this box and costs nothing.</p><label>Off-site copy <select data-snapshot-bucket></select></label><p>The list shows every copy kept in this bucket, to restore from.</p><button type="button" class="ui-button ui-button--secondary ui-button--small" data-snapshots-ask>List stored copies…</button><div data-snapshots-result></div></div><button type="button" class="ui-button ui-button--secondary ui-button--medium" data-backups-close data-modal-dismiss>Close</button></section></div>
          <div class="backup-overlay" data-backups-modal="confirm" hidden><section class="backup-dialog" role="dialog" aria-modal="true" aria-label="Confirm Backblaze listing"><p>This asks Backblaze and may cost you money. List stored copies now?</p>__BACKUPS_CONFIRM_ROW__</section></div>
        </article>
      </section>
      <section class="pane" id="pane-linker" data-pane-panel="linker" data-view-panel="linker" data-admin-only-pane="true" role="tabpanel" aria-label="Linker" data-admin-only="true" data-admin-viewport="linker">
        <article class="linker-tablet" data-linker-tablet><p>Linker admission is loaded when this pane is admitted.</p></article>
      </section>
      __CARTRIDGE_PANES__
      __DEVICES_PANE__
      </div>
    </section>
  </main>
  <!-- Body-level overlays preserve fixed viewport anchoring outside the transformed Immortal Floor. -->
  <div class="portal-modal-overlay" data-add-portal-modal hidden>
    <div class="portal-modal-content"><div class="add-portal-modal">
      <div class="modal-header"><h2>Add Portal</h2><button type="button" class="close-button" data-portal-modal-close data-modal-dismiss aria-label="Close modal"><i class="fas fa-times"></i></button></div>
      <form class="portal-form" data-portal-add-form novalidate>
        <div class="form-group"><label for="portal-name">Name__PORTAL_NAME_DOT__</label><input id="portal-name" name="name" type="text" placeholder="Jellyfin"><span class="error-text" data-portal-error-for="name" hidden></span></div>
        <div class="form-group"><label for="portal-description">Description__PORTAL_DESCRIPTION_DOT__</label><input id="portal-description" name="description" type="text" placeholder="Family movies and shows"><span class="error-text" data-portal-error-for="description" hidden></span></div>
        <div class="form-group"><label for="portal-local-url">Address__PORTAL_ADDRESS_DOT__</label><input id="portal-local-url" name="localURL" type="url" placeholder="https://jellyfin.home.arpa"><span class="error-text" data-portal-error-for="localURL" hidden></span></div>
        <div class="form-group"><div class="portal-kind-row"><label>Kind</label><span data-portal-kind-dot>__PORTAL_KIND_DOT__</span></div>__PORTAL_KIND_CHOICE__</div>
        __PORTAL_MORE_OPTIONS__
        <p class="error-text" data-portal-add-error role="alert" hidden></p>
        <div class="form-actions"><button type="button" class="cancel-button" data-portal-modal-close data-modal-dismiss>Cancel</button><button type="submit" class="submit-button">Add Portal</button></div>
      </form>
    </div></div>
  </div>
  <div class="portal-modal-overlay" data-service-status-modal hidden>
    <div class="portal-modal-content">
      <div class="service-status-modal"><button type="button" data-portal-modal-close data-modal-dismiss hidden></button><pre class="service-status-content" data-service-status-content></pre><button type="button" class="ui-button ui-button--primary ui-button--small" data-service-status-copy>Copy to Clipboard</button></div>
    </div>
  </div>
  <div class="modal-overlay" data-add-tab-modal aria-hidden="true" hidden>
    <section class="modal" role="dialog" aria-modal="true" aria-label="Add a tab">
      <button type="button" class="modal-close" data-add-tab-modal-close data-modal-dismiss aria-label="Close Add tab modal">×</button>
      <div class="modal-content">
        <div class="ui-tab-group" role="tablist" aria-label="Ways to add a tab">
          <button type="button" class="ui-tab ui-tab--active active" id="add-tab-make" role="tab" aria-selected="true" aria-controls="add-tab-make-panel" data-add-tab-road="make"><span class="ui-tab__content"><span class="ui-tab__label">Make one</span></span></button>
          <button type="button" class="ui-tab" id="add-tab-show" role="tab" aria-selected="false" aria-controls="add-tab-show-panel" data-add-tab-road="show"><span class="ui-tab__content"><span class="ui-tab__label">Show something running</span></span></button>
        </div>
        <div id="add-tab-make-panel" role="tabpanel" aria-labelledby="add-tab-make" data-add-tab-body="make">
          <p>Your assistant can make a tab for you. Tell it what you want to see, and it builds the tab in your HomeServer's look. Every time it changes the tab, your HomeServer rebuilds it and keeps it up to date.</p>
          <form class="portal-form" data-made-tab-form>
            <div class="form-group"><label for="tab-request">Request for your assistant__TAB_REQUEST_DOT__</label><input id="tab-request" data-tab-request type="text" readonly value="Make me a HomeServer tab that shows ________. Follow the HomeServer guide &quot;Your own tab&quot; and tell me when its first Release is ready."><button type="button" class="ui-button ui-button--secondary ui-button--small" data-tab-copy>Copy</button> <span data-tab-guide></span></div>
            <p>Already built one? Paste its address here.</p>
            <div class="form-group"><label for="tab-repo">Repository address__TAB_REPO_DOT__</label><input id="tab-repo" name="repo" type="text" required placeholder="https://git.home.arpa/you/cartridge-weather"></div>
            <div data-tab-refusals aria-live="polite"></div>
            <div class="modal-actions"><button type="button" class="ui-button ui-button--secondary" data-tab-check>Check</button><button type="submit" class="ui-button ui-button--primary">Add tab</button></div>
          </form>
          <p class="help-text">Page already running somewhere? Use "Show something running".</p>
        </div>
        <div id="add-tab-show-panel" role="tabpanel" aria-labelledby="add-tab-show" data-add-tab-body="show" hidden>
          <p>Already running something with its own web page, like Jellyfin? Give it a name and its address and it shows up as a tab. The page still lives where it runs.</p>
          <form class="portal-form" data-cartridge-add-form>
            <div class="form-group"><label for="tab-title">Name__TAB_NAME_DOT__</label><input id="tab-title" name="title" type="text" required maxlength="80" placeholder="Media Server"></div>
            <div class="form-group"><label for="tab-url">Address__TAB_ADDRESS_DOT__</label><input id="tab-url" name="url" type="url" required placeholder="http://home.arpa:8096/web/"></div>
            <div class="form-group"><label class="ui-switch"><span class="ui-switch__text"><span class="ui-switch__label">Only admins see it__TAB_ADMIN_DOT__</span><span class="ui-switch__description">Turn on to keep this tab hidden unless someone is in Admin Mode.</span></span><span class="ui-switch__control"><input class="ui-switch__input" name="adminOnly" type="checkbox" role="switch"><span class="ui-switch__track"></span></span></label></div>
            <div class="modal-actions"><button type="submit" class="ui-button ui-button--primary">Add tab</button></div>
          </form>
          <p class="help-text">Want a tab built for you instead? Use "Make one".</p>
        </div>
        <section aria-label="Loaded tabs"><ul data-cartridge-management-list aria-label="Loaded tabs"></ul><p data-tab-list-status role="status" aria-live="polite" hidden></p></section>
      </div>
    </section>
  </div>
  <div class="toast-container coronatio-toast-stack" data-coronatio-toast-stack aria-live="polite" aria-atomic="false"></div>
  <script>
    var coronatioAttendanceRuntimeKey = Symbol.for('coronatio.attendance.runtime.v1');
    var coronatioAttendanceRuntime = globalThis[coronatioAttendanceRuntimeKey];
    if (!coronatioAttendanceRuntime) {
      const nativeFetch = window.fetch.bind(window);
      coronatioAttendanceRuntime = {
        documentIncarnation: (globalThis.crypto?.randomUUID?.() || `${Date.now()}-${Math.random()}`).replace(/[^a-zA-Z0-9._-]/g, ''),
        inactivityHeadless: false,
        currentAttendance: null,
        lastEligibleActivity: Date.now(),
        lastAttendanceTouch: 0,
        fetchDecorationCount: 1,
        htmxHandlerInstallCount: 0,
        activityCensusInstallCount: 0,
      };
      const decoratedFetch = (input, init = {}) => {
        const headers = new Headers(init.headers || {});
        headers.set('X-Caduceus-Document', coronatioAttendanceRuntime.documentIncarnation);
        if (coronatioAttendanceRuntime.currentAttendance) headers.set('X-Caduceus-Attendance', coronatioAttendanceRuntime.currentAttendance);
        return nativeFetch(input, { ...init, headers, credentials: 'same-origin' });
      };
      Object.defineProperty(decoratedFetch, '__coronatioAttendanceDecoratorDepth', { value: 1 });
      coronatioAttendanceRuntime.decoratedFetch = decoratedFetch;
      Object.defineProperty(globalThis, coronatioAttendanceRuntimeKey, { value: coronatioAttendanceRuntime, configurable: false });
      window.fetch = decoratedFetch;
    }
    if (!coronatioAttendanceRuntime.htmxConfigRequestHandler) {
      coronatioAttendanceRuntime.htmxConfigRequestHandler = event => {
        event.detail.headers['X-Caduceus-Document'] = coronatioAttendanceRuntime.documentIncarnation;
        if (coronatioAttendanceRuntime.currentAttendance) event.detail.headers['X-Caduceus-Attendance'] = coronatioAttendanceRuntime.currentAttendance;
      };
      document.addEventListener('htmx:configRequest', coronatioAttendanceRuntime.htmxConfigRequestHandler);
      coronatioAttendanceRuntime.htmxHandlerInstallCount++;
    }
    const appRoot = document.querySelector('[data-product="Coronatio"]');
    const tabBar = document.querySelector('[role="tablist"]');
    let tabs = [...document.querySelectorAll('[data-pane]')];
    let panes = [...document.querySelectorAll('[data-pane-panel]')];
    const immortalFloorShell = document.querySelector('[data-immortal-floor-shell]');
    const immortalFloorGuestSlot = document.querySelector('[data-immortal-floor-layer="2"]');
    panes.forEach(pane => pane.dataset.immortalFloorLayer = '2');
    const htmxOrgan = window.htmx;
    if (htmxOrgan && htmxOrgan.config) {
      htmxOrgan.config.allowScriptTags = false;
      htmxOrgan.config.selfRequestsOnly = true;
      htmxOrgan.config.includeIndicatorStyles = false;
    }
    function serviceCardFromHtmxEvent(event) {
      const detail = event.detail || {};
      for (const candidate of [detail.target, detail.elt, event.target]) {
        if (!(candidate instanceof Element)) continue;
        const card = candidate.closest('[data-service-card]');
        if (card instanceof HTMLElement) return card;
      }
      return null;
    }
    function panelFromHtmxEvent(event) {
      if (serviceCardFromHtmxEvent(event)) return null;
      const detail = event.detail || {};
      const candidate = detail.target || detail.elt || event.target;
      return candidate instanceof Element ? candidate.closest('[data-view-panel]') : null;
    }
    function faultKindFromResponse(event, fallback) {
      const text = event.detail?.xhr?.responseText || '';
      if (!text.includes('data-cartridge-fault-kind')) return fallback;
      const template = document.createElement('template');
      template.innerHTML = text;
      const fault = template.content.querySelector('[data-cartridge-fault-kind]');
      return fault instanceof HTMLElement && fault.dataset.cartridgeFaultKind ? fault.dataset.cartridgeFaultKind : fallback;
    }
    function presentCartridgeFault(kind, event) {
      const xhr = event.detail?.xhr || null;
      const floor = window.immortalFloor;
      const admission = floor?.admissionOwner(xhr);
      if (!admission) return;
      const panel = panelFromHtmxEvent(event);
      if (!(panel instanceof HTMLElement) || panel !== admission.pane) return;
      const panelId = admission.guest;
      // A structure failure belongs to this admission request; the floor's
      // admission owner decides whether an outgoing healthy view survives.
      document.documentElement.dataset.cartridgeFaultReceipt = 'typed';
      document.documentElement.dataset.cartridgeFaultLast = kind;
      showCoronatioToast(`Pane could not be loaded (${kind}).`, 'error');
      const coldFault = floor.failAdmission(xhr, kind) === true;
      if (coldFault && panelId) {
        xeniaRetryIntent = panelId;
        scheduleXeniaColdRetry(panelId);
      }
    }
    function presentServiceCardFault(kind, event) {
      const card = serviceCardFromHtmxEvent(event);
      if (!(card instanceof HTMLElement)) return false;
      const id = card.dataset.serviceCard || '';
      const samba = id === 'samba-file-sharing';
      const status = document.createElement('div');
      status.className = samba ? 'samba-status' : 'ssh-status';
      status.dataset.adminToggleCard = id || 'service';
      status.dataset.serviceCardFaultKind = String(kind || 'service-card-unavailable');
      const heading = document.createElement('h3');
      heading.textContent = id === 'ssh-password-authentication'
        ? 'SSH Password Authentication'
        : id === 'ssh-service'
          ? 'SSH Service'
          : samba
            ? 'Samba File Sharing'
            : 'Service';
      const controls = document.createElement('div');
      controls.className = samba ? 'samba-toggle' : 'ssh-toggle';
      const label = document.createElement('span');
      label.className = 'toggle-label';
      label.textContent = 'Unavailable';
      controls.append(label);
      status.append(heading, controls);
      card.replaceChildren(status);
      card.dataset.serviceCardFaultKind = String(kind || 'service-card-unavailable');
      return true;
    }
    document.body.addEventListener('htmx:timeout', event => presentCartridgeFault('timeout', event));
    document.body.addEventListener('htmx:responseError', event => presentCartridgeFault(faultKindFromResponse(event, 'upstream-error'), event));
    document.body.addEventListener('htmx:sendError', event => presentCartridgeFault('proxy-unreachable', event));
    const xeniaColdRetries = new Map();
    const xeniaRetryDelays = [5000, 15000, 30000];
    let xeniaRetryIntent = null;
    function cancelXeniaColdRetries(nextIntent = null) {
      for (const [id, retry] of xeniaColdRetries) {
        if (retry.timer !== null) window.clearTimeout(retry.timer);
        retry.timer = null;
        if (!retry.inFlight) xeniaColdRetries.delete(id);
      }
      xeniaRetryIntent = nextIntent;
    }
    function scheduleXeniaColdRetry(id) {
      if (!id || xeniaRetryIntent !== id) return;
      let retry = xeniaColdRetries.get(id);
      if (!retry) {
        retry = { attempt: 0, timer: null, inFlight: false };
        xeniaColdRetries.set(id, retry);
      }
      if (retry.timer !== null || retry.inFlight) return;
      const delay = xeniaRetryDelays[Math.min(retry.attempt, xeniaRetryDelays.length - 1)];
      retry.timer = window.setTimeout(async () => {
        retry.timer = null;
        if (xeniaRetryIntent !== id || xeniaColdRetries.get(id) !== retry || window.getImmortalFloorState?.() === 'Seated') {
          xeniaColdRetries.delete(id);
          return;
        }
        retry.inFlight = true;
        retry.attempt += 1;
        try {
          const seated = await showPane(id, { refresh: true });
          const panel = panes.find(candidate => candidate.dataset.panePanel === id);
          if (seated === true && window.getImmortalFloorState?.() === 'Seated' && panel?.classList.contains('active')) {
            retry.inFlight = false;
            cancelXeniaColdRetries(null);
            return;
          }
        } catch (_) {}
        retry.inFlight = false;
        if (xeniaRetryIntent === id && xeniaColdRetries.get(id) === retry) scheduleXeniaColdRetry(id);
        else xeniaColdRetries.delete(id);
      }, delay);
    }
    document.body.addEventListener('click', event => {
      const tab = event.target instanceof Element ? event.target.closest('[data-pane]') : null;
      if (tab?.dataset.pane && !event.target.closest('button')) cancelXeniaColdRetries(tab.dataset.pane);
    }, true);
    document.body.addEventListener('keydown', event => {
      const tab = event.target instanceof Element ? event.target.closest('[data-pane]') : null;
      if (tab?.dataset.pane && !event.target.closest('button') && (event.key === 'Enter' || event.key === ' ')) cancelXeniaColdRetries(tab.dataset.pane);
    }, true);
    let statsHydrationInFlight = false;
    document.body.addEventListener('htmx:afterSwap', event => {
      const card = serviceCardFromHtmxEvent(event);
      if (card instanceof HTMLElement) {
        const fault = card.querySelector('[data-service-card-fault-kind]');
        if (fault instanceof HTMLElement && fault.dataset.serviceCardFaultKind) {
          card.dataset.serviceCardFaultKind = fault.dataset.serviceCardFaultKind;
        } else {
          delete card.dataset.serviceCardFaultKind;
        }
        return;
      }
      const panel = panelFromHtmxEvent(event);
      if (!(panel instanceof HTMLElement)) return;
      const xhr = event.detail?.xhr || null;
      if (window.immortalFloor?.isAdmissionRequest(xhr) && window.immortalFloor?.admissionOwner(xhr)?.pane === panel) panel.dataset.viewportFaulted = 'false';
    });
    const fallbackTab = 'admin';
    const storageKey = 'coronatio.flask-react-tabbar.v1';
    const loadTabState = () => {
      try { return JSON.parse(localStorage.getItem(storageKey) || '{}'); }
      catch (_) { return {}; }
    };
    const saveTabState = state => localStorage.setItem(storageKey, JSON.stringify(state));
    const tabState = Object.assign({ starredTab: 'stats' }, loadTabState());
    const headerState = { isAdmin: false };
    const adminButton = document.querySelector('[data-admin-button]');
    const changePinButton = document.querySelector('[data-change-pin-button]');
    const modalBackdrop = document.querySelector('[data-pin-modal-backdrop]');
    const modalTitle = document.getElementById('pin-modal-title');
    const modalMessage = document.querySelector('[data-pin-modal-message]');
    const infoBackdrop = document.querySelector('[data-info-modal-backdrop]');
    const infoTitle = infoBackdrop.querySelector('[data-info-modal-title]');
    const infoBody = infoBackdrop.querySelector('[data-info-modal-body]');
    const themeChoiceRow = infoBackdrop.querySelector('[data-theme-choice-row]');
    const currentPinInput = document.querySelector('[data-pin-current]');
    const changeCurrentPinInput = document.querySelector('[data-pin-change-current]');
    const newPinInput = document.querySelector('[data-pin-new]');
    const confirmPinInput = document.querySelector('[data-pin-confirm]');
    const internetIndicator = document.querySelector('[data-internet-status-indicator]');
    const internetState = { status: 'loading', publicIp: undefined, speedTestResults: null, speedTestError: null, isSpeedTesting: false };
    let modalMode = 'enter';
    function renderThemeChoices() {
      if (!themeChoiceRow) return;
      themeChoiceRow.innerHTML = '';
      (window.CrownTheme?.names() || []).forEach(name => {
        const button = document.createElement('button');
        button.type = 'button';
        button.className = 'theme-choice';
"####;
    use maud::Render;
    use xenia_kit::fragment::DataSeat;
    use xenia_kit::ux::{ActionRow, Button, ButtonTone, Dialog, DialogId, DialogSeats, DialogSize, Input, Size};
    let row = |back_seat: &str, confirm_seat: &str, label: &str| {
        let back = Button { tone: Some(ButtonTone::Secondary), size: Some(Size::Medium), ..Button::dismiss("Cancel") };
        let confirm = Button { tone: Some(ButtonTone::Primary), size: Some(Size::Medium), button_type: true, ..Button::new(label) };
        let mut row = ActionRow::new(back, confirm);
        row.seats.back.push(DataSeat::new(back_seat, None).expect("valid backup seat"));
        row.seats.confirm.push(DataSeat::new(confirm_seat, None).expect("valid backup seat"));
        row.render().into_string()
    };
    let action_row = |back_seat: &str, confirm_seat: &str, label: &str, disabled: bool| {
        let back = Button { tone: Some(ButtonTone::Secondary), size: Some(Size::Medium), ..Button::dismiss("Close") };
        let confirm = Button { tone: Some(ButtonTone::Primary), size: Some(Size::Medium), button_type: true, disabled, ..Button::new(label) };
        let mut row = ActionRow::new(back, confirm);
        row.seats.back.push(DataSeat::new(back_seat, None).expect("valid close seat"));
        row.seats.confirm.push(DataSeat::new(confirm_seat, None).expect("valid action seat"));
        row.render().into_string()
    };
    let info_row = action_row("data-info-modal-close", "data-info-modal-save", "Save now / retry", true)
        .replace("data-info-modal-save", "data-info-modal-save hidden");
    let info_seat = |name: &str| vec![DataSeat::new(name, None).expect("valid info dialog seat")];
    let mut info_dialog = Dialog::new(
        DialogId::new("info-modal-dialog").expect("valid info dialog id"),
        "Status",
        DialogSize::Medium,
        maud::html! {
            div id="info-modal-body" data-info-modal-body {}
            div class="theme-choice-row" data-theme-choice-row hidden data-theme-json-source="/api/themes" {}
        },
    )
    .with_seats(DialogSeats {
        dialog: info_seat("data-info-modal-backdrop"),
        title: info_seat("data-info-modal-title"),
        close: info_seat("data-info-modal-close"),
        ..DialogSeats::default()
    });
    info_dialog.actions = Some(maud::PreEscaped(info_row));
    // The pinned Button and Input builders do not expose caller attributes.
    let pair_button = |label: &str, hook: &str| {
        let button = Button {
            tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true,
            ..Button::new(label)
        };
        maud::PreEscaped(button.render().into_string().replacen("<button ", &format!("<button {hook} "), 1))
    };
    let pair_pin = Input { kind: Some("password".into()), ..Input::default() };
    let pair_pin = maud::PreEscaped(pair_pin.render().into_string().replacen(
        "<input ", r#"<input autocomplete="off" data-pair-ask-pin "#, 1,
    ));
    let mut pair_ask_dialog = Dialog::new(
        DialogId::new("backups-pair-ask-dialog").expect("valid pairing dialog id"),
        "Add a drive in another room",
        DialogSize::Medium,
        maud::html! {
            div data-pair-picker-step {
                p { "A second copy on a drive in another room helps keep your files if one room is lost. Plug a drive into the other device, then choose it below." }
                (pair_button("Refresh", "data-pair-refresh-picker"))
                div data-pair-candidates aria-live="polite" { "Checking for other devices…" }
            }
            div data-pair-pin-step hidden {
                p data-pair-ask-drive {}
                label { span data-pair-ask-label {} " " (pair_pin) }
                (pair_button("Back", "data-pair-ask-back"))
            }
            p data-backup-local-result role="status" {}
        },
    )
    .with_seats(DialogSeats {
        dialog: vec![
            DataSeat::new("data-backups-modal", Some("pair-ask".into())).expect("valid backup seat"),
            DataSeat::new("data-modal-sticky", None).expect("valid sticky seat"),
        ],
        close: vec![DataSeat::new("data-backups-close", None).expect("valid close seat")],
        ..DialogSeats::default()
    });
    pair_ask_dialog.actions = Some(maud::PreEscaped(row("data-backups-close", "data-pair-ask-submit", "Ask")));
    let upload_history_row = {
        let back = Button { tone: Some(ButtonTone::Secondary), size: Some(Size::Medium), ..Button::dismiss("Close") };
        let confirm = Button { tone: Some(ButtonTone::Danger), size: Some(Size::Medium), button_type: true, disabled: true, ..Button::new("Clear History") };
        let mut row = ActionRow::new(back, confirm);
        row.seats.back.push(DataSeat::new("data-upload-modal-close", None).expect("valid close seat"));
        row.seats.confirm.push(DataSeat::new("data-upload-clear-history", None).expect("valid action seat"));
        row.render().into_string()
    };
    render_backups_explainers(&template
        .replace("__INFO_DIALOG__", &info_dialog.render().into_string())
        .replace("__UPLOAD_HISTORY_ACTION_ROW__", &upload_history_row)
        .replace("__BLACKLIST_ACTION_ROW__", &action_row("data-upload-modal-close", "data-upload-blacklist-submit", "Submit", false))
        .replace("__BACKUPS_PAIR_ASK_DIALOG__", &pair_ask_dialog.render().into_string())
        .replace("__BACKUPS_PAIR_REMOVE_ROW__", &row("data-backups-close", "data-pair-remove-submit", "Remove"))
        .replace("__BACKUPS_ADD_ROW__", &row("data-backups-close", "data-add-submit", "Add"))
        .replace("__BACKUPS_SKIP_ROW__", &row("data-backups-close", "data-skip-save", "Save"))
        .replace("__BACKUPS_FOLDERS_ROW__", &row("data-backups-close", "data-folder-save", "Save"))
        .replace("__BACKUPS_SCHEDULE_ROW__", &row("data-backups-close", "data-schedule-save", "Save"))
        .replace("__BACKUPS_CONFIRM_ROW__", &row("data-snapshots-cancel", "data-snapshots-yes", "Yes, ask Backblaze")))
    }).as_str()
}
