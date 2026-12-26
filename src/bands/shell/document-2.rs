fn update_outcome_templates() -> maud::Markup {
    use maud::{html, Render};
    use xenia_kit::{
        composite::{UpdateOutcomePill, UpdateOutcomeStrip, UpdateOutcomeTone},
        fragment::DataSeat,
    };

    let strip = UpdateOutcomeStrip {
        label: "Recent outcomes".into(),
        pills: vec![],
        ..UpdateOutcomeStrip::default()
    };
    html! {
        template data-update-outcome-strip { (strip.render()) }
        @for tone in [UpdateOutcomeTone::Ok, UpdateOutcomeTone::Failed, UpdateOutcomeTone::Unknown] {
            template data-update-outcome-pill=(tone.as_str()) {
                (UpdateOutcomePill {
                    tone,
                    interactive: true,
                    seats: vec![DataSeat::new("data-update-view", Some("History".into())).expect("fixed seat")],
                    ..UpdateOutcomePill::default()
                }.render())
            }
        }
    }
}

fn upload_toolbar_buttons(session: Session) -> maud::Markup {
    use maud::html;
    use xenia_kit::{
        composite::{InformedBoolean, ScaleTone},
        fragment::DataSeat,
        ux::{Button, ButtonTone, Size},
    };

    let button = |label: &str, title: &str, action: &str, admin: bool| {
        let mut seats = Vec::new();
        if admin {
            seats.push(DataSeat::new("data-admin-only", None).expect("valid admin seat"));
            seats.push(
                DataSeat::new("data-admin-viewport", Some("upload".into()))
                    .expect("valid Upload viewport seat"),
            );
        }
        seats.push(DataSeat::new(action, None).expect("valid Upload toolbar action seat"));
        Button {
            tone: Some(ButtonTone::Secondary),
            size: Some(Size::Small),
            button_type: true,
            title: Some(title.into()),
            seats,
            ..Button::new(label)
        }
    };

    html! {
        (button("🔄", "Refresh Directory Tree", "data-upload-refresh", false))
        @if session == Session::Admin {
            (button("📌 Default", "Set as Default Directory (Admin)", "data-upload-set-default", true))
            (button("🚫 Blacklist", "Manage Blacklist (Admin)", "data-upload-blacklist", true))
            (button("📜 History", "View Upload History (Admin)", "data-upload-history", true))
            (InformedBoolean {
                active_tone: ScaleTone::Warning,
                disabled: true,
                seats: vec![
                    DataSeat::new("data-admin-only", None).expect("valid admin seat"),
                    DataSeat::new("data-admin-viewport", Some("upload".into())).expect("valid Upload viewport seat"),
                    DataSeat::new("data-upload-clobber-toggle", None).expect("valid clobber seat"),
                ],
                ..InformedBoolean::new("Overwrite", xenia_kit::explain_dot!("Overwrite", "Replaces existing files that have the same name in the selected folder.", Does, "When off, new uploads are renamed automatically so existing files stay intact."))
            })
            (InformedBoolean {
                icon: Some("🔒".into()),
                active_tone: ScaleTone::Success,
                disabled: true,
                aria_label: Some("Toggle PIN requirement (currently disabled)".into()),
                seats: vec![
                    DataSeat::new("data-admin-only", None).expect("valid admin seat"),
                    DataSeat::new("data-admin-viewport", Some("upload".into())).expect("valid Upload viewport seat"),
                    DataSeat::new("data-upload-pin-toggle", None).expect("valid PIN seat"),
                ],
                spinner_seats: vec![DataSeat::new("data-upload-pin-spinner", None).expect("valid PIN spinner seat")],
                ..InformedBoolean::new("PIN Required", xenia_kit::explain_dot!("PIN Required", "Asks for the household PIN before starting an upload.", Does, "When off, anyone on your home network can upload to allowed folders."))
            })
        }
    }
}

fn backups_button_templates() -> maud::Markup {
    use maud::html;
    use xenia_kit::ux::{Button, ButtonTone, Size};

    let button = |tone| Button {
        tone: Some(tone),
        size: Some(Size::Small),
        button_type: true,
        ..Button::new("")
    };
    html! {
        template data-backups-secondary-button-template { (button(ButtonTone::Secondary)) }
        template data-backups-danger-button-template { (button(ButtonTone::Danger)) }
        template data-backups-action-dot-template="run" {
            (xenia_kit::explain_dot!("Run now", "Starts an off-site copy to this bucket right away.", Does, "Only new or changed files are sent, and your box stays usable while it runs.").align_end())
        }
        template data-backups-action-dot-template="verify" {
            (xenia_kit::explain_dot!("Check connection", "Tests whether this HomeServer can sign in to this Backblaze bucket.", Limit, "Checks your saved key only and does not upload or change any files.").align_end())
        }
        template data-backups-action-dot-template="credentials" {
            (xenia_kit::explain_dot!("Update credentials", "Replaces the saved Backblaze key ID and application key for this bucket.", Does, "Use this after rotating keys in Backblaze so future copies keep working.").align_end())
        }
        template data-backups-action-dot-template="remove" {
            (xenia_kit::explain_dot!("Remove this copy", "Disconnects this bucket from your HomeServer and clears its folder list here.", Limit, "Your bucket and backup files in Backblaze are not deleted.").align_end())
        }
    }
}

fn header_buttons() -> maud::Markup {
    use maud::{html, Render};
    use xenia_kit::fragment::DataSeat;
    use xenia_kit::ux::{Button, ButtonTone, Size};

    let button = |label: &str, title: &str, seats: Vec<DataSeat>| Button {
        tone: Some(ButtonTone::Secondary),
        size: Some(Size::Small),
        button_type: true,
        title: Some(title.into()),
        seats,
        ..Button::new(label)
    };
    html! {
        (button(
            "light",
            "Current theme: light. Click to switch theme.",
            vec![DataSeat::new("data-theme-button", None).expect("valid theme button seat")],
        ).render())
        span data-admin-only hidden {
            (button(
                "Change PIN",
                "Change Admin Mode PIN",
                vec![
                    DataSeat::new("data-admin-only", None).expect("valid admin seat"),
                    DataSeat::new("data-change-pin-button", None).expect("valid change PIN seat"),
                ],
            ).render())
        }
        (button(
            "Enter Admin Mode",
            "Enter or exit Admin Mode",
            vec![
                DataSeat::new("data-admin-button", None).expect("valid admin button seat"),
                DataSeat::new("data-admin-state", Some("logged-out".into())).expect("valid admin state seat"),
            ],
        ).render())
    }
}

fn chrome_templates() -> maud::Markup {
    use maud::{html, Render};
    use xenia_kit::ux::{ToastKind, VisibleToast};

    html! {
        @for (name, kind) in [("info", ToastKind::Info), ("success", ToastKind::Success), ("warning", ToastKind::Warning), ("error", ToastKind::Error)] {
            template data-coronatio-toast-template=(name) {
                (VisibleToast { kind, message: String::new() }.render())
            }
        }
    }
}

fn backups_pane(change_times: &str, ledger: &str, pair_picker: &str, add_offsite: &str) -> maud::Markup {
    use maud::{html, PreEscaped, Render};
    use xenia_kit::{composite::{BubbleCard, DriveChiplet, DriveChipletSeats, MarkTone, PaneFrame, PaneTone, StatTile, StatusMark}, fragment::DataSeat, ux::{Button, ButtonTone, Size}};
    let seat = |name, value: Option<&str>| DataSeat::new(name, value.map(str::to_owned)).expect("valid Backups seat");
    let frame = |tone, title: &str, actions, place, body| PaneFrame {
        tone, title: Some(title.into()), head_actions: Some(actions), body,
        seats: vec![seat("data-backup-place", Some(place))], ..PaneFrame::default()
    };
    let sync_button = Button {
        tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true,
        seats: vec![seat("data-backups-sync", None)], ..Button::new("Sync now")
    }.render().into_string().replacen("<button", "<button hidden", 1);
    let ribbon = PaneFrame {
        tone: PaneTone::Success,
        seats: vec![seat("data-backblaze-ribbon", None)],
        body_seats: vec![seat("data-backblaze-ribbon-body", None)],
        body: html! {
            div { span class="backup-ribbon-label" { "Happened" } span data-backups-happened { "Loading…" } }
            div { span class="backup-ribbon-label" { "Next" } span data-backups-next { "Loading…" } }
            (PreEscaped(change_times)) (PreEscaped(ledger))
        }, ..PaneFrame::default()
    };
    let box_explain = html! { (xenia_kit::explain_dot!("In this box", "Your main drive holds your files, and the backup drive beside it is a full copy of it.", Limit, "A file leaves the copy only when you deleted it on purpose, and a copy cut short deletes nothing.")) };
    let pair_explain = html! { (xenia_kit::explain_dot!("Add a drive in another room", "Plug a USB drive into a HomeTV or HomeSI on your network, then choose it here.", Does, "Copies mirror to it automatically so one lost room does not take every copy.")) };
    let away_explain = html! { (xenia_kit::explain_dot!("Away from home", "A copy kept with a storage provider, in case the whole box is lost.", Does, "It is locked on this box before anything leaves, so the provider never sees your files.", Limit, "The password printed on your HomeServer opens it on a new box.")) };
    html! {
        (ribbon.render())
        div class="backup-places" data-backblaze-panel="main" {
            (frame(PaneTone::Accent, "In this box", box_explain, "box", html! {
                div class="backup-heading" { strong data-backups-headline { "Checking your backup schedule…" } div {
                    (PreEscaped(sync_button))
                } }
                div class="backup-drives" data-backups-drives {}
                p data-backups-no-nas hidden { "Copying to your backup drive is not scheduled yet. Press Change times to choose when." }
            }).render())
            (frame(PaneTone::Info, "In another room", pair_explain, "room", html! {
                (PreEscaped(pair_picker)) div data-backups-pair-waiting {} div class="backup-drives" data-backups-paired-boxes {}
                div data-backups-room-empty hidden { (xenia_kit::explain_empty!("No drive in another room yet.", "Press Add a drive in another room to put a copy there.")) }
            }).render())
            (frame(PaneTone::Warning, "Away from home", away_explain, "away", html! { (PreEscaped(add_offsite)) div data-backups-buckets {} }).render())
        }
        p data-backups-result role="status" {}
        (backups_button_templates())
        // The client overwrites these slots after cloning; the kit omits blank title, label, and reading slots.
        template data-backup-bubble-card-template { (BubbleCard { title: "Backup".into(), body: html! {}, ..BubbleCard::default() }) }
        template data-backup-stat-tile-template { (StatTile { label: "Metric".into(), reading: "—".into(), detail: Some(String::new()), ..StatTile::default() }) }
        template data-backup-box-chiplet-template {
            (DriveChiplet {
                clickable: true, subtitle: Some(String::new()), status: Some(StatusMark::new(MarkTone::Idle, "Checking…")), meta: Some(String::new()),
                seats: DriveChipletSeats {
                    root: vec![seat("data-box-chiplet", None)], title: vec![seat("data-box-title", None)],
                    subtitle: vec![seat("data-box-subtitle", None)], status: vec![seat("data-box-status", None)],
                    meter: vec![seat("data-box-meter", None)], usage_text: vec![seat("data-box-usage", None)],
                    meta: vec![seat("data-box-meta", None)], actions: vec![seat("data-box-actions", None)],
                    ..DriveChipletSeats::default()
                }, ..DriveChiplet::default()
            })
        }
    }
}

const CROWN_VENDOR_HEAD: &str = r#"  <link rel="stylesheet" href="/static/vendor/fontawesome/css/all.min.css" data-icon-substrate="fontawesome-free-5.15.4">
  <script src="/static/vendor/chart.umd.min.js" data-chart-dependency="chartjs-4.4.0"></script>
  <script src="/static/vendor/chartjs-plugin-datalabels.min.js" data-chart-dependency="chartjs-plugin-datalabels-2.2.0"></script>
"#;

fn shell_document_2() -> &'static str {
    static DOCUMENT: OnceLock<String> = OnceLock::new();
    DOCUMENT.get_or_init(|| {
        let template = r####"  <main class="app" data-product="Coronatio" data-source-material="homeserver-main-site" data-admin-mode="false">
    <header class="top-bar header">
      <div class="header-top-row">
        <div class="header-left"><span class="uptime" data-uptime-indicator title="Server uptime">connecting...</span></div>
        <div class="header-center">
          <div class="status-indicators" aria-label="Status indicators" data-indicator-spine="coronatio.indicators.v1">__INDICATOR_SPINE__</div>
        </div>
        <div class="header-right">
          __HEADER_BUTTONS__
        </div>
      </div>
    </header>
    __ADMIN_PIN_DIALOG__
    __INFO_DIALOG__
    __NOTE_AND_MANAGER_DIALOGS__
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
        __HEADLESS_DISCONNECT_PANE__
      </section>
      <section class="pane active" id="pane-stats" data-pane-panel="stats" data-view-panel="stats" data-scaffold-root data-guest-id="stats" data-scaffold-version="1" role="tabpanel" aria-label="Stats">
__STATS_PANE_BODY__
      </section>
      <section class="pane" id="pane-portals" data-pane-panel="portals" data-view-panel="portals" role="tabpanel" aria-label="Portals">
__PORTALS_PANE_BODY__
      </section>
      <section class="pane" id="pane-upload" data-pane-panel="upload" data-view-panel="upload" data-scaffold-root data-guest-id="upload" data-scaffold-version="1" role="tabpanel" aria-label="Upload">
__UPLOAD_PANE_BODY__
      </section>
      __CARTRIDGE_PANES__
      </div>
    </section>
  </main>
  __ADD_PORTAL_DIALOG__
  __DELETE_PORTAL_DIALOG__
  __PORTAL_SERVICE_STATUS_DIALOG__
  __ADD_TAB_MODAL__
  __CHROME_TEMPLATES__
  __UPLOAD_STATS_TEMPLATES__
  <div class="toast-container coronatio-toast-stack" data-coronatio-toast-stack aria-live="polite" aria-atomic="false"></div>
"####;
        template
            .replace("__HEADER_BUTTONS__", &header_buttons().into_string())
            .replace("__ADMIN_PIN_DIALOG__", &render_admin_pin_dialog())
            .replace("__INFO_DIALOG__", &render_info_dialog())
            .replace("__NOTE_AND_MANAGER_DIALOGS__", &maud::html! { (render_edit_note_dialog()) (render_manager_dialogs()) }.into_string())
            .replace("__HEADLESS_DISCONNECT_PANE__", &headless_disconnect_pane())
            .replace("__PORTALS_PANE_BODY__", portals_pane_body())
            .replace("__UPLOAD_PANE_BODY__", upload_pane_body(Session::Guest))
            .replace("__ADD_PORTAL_DIALOG__", &render_add_portal_dialog()
                .replace("__PORTAL_NAME_DOT__", &maud::Render::render(&xenia_kit::explain_dot!("Name", "The title shown on this portal's tile.", Limit, "Pick something recognizable; each portal needs its own unique name.")).0)
                .replace("__PORTAL_DESCRIPTION_DOT__", &maud::Render::render(&xenia_kit::explain_dot!("Description", "A short note shown under the title on the portal tile.", Does, "Helps everyone in your household know what this tile opens.")).0)
                .replace("__PORTAL_ADDRESS_DOT__", &maud::Render::render(&xenia_kit::explain_dot!("Address", "The web address this tile opens, on your home network or on the web, like https://jellyfin.home.arpa.", Limit, "Always include http:// or https://.")).0)
                .replace("__PORTAL_KIND_DOT__", &portal_kind_dot(None, false))
                .replace("__PORTAL_KIND_CHOICE__", &portal_kind_choice())
                .replace("__PORTAL_MORE_OPTIONS__", &portal_more_options()))
            .replace("__DELETE_PORTAL_DIALOG__", &render_delete_portal_dialog())
            .replace("__PORTAL_SERVICE_STATUS_DIALOG__", &render_portal_service_status_dialog())
            .replace("__ADD_TAB_MODAL__", &add_tab_modal())
            .replace("__CHROME_TEMPLATES__", &chrome_templates().into_string())
            .replace("__UPLOAD_STATS_TEMPLATES__", &upload_stats_client_templates())
    })
}

fn stats_pane_body(elements: &str) -> String {
    format!(r#"        <div class="stats-tablet" data-stats-viewport data-identity-standard="one-to-one">
          {elements}
        </div>
"#)
}

fn portals_pane_body() -> &'static str {
    static PORTALS: OnceLock<String> = OnceLock::new();
    PORTALS.get_or_init(|| {
        let skeleton = xenia_kit::ux::Skeleton::new("portals", "1").expect("valid portals skeleton")
            .with_label("Loading portal entries")
            .with_children(vec![xenia_kit::ux::SkeletonChild::Line(xenia_kit::ux::SkeletonLine::Full)]);
        let loading = maud::html! { (skeleton) }.into_string();
        format!(r#"        <div class="portals-tablet" data-portals-viewport data-identity-standard="one-to-one">
          <div class="portals-grid" data-portals-grid data-portals-source="/api/portals/elements" data-portals-fragment="/api/portals/elements">
            {loading}
          </div>
        </div>
"#)
    })
}

fn upload_pane_body(session: Session) -> &'static str {
    static GUEST: OnceLock<String> = OnceLock::new();
    static ADMIN: OnceLock<String> = OnceLock::new();
    match session {
        Session::Guest => GUEST.get_or_init(|| build_upload_pane_body(Session::Guest)),
        Session::Admin => ADMIN.get_or_init(|| build_upload_pane_body(Session::Admin)),
    }
}

fn build_upload_pane_body(session: Session) -> String {
    use maud::Render;
    use xenia_kit::fragment::DataSeat;
    use xenia_kit::ux::{Button, ButtonTone, Hx, LoadingSpinner, Size};
    let upload_submit = Button {
        tone: Some(ButtonTone::Primary),
        size: Some(Size::Medium),
        button_type: true,
        disabled: true,
        seats: vec![DataSeat::new("data-upload-submit", None).expect("valid Upload submit seat")],
        ..Button::new("Upload Selected Files")
    }
    .render()
    .into_string();
    let upload_file = xenia_kit::ux::FileInput {
        label: "Files".into(), button: "Choose Files".into(), display: "No files selected".into(),
        input_label: "Upload files".into(), display_label: "Selected files".into(), multiple: true,
        input_seats: shell_dialog_seats(&["data-upload-file"]),
        button_seats: shell_dialog_seats(&["data-upload-file-button"]),
        display_seats: shell_dialog_seats(&["data-upload-file-display"]),
        ..Default::default()
    }.render().into_string();
    let upload_directory_spinner = LoadingSpinner {
        size: Size::Large,
        label: Some("Loading directory tree".into()),
        inline: true,
        hidden: false,
        hx: Hx::default(),
        seats: vec![],
    }.render().into_string();
    let readout = if session == Session::Admin {
        r#"<pre class="readout admin-quarry-note" id="upload-readout" data-upload-receipt-readout data-admin-only="true" hidden>Upload Caduceus receipts are diagnostic evidence, not the visible progress UI.</pre>"#
    } else {
        ""
    };
    // The dialogs remain resident in both roles: the upload PIN is also a guest prompt.
    r####"        <div class="upload-tablet" data-upload-viewport data-identity-standard="one-to-one">
          <div class="upload-progress-list" data-upload-progress-list hidden></div>
          <div class="upload-controls">
            <div class="directory-browser" data-upload-regular="directory-browser" data-directory-browser>
              <div class="directory-browser-header">
                __UPLOAD_TOOLBAR_BUTTONS__
              </div>
              <div class="directory-breadcrumb-container">
                <div class="breadcrumb-navigation" data-upload-breadcrumbs><button type="button" class="breadcrumb-item current" data-upload-breadcrumb-path="/mnt/nas" aria-current="page">nas</button></div>
              </div>
              <div class="directory-loading-initial" data-upload-directory-loading hidden>__UPLOAD_DIRECTORY_LOADING_SPINNER__</div>
              <div class="directory-tree-container" data-upload-tree data-scaffold-slot="upload-tree" data-scaffold-placeholder="directory entries" role="tree">__UPLOAD_TREE_FRAGMENT__</div>
            </div>
            <div class="file-upload-section" data-upload-regular="file-ingress" data-upload-file-section>
              __UPLOAD_FILE_INPUT__
              __UPLOAD_SUBMIT_BUTTON__
            </div>
          </div>
          __UPLOAD_HISTORY_DIALOG__
          __UPLOAD_BLACKLIST_DIALOG__
          __UPLOAD_PIN_DIALOG__
          __UPLOAD_ADMIN_READOUT__
        </div>
"####
        .replace("__UPLOAD_TOOLBAR_BUTTONS__", &upload_toolbar_buttons(session).into_string())
        .replace("__UPLOAD_DIRECTORY_LOADING_SPINNER__", &upload_directory_spinner)
        .replace("__UPLOAD_TREE_FRAGMENT__", render_upload_tree_placeholder())
        .replace("__UPLOAD_FILE_INPUT__", &upload_file)
        .replace("__UPLOAD_SUBMIT_BUTTON__", &upload_submit)
        .replace("__UPLOAD_HISTORY_DIALOG__", &render_upload_history_dialog())
        .replace("__UPLOAD_BLACKLIST_DIALOG__", &render_upload_blacklist_dialog())
        .replace("__UPLOAD_PIN_DIALOG__", &render_upload_pin_dialog())
        .replace("__UPLOAD_ADMIN_READOUT__", readout)
}

fn backblaze_pane_body() -> &'static str {
    static BACKBLAZE: OnceLock<String> = OnceLock::new();
    BACKBLAZE.get_or_init(|| {
        use maud::Render;
        use xenia_kit::{fragment::DataSeat, ux::{Button, ButtonTone, Size}};
        let backups_button = |label: &str, seat: DataSeat| {
            Button {
                tone: Some(ButtonTone::Secondary),
                size: Some(Size::Small),
                button_type: true,
                seats: vec![seat],
                ..Button::new(label)
            }
            .render()
            .into_string()
        };
        let schedule_seat = DataSeat::new("data-backups-open", Some("schedule".into()))
            .expect(r#"valid data-backups-open="schedule" seat"#);
        let ledger_seat = DataSeat::new("data-backups-open", Some("ledger".into()))
            .expect(r#"valid data-backups-open="ledger" seat"#);
        let pair_picker_seat = DataSeat::new("data-pair-open-picker", None)
            .expect("valid Backups pair picker seat");
        let add_offsite_seat = DataSeat::new("data-backups-open", Some("add".into()))
            .expect(r#"valid data-backups-open="add" seat"#);
        let backups_change_times = backups_button("Change times", schedule_seat.clone());
        let backups_ledger = backups_button("≡ Ledger", ledger_seat);
        let backups_pair_picker = backups_button("Add a drive in another room", pair_picker_seat);
        let backups_add_offsite = backups_button("+ Add off-site copy", add_offsite_seat);
        let content = backups_pane(&backups_change_times, &backups_ledger, &backups_pair_picker, &backups_add_offsite).into_string();
        let dialogs = render_backups_dialogs();
        format!(r#"
        <article class="backblaze-tablet" data-backblaze-tablet>
          {content}
          {dialogs}
        </article>
      "#)
    })
}

fn linker_pane_body() -> &'static str {
    static LINKER: OnceLock<String> = OnceLock::new();
    LINKER.get_or_init(|| {
        use maud::Render;
        let skeleton = xenia_kit::ux::Skeleton::new("linker", "1").expect("valid Linker skeleton")
            .with_label("Loading Linker")
            .with_children(vec![xenia_kit::ux::SkeletonChild::Line(xenia_kit::ux::SkeletonLine::Full), xenia_kit::ux::SkeletonChild::Block])
            .render().into_string();
        format!(r#"
        <article class="linker-tablet" data-linker-tablet>{skeleton}</article>
      "#)
    })
}

fn upload_stats_client_templates() -> String {
    use xenia_kit::ux::{Button, ButtonTone, Hx, Size};
    maud::html! {
        template data-upload-retry-template { (Button { tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true, ..Button::new("Retry") }) }
        template data-upload-breadcrumb-template { (Button { tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true, ..Button::new("") }) }
        template data-stats-history-retry-template { (Button { tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true, seats: shell_dialog_seats(&["data-stats-history-retry"]), ..Button::new("Retry history") }) }
        template data-upload-default-badge-template { (xenia_kit::ux::Badge { text: "Default".into(), tone: Some(xenia_kit::ux::Tone::Info), size: Some(Size::Small), pill: true, outline: true, ..Default::default() }) }
        template data-stats-process-bar-template { (xenia_kit::ux::ProgressBar { kind: xenia_kit::ux::ProgressKind::Process, label: "".into(), right: Some("".into()), aria_label: "Process CPU".into(), value: Some(0), fill_text: None, styled_labels: true, default_fill: false, hx: Hx::default(), seats: vec![] }) }
        template data-stats-process-empty-template { (xenia_kit::composite::EmptyState { title: "No process data available".into(), ..Default::default() }) }
    }.into_string()
}

fn render_info_dialog() -> String {
    use maud::Render;
    use xenia_kit::fragment::DataSeat;
    use xenia_kit::ux::{Button, ButtonTone, Dialog, DialogId, DialogSeats, DialogSize, Size};
    let info_row = Button {
        tone: Some(ButtonTone::Primary), size: Some(Size::Medium), button_type: true, disabled: true,
        seats: vec![DataSeat::new("data-info-modal-save", None).expect("valid save seat")],
        ..Button::new("Save now / retry")
    }.render().into_string().replace("data-info-modal-save", "data-info-modal-save hidden");
    let info_seat = |name: &str| vec![DataSeat::new(name, None).expect("valid info dialog seat")];
    let mut info_dialog = Dialog::new(
        DialogId::new("info-modal-dialog").expect("valid info dialog id"),
        "Status",
        DialogSize::Medium,
        maud::html! {
            div id="info-modal-body" data-info-modal-body {}
        },
    )
    .with_seats(DialogSeats {
        dialog: info_seat("data-info-modal-backdrop"),
        title: info_seat("data-info-modal-title"),
        close: info_seat("data-info-modal-close"),
        ..DialogSeats::default()
    });
    info_dialog.actions = Some(maud::PreEscaped(info_row));
    info_dialog.render().into_string()
}

fn shell_document_2_js() -> &'static str {
    r####"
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
        const headers = new Headers(init.headers || (input instanceof Request ? input.headers : {}));
        headers.set('X-Caduceus-Document', coronatioAttendanceRuntime.documentIncarnation);
        if (coronatioAttendanceRuntime.currentAttendance) headers.set('X-Caduceus-Attendance', coronatioAttendanceRuntime.currentAttendance);
        const sentAttendance = headers.get('X-Caduceus-Attendance');
        const pathname = new URL(input instanceof Request ? input.url : input, location.href).pathname;
        return nativeFetch(input, { ...init, headers, credentials: 'same-origin' }).then(response => {
          if (sentAttendance && response.status === 401 && pathname !== '/api/v1/attendance/open' && pathname !== '/api/v1/attendance/change-pin') {
            coronatioAttendanceRuntime.onExpiredAttendance?.(sentAttendance);
          }
          return response;
        });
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
    if (!coronatioAttendanceRuntime.htmxExpiryRequests) {
      coronatioAttendanceRuntime.htmxExpiryRequests = new WeakMap();
      document.addEventListener('htmx:beforeOnLoad', event => {
        const xhr = event.detail?.xhr;
        if (Number(xhr?.status || 0) !== 401 || !String(xhr.getResponseHeader('HX-Trigger') || '').includes('coronatio:attendance-expired')) return;
        const record = { token: event.detail?.requestConfig?.headers?.['X-Caduceus-Attendance'] || null };
        coronatioAttendanceRuntime.htmxExpiryRequests.set(event.target, record);
        queueMicrotask(() => {
          if (coronatioAttendanceRuntime.htmxExpiryRequests.get(event.target) === record) coronatioAttendanceRuntime.htmxExpiryRequests.delete(event.target);
        });
      });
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
      const existing = card.querySelector('[data-admin-toggle-card]');
      if (!(existing instanceof HTMLElement)) return false;
      // Clone the kit-rendered pill so even transport failures keep its builder-owned markup.
      const status = existing.cloneNode(true);
      status.dataset.adminToggleCard = id || 'service';
      status.dataset.serviceCardFaultKind = String(kind || 'service-card-unavailable');
      status.dataset.realState = 'Unavailable';
      delete status.dataset.realStateSource;
      status.querySelector('[data-admin-toggle-spinner]')?.remove();
      const control = status.querySelector('.ui-toggle');
      if (control instanceof HTMLElement) control.hidden = false;
      const input = status.querySelector('input[type="checkbox"]');
      if (input instanceof HTMLInputElement) {
        input.checked = false;
        input.disabled = true;
        input.setAttribute('aria-label', `${status.querySelector('.ui-informed-boolean__label')?.textContent || 'Service'} — state unavailable`);
        ['hx-post', 'hx-target', 'hx-swap', 'hx-disabled-elt', 'data-state-source'].forEach(name => input.removeAttribute(name));
      }
      const label = document.createElement('span');
      label.className = 'admin-service-unavailable';
      label.textContent = 'Unavailable';
      // The native read owner owns its retry node; keep it across fault projection.
      const readStatus = card.querySelector('[data-native-read-status]');
      card.replaceChildren(status, label, ...(readStatus ? [readStatus] : []));
      card.removeAttribute('aria-busy');
      card.dataset.serviceCardFaultKind = String(kind || 'service-card-unavailable');
      return true;
    }
    function presentHtmxFault(kind, event) {
      if (serviceCardFromHtmxEvent(event)) {
        // Other listeners still need the original input for mutation feedback.
        queueMicrotask(() => presentServiceCardFault(kind, event));
      } else {
        presentCartridgeFault(kind, event);
      }
    }
    document.body.addEventListener('htmx:timeout', event => presentHtmxFault('timeout', event));
    document.body.addEventListener('htmx:responseError', event => presentHtmxFault(faultKindFromResponse(event, 'upstream-error'), event));
    document.body.addEventListener('htmx:sendError', event => presentHtmxFault('proxy-unreachable', event));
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
    const currentPinInput = document.querySelector('[data-pin-current]');
    const changeCurrentPinInput = document.querySelector('[data-pin-change-current]');
    const newPinInput = document.querySelector('[data-pin-new]');
    const confirmPinInput = document.querySelector('[data-pin-confirm]');
    const internetIndicator = document.querySelector('[data-internet-status-indicator]');
    const internetState = { status: 'loading', publicIp: undefined, speedTestResults: null, speedTestError: null, isSpeedTesting: false };
    let modalMode = 'enter';
"####
}

fn render_edit_note_dialog() -> maud::Markup {
    use maud::{html, Render};
    use xenia_kit::ux::{ActionRow, Button, ButtonTone, Dialog, DialogId, DialogSeats, DialogSize, Size, Textarea};

    Dialog::new(DialogId::new("edit-note-modal").expect("valid note dialog id"), "Edit Note", DialogSize::Small, html! {
        (Textarea {
            label: Some("Device note".into()), rows: Some(4), size: Some(Size::Medium),
            seats: shell_dialog_seats(&["data-note-textarea"]), ..Textarea::default()
        })
        p class="error-message" data-note-error role="alert" hidden {}
    })
    .with_seats(DialogSeats { title: shell_dialog_seats(&["data-note-modal-title"]), ..DialogSeats::default() })
    .with_action_row(ActionRow::new(
        Button { tone: Some(ButtonTone::Secondary), size: Some(Size::Medium), ..Button::dismiss("Cancel") },
        Button { button_type: true, size: Some(Size::Medium), seats: shell_dialog_seats(&["data-note-confirm"]), ..Button::new("Save") },
    ))
    .render()
}

fn render_manager_dialogs() -> maud::Markup {
    use maud::{html, Markup};
    use xenia_kit::fragment::DataSeat;
    use xenia_kit::composite::BubbleCard;
    use xenia_kit::ux::{ActionRow, Button, ButtonTone, Checkbox, Dialog, DialogId, DialogSeats, DialogSize, Input, Select, SelectOption, Size};

    let manager = |kind: &str, title: &str, size, body: Markup, action: &str| {
        let button_size = if matches!(kind, "create-key" | "update-key" | "admin-password") { Size::Medium } else { Size::Small };
        let dialog = Dialog::new(DialogId::new(format!("manager-{kind}-dialog")).expect("valid manager dialog id"), title, size, html! {
            div data-manager-content { (body) }
            p class="manager-route-state" data-manager-route-state aria-live="polite" {}
        })
        .with_seats(DialogSeats {
            dialog: vec![DataSeat::new("data-manager-modal", Some(kind.into())).expect("valid manager seat")],
            close: shell_dialog_seats(&["data-manager-close"]), ..DialogSeats::default()
        })
        .with_action_row(ActionRow::new(
            Button { tone: Some(ButtonTone::Secondary), size: Some(button_size), seats: shell_dialog_seats(&["data-manager-close", "data-manager-cancel"]), ..Button::dismiss("Cancel") },
            Button { button_type: true, size: Some(button_size), disabled: true, seats: shell_dialog_seats(&["data-manager-confirm"]), ..Button::new(action) },
        ));
        html! { template data-manager-dialog-template=(kind) { (dialog) } }
    };
    let password = |label: &str, seat: &str, autocomplete: &str, placeholder: Option<&str>| Input {
        label: Some(label.into()), kind: Some("password".into()), size: Some(Size::Medium),
        autocomplete: Some(autocomplete.into()), placeholder: placeholder.map(str::to_owned),
        seats: shell_dialog_seats(&[seat]), ..Input::default()
    };
    let select = |label: &str, seat: &str, choices: &[(&str, &str)], selected: &str| Select {
        label: label.into(), seats: shell_dialog_seats(&[seat]),
        choices: choices.iter().map(|&(value, label)| SelectOption {
            value: value.into(), label: label.into(), selected: value == selected, ..SelectOption::default()
        }).collect(),
        ..Select::default()
    };
    let keep = Checkbox { label: "Keep my old password on this drive too".into(), seats: shell_dialog_seats(&["data-foreign-keep"]), ..Checkbox::default() };
    html! {
        (manager("create-key", "Set New Encryption Key", DialogSize::Medium, html! {
            div data-keyman-fields {
                p data-keyman-create-intro hidden {}
                div {
                    (select("Target Device:", "data-manager-target", &[("external", "External Device(s)"), ("vault", "System Vault"), ("both", "Both")], "both"))
                    p data-keyman-target-line hidden {}
                }
                p data-keyman-slots aria-live="polite" hidden {}
                div {
                    (select("Key Operation:", "data-manager-strategy", &[("replace_primary", "Replace sticker password"), ("safe_rotation", "Keep old password working too (recommended)"), ("flexible_addition", "Add another password")], "safe_rotation"))
                    p data-keyman-strategy-line hidden {}
                    section class="warning-section" data-keyman-replace-inline hidden {
                        (BubbleCard { title: "WARNING".into(), body: html! { div data-keyman-replace-lines {} }, ..BubbleCard::default() })
                    }
                }
                div data-keyman-current-vault hidden { (password("Current Vault Password:", "data-manager-old-vault-password", "current-password", Some("Enter current vault password"))) }
                div data-keyman-current-devices hidden {}
                div {
                    (password("New Password:", "data-manager-password", "new-password", None))
                    p data-keyman-password-line hidden {}
                }
                (password("Confirm Password:", "data-manager-confirm-password", "new-password", None))
                p data-keyman-match aria-live="polite" hidden {}
            }
            section data-keyman-approval hidden {
                p data-keyman-approval-target {}
                p data-keyman-permanent {}
                div data-keyman-replace-warning-wrap hidden {
                    (BubbleCard { title: "WARNING".into(), body: html! { p class="warning-section" data-keyman-replace-warning hidden {} }, ..BubbleCard::default() })
                }
                div data-keyman-replace-ack-wrap hidden {
                    (Checkbox { label: "I understand the device sticker password will no longer unlock the selected target(s) and this cannot be undone.".into(), seats: shell_dialog_seats(&["data-keyman-replace-ack"]), ..Checkbox::default() })
                }
            }
        }, "Set New Key"))
        template data-keyman-current-device-template {
            label {
                span data-keyman-current-device-label {}
                (Input {
                    kind: Some("password".into()), size: Some(Size::Medium), autocomplete: Some("current-password".into()),
                    placeholder: Some("Enter current device password".into()),
                    seats: shell_dialog_seats(&["data-manager-old-device-password"]), ..Input::default()
                })
            }
        }
        (manager("update-key", "Sync Vault Key to Drive", DialogSize::Medium, html! {
            div data-keyman-fields {
                p data-keyman-update-intro hidden {}
                (select("Select Device to Update:", "data-manager-device", &[("", "Select a device")], ""))
                p data-keyman-devices aria-live="polite" hidden {}
                div data-keyman-device-password hidden { (password("Current Device Password:", "data-manager-current-password", "current-password", Some("Enter current device password"))) }
                p data-keyman-slots aria-live="polite" hidden {}
                div {
                    (select("Key Management Strategy:", "data-manager-strategy", &[("replace_primary", "Replace sticker password"), ("safe_rotation", "Keep old password working too (recommended)"), ("flexible_addition", "Add another password")], "safe_rotation"))
                    p data-keyman-strategy-line hidden {}
                }
            }
        }, "Sync Key to Drive"))
        (manager("admin-password", "Update Admin Password", DialogSize::Medium, html! {
            div data-keyman-fields {
                section class="warning-section" { @for _ in 0..4 { p data-keyman-admin-warning hidden {} } }
                (password("Current Admin Password:", "data-manager-old-password", "current-password", None))
                (password("New Admin Password:", "data-manager-new-password", "new-password", None))
                (password("Confirm New Password:", "data-manager-confirm-password", "new-password", None))
                p data-keyman-match aria-live="polite" hidden {}
            }
        }, "Update Password"))
        template data-manager-dialog-template="key-guide" {
            (Dialog {
                actions: Some(html! { (Button { tone: Some(ButtonTone::Secondary), size: Some(Size::Small), seats: shell_dialog_seats(&["data-manager-close"]), ..Button::dismiss("Close") }) }),
                ..Dialog::new(DialogId::new("manager-key-guide-dialog").expect("valid manager dialog id"), "Key Management Guide", DialogSize::Medium, html! {
                    div data-manager-content { (render_key_manager_guide()) }
                    p class="manager-route-state" data-manager-route-state aria-live="polite" {}
                }).with_seats(DialogSeats { dialog: vec![DataSeat::new("data-manager-modal", Some("key-guide".into())).expect("valid manager seat")], close: shell_dialog_seats(&["data-manager-close"]), ..DialogSeats::default() })
            })
        }
        (manager("nas-setup", "Make this my NAS", DialogSize::Medium, html! {
            (xenia_kit::composite::DangerCallout {
                title: "ALL DATA WILL BE PERMANENTLY LOST".into(),
                body: "Formatting erases EVERYTHING on this drive and cannot be undone. Back up anything you want to keep before continuing.".into(),
                ..Default::default()
            })
            p { "This will erase all data on " code data-nas-setup-device {} span data-nas-setup-filesystem {} " and prepare it as the " span data-nas-setup-role {} " NAS." }
            p { "Type the displayed device name exactly to confirm erasure." }
            (Input {
                label: Some("Confirm device name".into()), kind: Some("text".into()), size: Some(Size::Medium),
                autocomplete: Some("off".into()), seats: shell_dialog_seats(&["data-nas-setup-confirmation"]), ..Input::default()
            })
            (password("Admin Mode PIN", "data-nas-setup-pin", "off", None))
            p data-nas-setup-state aria-live="polite" { "Waiting for exact confirmation and PIN." }
        }, "Erase and set up NAS"))
        (manager("nas-foreign-unlock", "Unlock this drive", DialogSize::Medium, html! {
            (password("Old password", "data-foreign-password", "off", None))
            (keep)
            (select("Use it as", "data-foreign-role", &[("", "Choose a role"), ("primary", "This HomeServer's NAS"), ("backup", "A backup drive")], ""))
            ol data-foreign-steps {}
        }, "Unlock"))
        (manager("nas-forge-restore", "Restore my Forgejo", DialogSize::Small, html! {
            p { "This replaces this HomeServer's Git server with the copy saved on this drive. If your Git server already holds your own repositories, nothing is replaced." }
            (password("Admin Mode PIN", "data-restore-pin", "off", None))
        }, "Restore"))
    }
}

fn render_key_manager_guide() -> maud::Markup {
    use maud::html;
    use xenia_kit::ux::{Card, CardBody, CardState};
    html! { div class="key-guide-stack" {
        (Card {
            state: Some(CardState::Active),
            header: Some("🛡 Keep old password working too (recommended)".into()),
            body: CardBody::Markup(html! {
                p { "When you set a new encryption password with the recommended choice, the new password is added and the sticker password keeps working for the selected vault or drives." }
            }),
            ..Card::default()
        })
        (Card {
            header: Some("ⓘ What each choice does".into()),
            body: CardBody::Markup(html! {
                div class="key-guide-op" {
                    p { strong { "Set New Encryption Key" } }
                    p { "Changes the password for the system vault, selected drives, or both. Choose " strong { "Keep old password working too (recommended)" } " to add your new password without removing the sticker password." }
                    p { "Add another password keeps the sticker password working and adds one more way to open the selected targets. A drive with no room for another password is left unchanged." }
                    p { "Replace sticker password makes the new password replace the sticker password on selected targets. Other saved unlock passwords on those targets are removed too." }
                }
                div class="key-guide-op" {
                    p { strong { "Update Admin Password" } }
                    p { "Changes the password used to sign in as the HomeServer administrator and the password used for shared folders. It does not change the passwords that unlock the vault or drives." }
                }
                div class="key-guide-op" {
                    p { strong { "Sync Vault Key to Drive" } }
                    p { "Copies the current vault password to an encrypted drive you select. Use it for a drive that was disconnected when you changed the vault password, or that you added later." }
                }
            }),
            ..Card::default()
        })
        (Card {
            state: Some(CardState::Error),
            header: Some("⚠ Before changing a drive password".into()),
            body: CardBody::Markup(html! {
                div class="warning-section" {
                    p { "If you replace the sticker password, it will no longer open the selected vault or drives. Check that the new password works before relying on it, and keep it somewhere safe. The recommended choice keeps the sticker password working too." }
                }
            }),
            ..Card::default()
        })
    } }
}

fn render_backups_dialogs() -> String {
    use maud::{html, Render};
    use xenia_kit::fragment::DataSeat;
    use xenia_kit::ux::{ActionRow, Badge, Button, ButtonTone, Checkbox, Dialog, DialogId, DialogSeats, DialogSize, Form, Input, Select, SelectOption, Size, Table};
    use xenia_kit::composite::{DetailSheet, DetailSheetSeats, DriveOverviewCard, DriveOverviewCardSeats, ExplainedActionList, ExplainedActionRow, ExplainedActionRowSeats, MarkTone, StatusMark, StepItem, StepState, StepStrip, StepStripSeats};

    let dialog = |name: &str, title: &str, size, body| {
        Dialog::new(
            DialogId::new(format!("backups-{name}-dialog")).expect("valid backup dialog id"),
            title,
            size,
            body,
        )
        .with_seats(DialogSeats {
            dialog: vec![DataSeat::new("data-backups-modal", Some(name.into())).expect("valid backup seat")],
            close: shell_dialog_seats(&["data-backups-close"]),
            ..DialogSeats::default()
        })
    };
    let dismiss = |label: &str, seat: &str| Button {
        tone: Some(ButtonTone::Secondary),
        size: Some(Size::Medium),
        seats: shell_dialog_seats(&[seat]),
        ..Button::dismiss(label)
    };
    let actions = |cancel_seat: &str, submit_seat: &str, label: &str| {
        ActionRow::new(dismiss("Cancel", cancel_seat), Button {
            tone: Some(ButtonTone::Primary),
            size: Some(Size::Medium),
            button_type: true,
            seats: shell_dialog_seats(&[submit_seat]),
            ..Button::new(label)
        })
    };
    let button = |label: &str, seat: &str| Button {
        tone: Some(ButtonTone::Secondary),
        size: Some(Size::Small),
        button_type: true,
        seats: shell_dialog_seats(&[seat]),
        ..Button::new(label)
    };
    let input = |label: &str, seat: &str| Input {
        label: Some(label.into()),
        seats: shell_dialog_seats(&[seat]),
        ..Input::default()
    };
    let select = |label: &str, seat: &str, choices: &[(&str, &str)]| Select {
        label: label.into(),
        choices: choices.iter().map(|&(value, label)| SelectOption {
            value: value.into(), label: label.into(), ..SelectOption::default()
        }).collect(),
        seats: shell_dialog_seats(&[seat]),
        ..Select::default()
    };

    let pair_ask = dialog("pair-ask", "Add a drive in another room", DialogSize::Medium, html! {
        (StepStrip { items: [("pick", 1, "Pick drive"), ("pin", 2, "Box PIN"), ("wait", 3, "Waiting for Yes"), ("done", 4, "In the pool")].into_iter().enumerate().map(|(index, (id, number, label))| StepItem { id, number, label: label.into(), state: if index == 0 { StepState::Active } else { StepState::Pending } }).collect(), seats: StepStripSeats { root: Some("data-pair-steps") } })
        div data-pair-picker-step {
            p { "A second copy on a drive in another room helps keep your files if one room is lost. Plug a drive into the other device, then choose it below." }
            (button("Refresh", "data-pair-refresh-picker"))
            div data-pair-candidates aria-live="polite" { "Checking for other devices…" }
        }
        div data-pair-pin-step hidden {
            p data-pair-ask-drive {}
            (Form { seats: shell_dialog_seats(&["data-pair-pin-form"]), body: html! {
                label {
                    span data-pair-ask-label {} " "
                    (Input { kind: Some("password".into()), autocomplete: Some("off".into()), seats: shell_dialog_seats(&["data-pair-ask-pin"]), ..Input::default() })
                }
                (ActionRow::new(
                    Button { tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true, seats: shell_dialog_seats(&["data-pair-ask-back"]), ..Button::new("Back") },
                    Button { tone: Some(ButtonTone::Primary), size: Some(Size::Small), seats: shell_dialog_seats(&["data-pair-ask-submit"]), ..Button::new("Ask") },
                ))
            }, ..Form::default() })
        }
        div data-pair-wait-step hidden {
            p data-pair-wait-message {}
            (button("Cancel ask", "data-pair-cancel-ask"))
        }
        div data-pair-done-step hidden {
            p data-pair-done-message {}
            (button("Copy now", "data-pair-done-copy"))
            (dismiss("Done", "data-backups-close"))
        }
        p data-backup-local-result role="status" {}
    });
    let explained = |title: &str, description: &str, label: &str, button_seat: &str, row_seat: &str, description_seat: &str, hidden: bool, confirm| ExplainedActionRow {
        title: title.into(), description: description.into(), control: Some(button(label, button_seat).render()), hidden, confirm,
        seats: ExplainedActionRowSeats { row: shell_dialog_seats(&[row_seat]), description: shell_dialog_seats(&[description_seat]), ..Default::default() }, ..Default::default()
    };
    let pair_manage = dialog("pair-manage", "Drive details", DialogSize::Medium, html! {
        (DetailSheet {
            name: "Backup drive".into(), seats: DetailSheetSeats { name: shell_dialog_seats(&["data-pair-manage-name"]), ..Default::default() },
            location: Some(Badge { pill: true, outline: true, seats: shell_dialog_seats(&["data-pair-manage-location"]), ..Badge::new("") }.render()),
            overview: Some(DriveOverviewCard { health: Some(StatusMark::new(MarkTone::Idle, "Not checked yet")), seats: DriveOverviewCardSeats {
                health: shell_dialog_seats(&["data-pair-manage-health"]), meta: shell_dialog_seats(&["data-pair-manage-meta"]),
                meter: shell_dialog_seats(&["data-pair-manage-meter"]), space: shell_dialog_seats(&["data-pair-manage-space"]), ..Default::default()
            }, ..Default::default() }),
            action_list: Some(ExplainedActionList { heading: Some("What you can do".into()), rows: vec![
                explained("Send a fresh copy now", "Copies new and changed files to this drive right now instead of waiting for the next schedule.", "Copy now", "data-pair-manage-copy", "data-pair-copy-row", "data-pair-copy-description", true, None),
                explained("Unplug without losing files", "Finishes saving so you can safely unplug the USB cable without corrupting files.", "Eject safely", "data-pair-manage-eject", "data-pair-eject-row", "data-pair-eject-description", true, Some(html! { div data-pair-eject-confirm-row data-pair-eject-confirm-wrap hidden { p { "Eject this drive safely? Copies to this box will pause while it is unplugged." } (ActionRow::new(button("Cancel", "data-pair-eject-cancel"), button("Eject safely", "data-pair-eject-confirm"))) } })),
                explained("Stop syncing to this box", "Files already on that drive stay untouched.", "Remove from sync list…", "data-pair-manage-remove", "data-pair-remove-row", "data-pair-remove-description", false, Some(html! { div data-pair-remove-confirm-row data-pair-remove-confirm-wrap hidden { p { "Remove this box from the backup list? Files already on its drive stay untouched." } (ActionRow::new(
                    button("Cancel", "data-pair-manage-remove-cancel"),
                    Button { tone: Some(ButtonTone::Danger), size: Some(Size::Small), button_type: true, seats: shell_dialog_seats(&["data-pair-manage-remove-confirm"]), ..Button::new("Remove from sync list") },
                )) } })),
            ], ..Default::default() }), ..Default::default()
        })
        p data-backup-local-result role="status" {}
    });
    let pair_remove = dialog("pair-remove", "Remove backup box", DialogSize::Small, html! {
        p data-pair-remove-question {}
    }).with_action_row(actions("data-backups-close", "data-pair-remove-submit", "Remove"));
    let add = dialog("add", "Backblaze B2 — Recommended", DialogSize::Medium, html! {
        p data-add-description { "Encrypted cloud storage for a copy away from home." }
        a href="https://www.backblaze.com/sign-up/cloud-storage" target="_blank" rel="noopener noreferrer" { "Create a Backblaze account" }
        (input("Bucket", "data-add-bucket"))
        (Input { autocomplete: Some("off".into()), ..input("Key ID", "data-add-key") })
        (Input {
            kind: Some("password".into()), autocomplete: Some("new-password".into()),
            ..input("Application key", "data-add-secret")
        })
        p data-add-disclaimer { "HomeServer is not affiliated with Backblaze. Backblaze and B2 are trademarks of Backblaze, Inc." }
    }).with_action_row(actions("data-backups-close", "data-add-submit", "Add"));
    let bucket_remove = dialog("bucket-remove", "Disconnect cloud backup", DialogSize::Small, html! {
        p data-bucket-remove-question {}
        p { "Your HomeServer will stop sending new backups here. Any files already saved in your Backblaze account will stay right where they are unless you delete them on Backblaze." }
    }).with_action_row(ActionRow::new(
        dismiss("Cancel", "data-backups-close"),
        Button { tone: Some(ButtonTone::Danger), size: Some(Size::Medium), button_type: true, seats: shell_dialog_seats(&["data-bucket-remove-submit"]), ..Button::new("Disconnect") },
    ));
    let skip = dialog("skip", "Skip Git projects in cloud backups", DialogSize::Medium, html! {
        p { "By default, every code project on your HomeServer is backed up to the cloud. Add any projects you don't need to pay to store twice — for example, public mirrors you can easily re-download later." }
        div class="backup-note" {
            strong { "How to enter a name" }
            p { "Look at the project's address on your HomeServer:" }
            code { "git.home.arpa/owner/project" }
            p { "owner = skips every project under that account" br; "owner/project = skips just that one project" }
            p { "Use letters, numbers, -, _, or . (capitalization doesn't matter)." }
        }
        div class="ui-inline-add-row" {
            (input("Project or owner name", "data-skip-input"))
            (button("Add", "data-skip-add"))
        }
        div data-skip-chips {}
        template data-skip-chip-template {
            div class="backup-skip-chip" {
                span aria-hidden="true" {}
                strong {}
                (button("Remove", "data-skip-remove"))
                small hidden {}
            }
        }
        p { "Each name is checked locally against your HomeServer when you add it." }
        p class="backup-note" { "Skipped projects won't be uploaded to Backblaze. If you ever restore from a cloud backup, those projects appear as empty placeholders so you can pull them down again." }
    }).with_action_row(actions("data-backups-close", "data-skip-save", "Save"));
    let folders = dialog("folders", "Choose folders for cloud backup", DialogSize::Medium, html! {
        p { "Everything on your HomeServer is already backed up locally. Use cloud backup for the things you couldn't replace: family photos, documents, and personal records. Pick which folders to include below." }
        p { "HomeServer storage (" span data-folder-path { "/mnt/nas" } ")" }
        (button("Back", "data-folder-up"))
        div data-folder-list {}
        template data-folder-row-template {
            div class="backup-folder-row ui-setting-row ui-setting-row--ruled ui-setting-row--inline" {
                (Checkbox::default())
                (button("Pick inside", "data-folder-enter"))
            }
        }
        p data-folder-selected { "Selected: 0 folders" }
        p class="backup-note" { "The first backup uploads everything you select; after that, only new or changed files are sent. Backblaze charges based on how much data you store." }
    }).with_action_row(actions("data-backups-close", "data-folder-save", "Save"));
    let schedule = dialog("schedule", "Backup schedule", DialogSize::Medium, html! {
        p { "Your HomeServer runs all of your backups on one schedule, one step at a time, so they never get in each other's way." }
        div class="backup-note" data-schedule-paused hidden {
            "Automatic backups are paused because a drive was swapped. Double-check your drives first so nothing copies in the wrong direction, then switch backups back on. "
            (Checkbox { label: "On".into(), seats: shell_dialog_seats(&["data-schedule-on"]), ..Checkbox::default() })
        }
        (select("How often", "data-schedule-frequency", &[
            ("", "Choose…"), ("daily", "Every day"), ("weekly", "Once a week"), ("manual", "Only when I press Sync"),
        ]))
        (Input { kind: Some("time".into()), value: Some("02:00".into()), ..input("Time", "data-schedule-time") })
        div data-schedule-day-wrap {
            (select("Day", "data-schedule-day", &[
                ("Mon", "Monday"), ("Tue", "Tuesday"), ("Wed", "Wednesday"), ("Thu", "Thursday"),
                ("Fri", "Friday"), ("Sat", "Saturday"), ("Sun", "Sunday"),
            ]))
        }
        div data-schedule-order {}
        p class="backup-note" { "If your HomeServer is powered off during a scheduled backup, it will run one catch-up backup as soon as it comes back online." }
    }).with_action_row(actions("data-backups-close", "data-schedule-save", "Save"));
    let mut ledger = dialog("ledger", "Backup history", DialogSize::Large, html! {
        p { "A log of your recent backups, newest first. This history is stored on your HomeServer, so checking it is always free." }
        (select("Filter", "data-ledger-filter", &[
            ("all", "All"), ("drives", "Backup drives"), ("offsite", "Off-site"), ("problems", "Problems only"),
        ]))
        (Table {
            headers: ["When", "What", "Result", "Took"].map(str::to_owned).to_vec(),
            rows: Vec::new(),
            ruled: true,
            stack_grid: true,
            scroll_y: true,
            region_label: Some("Backup history".into()),
            unsortable_columns: vec![0, 1, 2, 3],
            tbody_seats: vec![DataSeat::new("data-ledger-rows", None).expect("valid ledger rows seat")],
            ..Table::default()
        })
        div data-ledger-more-wrap hidden { (button("Show older", "data-ledger-more")) }
        div class="backup-note" {
            strong { "Checking your Backblaze cloud copies may incur a small fee" }
            p { "Backblaze charges a tiny API fee whenever you ask it to list your stored backups. Your HomeServer never does this automatically; it only checks when you click below and confirm. Everything else on this screen is read locally and costs nothing." }
            (select("Cloud backup", "data-snapshot-bucket", &[]))
            p { "Choose a cloud backup to see which restore points are saved in Backblaze." }
            (button("Check cloud restore points…", "data-snapshots-ask"))
            div data-snapshots-result {}
        }
    });
    ledger.actions = Some(dismiss("Close", "data-backups-close").render());
    let confirm = dialog("confirm", "Check Backblaze now?", DialogSize::Small, html! {
        p { "This sends a request to your Backblaze account to list your saved restore points, which may incur a small Backblaze API charge. Continue?" }
    }).with_action_row(actions("data-snapshots-cancel", "data-snapshots-yes", "Yes, check Backblaze"));

    html! { (pair_ask) (pair_manage) (pair_remove) (add) (bucket_remove) (skip) (folders) (schedule) (ledger) (confirm) }.into_string()
}

fn shell_dialog_seats(names: &[&str]) -> Vec<xenia_kit::fragment::DataSeat> {
    names.iter().map(|name| xenia_kit::fragment::DataSeat::new(*name, None).expect("valid shell dialog seat")).collect()
}

fn render_shell_dialog(
    id: &str, title: &str, size: xenia_kit::ux::DialogSize, body: maud::Markup,
    host_seats: &[&str], close_seat: &str, close_label: &str, action: xenia_kit::ux::Button,
) -> String {
    use maud::Render;
    use xenia_kit::ux::{ActionRow, Button, ButtonTone, Dialog, DialogId, DialogSeats, Size};
    let back = Button {
        tone: Some(ButtonTone::Secondary), size: Some(Size::Medium), seats: shell_dialog_seats(&[close_seat]),
        ..Button::dismiss(close_label)
    };
    Dialog::new(DialogId::new(id).expect("valid shell dialog id"), title, size, body)
        .with_seats(DialogSeats {
            dialog: shell_dialog_seats(host_seats),
            close: shell_dialog_seats(&[close_seat]),
            ..DialogSeats::default()
        })
        .with_action_row(ActionRow::new(back, action))
        .render().into_string()
}

fn shell_dialog_pin(seat: &str, label: &str, autocomplete: &str) -> xenia_kit::ux::Input {
    xenia_kit::ux::Input {
        kind: Some("password".into()), placeholder: Some(label.into()), aria_label: Some(label.into()),
        autocomplete: Some(autocomplete.into()), seats: shell_dialog_seats(&[seat]),
        ..Default::default()
    }
}

fn render_delete_portal_dialog() -> String {
    use maud::html;
    use xenia_kit::ux::{Button, ButtonTone, DialogSize, Size};
    render_shell_dialog("delete-portal", "Delete portal", DialogSize::Small,
        html! { p data-portal-delete-name {} }, &[], "data-modal-dismiss", "Cancel",
        Button { tone: Some(ButtonTone::Danger), size: Some(Size::Medium), button_type: true,
            seats: shell_dialog_seats(&["data-portal-delete-confirm"]), ..Button::new("Delete") })
}

fn render_admin_pin_dialog() -> String {
    use maud::html;
    use xenia_kit::ux::{Button, DialogSize, Form, Input, Size};
    let username = Input {
        kind: Some("text".into()), autocomplete: Some("username".into()),
        value: Some("admin".into()), readonly: true, ..Input::default()
    };
    let enter_form = Form {
        seats: shell_dialog_seats(&["data-pin-modal-form", "data-pin-enter-form"]),
        body: html! {
            div data-dialog-form-fields {
                div hidden { (username) }
                (shell_dialog_pin("data-pin-current", "Enter PIN", "current-password"))
            }
        },
        ..Form::default()
    };
    let change_form = Form {
        seats: shell_dialog_seats(&["data-pin-change-form"]),
        body: html! {
            div data-dialog-form-fields {
                (Input { disabled: true, ..shell_dialog_pin("data-pin-change-current", "Current PIN", "current-password") })
                (Input { disabled: true, ..shell_dialog_pin("data-pin-new", "New PIN", "new-password") })
                (Input { disabled: true, ..shell_dialog_pin("data-pin-confirm", "Confirm new PIN", "new-password") })
            }
        },
        ..Form::default()
    };
    let body = html! {
        div data-pin-enter-panel { (enter_form) }
        div data-pin-change-panel hidden { (change_form) }
        div class="toast-slot" data-pin-modal-message role="status" {}
    };
    render_shell_dialog("pin-modal", "Enter Admin Mode", DialogSize::Small, body,
        &["data-pin-modal-backdrop"], "data-pin-cancel", "Cancel",
        Button { button_type: true, size: Some(Size::Medium), seats: shell_dialog_seats(&["data-pin-confirm-button"]), ..Button::new("Confirm") })
}

fn render_upload_history_dialog() -> String {
    use maud::html;
    use xenia_kit::ux::{Button, ButtonTone, DialogSize, Size};
    let body = html! {
        div tabindex="0" aria-label="Upload history entries" {
            div data-upload-history-empty hidden {
                div class="uploadHistoryModal empty" { div class="upload-history-empty-message" { "No upload history available" } }
            }
            div data-upload-history-list hidden {}
        }
    };
    render_shell_dialog("upload-history", "Upload History", DialogSize::Large, body,
        &["data-upload-history-backdrop", "data-upload-history-modal"], "data-upload-modal-close", "Close",
        Button { button_type: true, tone: Some(ButtonTone::Danger), size: Some(Size::Medium), disabled: true,
            seats: shell_dialog_seats(&["data-upload-clear-history"]), ..Button::new("Clear History") })
}

fn render_upload_blacklist_dialog() -> String {
    use maud::html;
    use xenia_kit::ux::{Button, ButtonTone, DialogSize, Form, Icon, IconButton, Input, Shape, Size};
    let append = Form {
        seats: shell_dialog_seats(&["data-upload-blacklist-form"]),
        body: html! {
            div class="add-entry ui-inline-add-row" {
                (Input {
                    kind: Some("text".into()), placeholder: Some("Enter path to blacklist".into()),
                    aria_label: Some("Path to blacklist".into()), seats: shell_dialog_seats(&["data-upload-blacklist-input"]),
                    ..Input::default()
                })
                (Button {
                    tone: Some(ButtonTone::Secondary), size: Some(Size::Small),
                    seats: shell_dialog_seats(&["data-upload-blacklist-add"]), ..Button::new("Add")
                })
            }
        },
        ..Form::default()
    };
    let body = html! {
        div class="blacklist-manager" {
            div class="blacklist-entries" data-upload-blacklist-entries {}
            template data-upload-blacklist-entry-template {
                div class="blacklist-entry" data-blacklist-entry {
                    span class="entry-path" {}
                    (IconButton {
                        icon: Icon::Text("×".into()), label: "Remove entry".into(), size: Size::Small,
                        shape: Shape::Circle, ghost: true, danger: true, disabled: false,
                        hx: Default::default(), seats: shell_dialog_seats(&["data-blacklist-remove"]),
                    })
                }
            }
            template data-upload-blacklist-empty-template { p class="blacklist-empty" data-blacklist-empty { "No blocked paths." } }
            div class="blacklist-controls" { (append) }
        }
    };
    render_shell_dialog("upload-blacklist", "Manage Blacklist", DialogSize::Medium, body,
        &["data-upload-blacklist-backdrop", "data-upload-blacklist-modal"], "data-upload-modal-close", "Cancel",
        Button { button_type: true, size: Some(Size::Medium), seats: shell_dialog_seats(&["data-upload-blacklist-submit"]), ..Button::new("Save") })
}

fn render_upload_pin_dialog() -> String {
    use maud::{html, Render};
    use xenia_kit::ux::{Button, DialogSize, Form, Input, Size};
    let fields = Form {
        seats: shell_dialog_seats(&["data-upload-pin-form"]),
        body: html! {
            div data-dialog-form-fields {
                p { "Please enter the admin PIN to proceed with the upload." }
                div hidden { (Input { kind: Some("text".into()), name: Some("username".into()), autocomplete: Some("username".into()), ..Input::default() }) }
                (shell_dialog_pin("data-upload-pin-input", "Admin PIN", "current-password"))
                p data-upload-pin-message role="alert" aria-live="polite" {}
            }
        },
        ..Form::default()
    };
    render_shell_dialog("upload-pin", "Admin PIN Required", DialogSize::Small, fields.render(),
        &["data-upload-pin-backdrop", "data-upload-pin-modal"], "data-upload-pin-cancel", "Cancel",
        Button { button_type: true, size: Some(Size::Medium), seats: shell_dialog_seats(&["data-upload-pin-confirm"]), ..Button::new("Confirm") })
}

fn render_add_portal_dialog() -> String {
    use maud::html;
    use xenia_kit::ux::{Button, DialogSize, Form, Input, Size};
    let form_id = "coronatio-add-portal-form";
    let field = |id: &str, name: &str, label: &str, dot: &str, kind: &str, placeholder: &str| {
        let error_id = format!("{id}-error");
        html! {
            div class="form-group" {
                label for=(id) { (label) (dot) }
                (Input { id: Some(id.into()), name: Some(name.into()), kind: Some(kind.into()),
                    placeholder: Some(placeholder.into()), aria_describedby: Some(error_id.clone()),
                    ..Input::default() })
                span id=(error_id) class="error-text" data-portal-error-for=(name) hidden {}
            }
        }
    };
    // The kit form supplies the id used by the footer submitter. The delegated seat is in its fields.
    let body = Form::render_dialog(form_id, html! {
        div class="portal-form" data-dialog-form-fields data-portal-add-form {
            (field("portal-name", "name", "Name", "__PORTAL_NAME_DOT__", "text", "Jellyfin"))
            (field("portal-description", "description", "Description", "__PORTAL_DESCRIPTION_DOT__", "text", "Family movies and shows"))
            (field("portal-local-url", "localURL", "Address", "__PORTAL_ADDRESS_DOT__", "url", "https://jellyfin.home.arpa"))
            div class="form-group" {
                div class="portal-kind-row" { label { "Kind" } span data-portal-kind-dot { "__PORTAL_KIND_DOT__" } }
                "__PORTAL_KIND_CHOICE__"
            }
            "__PORTAL_MORE_OPTIONS__"
            p class="error-text" data-portal-add-error role="alert" hidden {}
        }
    });
    render_shell_dialog("add-portal", "Add Portal", DialogSize::Medium, body,
        &["data-add-portal-modal"], "data-portal-modal-close", "Cancel",
        Button { form: Some(form_id.into()), size: Some(Size::Medium), ..Button::new("Add Portal") })
}

fn render_portal_service_status_dialog() -> String {
    use maud::Render;
    use xenia_kit::ux::{Button, DialogSize, Size, TextBox, TextBoxKind};
    let report = TextBox {
        kind: TextBoxKind::Code, title: None, content: String::new(), empty: false,
        copy_label: None, copy_seats: Vec::new(), refresh_label: None, delegated: true, hx: Default::default(),
        seats: shell_dialog_seats(&["data-service-status-content"]),
    };
    render_shell_dialog("portal-service-status", "Service Status", DialogSize::Large, report.render(),
        &["data-service-status-modal"], "data-portal-modal-close", "Close",
        Button { button_type: true, size: Some(Size::Medium), seats: shell_dialog_seats(&["data-service-status-copy"]), ..Button::new("Copy to Clipboard") })
}
