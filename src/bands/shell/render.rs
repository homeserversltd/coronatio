const CROWN_HTMX_SCRIPT_PATH: &str = "/static/vendor/htmx.min.js";
const CROWN_CHROME_SCRIPT_PATH: &str = "/static/crown/chrome.js";
const CROWN_THEME_SCRIPT_PATH: &str = "/static/crown/theme.js";
const CROWN_CONTENT_SECURITY_POLICY: &str = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; connect-src 'self'; img-src 'self' data:; base-uri 'self'; frame-ancestors 'self'; frame-src http: https:";
const CROWN_HTMX_JS: &str = include_str!("../../../static/vendor/htmx.min.js");
// Resolve each named kit sheet at compile time as well as at runtime: a missing
// shared path must fail the build rather than the first page request.
const fn kit_has_sheet(path: &str) -> bool {
    let expected = path.as_bytes();
    let mut i = 0;
    while i < xenia_kit::style::SHARED.len() {
        let candidate = xenia_kit::style::SHARED[i].path.as_bytes();
        if candidate.len() == expected.len() {
            let mut j = 0;
            while j < expected.len() && candidate[j] == expected[j] {
                j += 1;
            }
            if j == expected.len() {
                return true;
            }
        }
        i += 1;
    }
    false
}

macro_rules! shared_sheet {
    ($path:literal) => {{
        const _: () = assert!(kit_has_sheet($path), "shared xenia-kit sheet missing");
        xenia_kit::style::sheet($path).expect(concat!("shared xenia-kit sheet missing: ", $path))
    }};
}

static SHELL_UX_CONTENTS: std::sync::LazyLock<Vec<&'static str>> = std::sync::LazyLock::new(|| vec![
    shared_sheet!("shell/base-and-chrome.css"),
    shared_sheet!("shell/explain.css"),
    shared_sheet!("library/_badge.css"),
    shared_sheet!("library/_breadcrumbs.css"),
    shared_sheet!("library/_bubble-card.css"),
    shared_sheet!("library/_pane-frame.css"),
    shared_sheet!("library/_button.css"),
    shared_sheet!("library/_calendar.css"),
    shared_sheet!("library/_card.css"),
    shared_sheet!("library/_checkbox.css"),
    shared_sheet!("library/_choice.css"),
    shared_sheet!("library/_segmented.css"),
    shared_sheet!("library/_collapsible.css"),
    shared_sheet!("library/_editable-field.css"),
    shared_sheet!("library/_empty-state.css"),
    shared_sheet!("library/_exhibit.css"),
    shared_sheet!("library/_file-input.css"),
    shared_sheet!("library/_health-board.css"),
    shared_sheet!("library/_headless-disconnect.css"),
    shared_sheet!("library/_ip-calendar.css"),
    shared_sheet!("library/_icon-button.css"),
    shared_sheet!("library/_input.css"),
    shared_sheet!("library/_loading-spinner.css"),
    shared_sheet!("library/_modal.css"),
    shared_sheet!("library/_folder-picker.css"),
    shared_sheet!("library/_nested-button.css"),
    shared_sheet!("library/_plus-button.css"),
    shared_sheet!("library/_progress-bar.css"),
    shared_sheet!("library/_row-info-tile.css"),
    shared_sheet!("library/_secret-tile.css"),
    shared_sheet!("library/_keys-modal.css"),
    shared_sheet!("library/_select.css"),
    shared_sheet!("library/_setting-row.css"),
    shared_sheet!("library/_skeleton.css"),
    shared_sheet!("library/_slot.css"),
    shared_sheet!("library/_slider.css"),
    shared_sheet!("library/_stat-tile.css"),
    shared_sheet!("library/_status-tile.css"),
    shared_sheet!("library/_device-tile.css"),
    shared_sheet!("library/_step-strip.css"),
    shared_sheet!("library/_drive-chiplet.css"),
    shared_sheet!("library/_utility-rows.css"),
    shared_sheet!("library/_sub-tabs.css"),
    shared_sheet!("library/_switch.css"),
    shared_sheet!("library/_table.css"),
    shared_sheet!("library/_tabs.css"),
    shared_sheet!("library/_text-box.css"),
    shared_sheet!("library/_time-picker.css"),
    shared_sheet!("library/_toast.css"),
    shared_sheet!("library/_toggle.css"),
    shared_sheet!("library/_informed-boolean.css"),
    shared_sheet!("library/_update-card.css"),
    shared_sheet!("library/_update-history.css"),
    shared_sheet!("library/_update-modules.css"),
    shared_sheet!("library/_usage-bar.css"),
    shared_sheet!("library/_line-chart.css"),
    shared_sheet!("library/_detail-sheet.css"),
    shared_sheet!("library/_notification-tile.css"),
    shared_sheet!("library/_visibility-toggle.css"),
    include_str!("ux/packs/upload.css"),
    shared_sheet!("packs/stats.css"),
    shared_sheet!("packs/portals.css"),
    shared_sheet!("packs/test-services.css"),
    include_str!("ux/packs/test-animations.css"),
    include_str!("ux/packs/test-config.css"),
    include_str!("ux/packs/admin.css"),
    include_str!("ux/packs/dhcp.css"),
    include_str!("ux/packs/unbound.css"),
    include_str!("ux/packs/backblaze.css"),
    include_str!("ux/packs/headless.css"),
    include_str!("ux/packs/add-tab.css"),
    shared_sheet!("shell/document-2-css.css"),
    shared_sheet!("library/_schedule-modal.css"),
]);

static LINKER_KIT_SHEETS: std::sync::LazyLock<Vec<&'static str>> = std::sync::LazyLock::new(|| vec![
    shared_sheet!("library/_listing.css"),
    shared_sheet!("library/_result-line.css"),
    shared_sheet!("library/_scale-strip.css"),
    shared_sheet!("library/_explain-cards.css"),
    shared_sheet!("library/_inline-review.css"),
    shared_sheet!("library/_key-hints.css"),
]);

fn shell_ux_css() -> String {
    [SHELL_UX_CONTENTS.concat(), LINKER_KIT_SHEETS.concat()].concat()
}

fn crown_chrome_js() -> String {
    let raw = [
        shell_document_2(),
        shell_document_3(),
        shell_document_4(),
        shell_document_4_tail(),
    ]
    .concat()
    .replace("__PANE_STRUCTURE_OWNER__", shell_pane_structure_owner_client())
    .replace("__NATIVE_HTMX_OWNER__", shell_native_htmx_owner_client())
    .replace("__IMMORTAL_FLOOR_OWNER__", shell_immortal_floor_owner_client())
    .replace("__LINKER_CLIENT__", shell_linker_client())
    .replace(
        "__INDICATOR_MODAL_REGISTRY__",
        &render_indicator_modal_registry(Session::Guest),
    )
    .replace("__UPDATE_MANAGER_CLIENT__", include_str!("update-manager-client.js"))
    .replace("__EXPLAIN_CLIENT__", xenia_kit::style::EXPLAIN_SCRIPT)
        .replace("__CHOICE_CLIENT__", xenia_kit::style::CHOICE_SCRIPT)
        .replace("__FOLDER_PICKER_CLIENT__", xenia_kit::style::FOLDER_PICKER_SCRIPT)
        .replace("__SCHEDULE_MODAL_CLIENT__", xenia_kit::style::SCHEDULE_MODAL_SCRIPT)
        .replace("__TABLE_SORT_CLIENT__", xenia_kit::style::TABLE_SORT_SCRIPT)
        .replace("__MODAL_DISMISS_CLIENT__", xenia_kit::style::MODAL_DISMISS_SCRIPT)
    .replace("__DHCP_CLIENT__", shell_dhcp_client())
    .replace("__UNBOUND_CLIENT__", shell_unbound_client())
    .replace(
        "__DEVICES_CLIENT__",
        &format!("{}{}", shell_backblaze_client(), shell_devices_client()),
    );
    let body = extract_between(&raw, "<script>", "</script>").unwrap_or_default();
    let mut script = String::from(
        r#"window.initializeCoronatioFace = window.initializeCoronatioFace || function() {
  if (globalThis[Symbol.for('coronatio.face.initialized.v1')] || !document.querySelector('[data-product="Coronatio"]')) return false;
  globalThis[Symbol.for('coronatio.face.initialized.v1')] = true;
"#,
    );
    script.push_str(&body);
    script.push_str(
        r#"
  return true;
};
if (document.querySelector('[data-product="Coronatio"]')) window.initializeCoronatioFace();
"#,
    );
    script
}

fn extract_between(source: &str, open: &str, close: &str) -> Option<String> {
    let start = source.find(open)? + open.len();
    let tail = &source[start..];
    let end = tail.rfind(close)?;
    Some(tail[..end].to_string())
}

fn remove_inline_chrome_script(shell: String) -> String {
    let Some(start) = shell.find("<script>") else { return shell; };
    let Some(close_relative) = shell[start..].rfind("</script>") else { return shell; };
    let close = start + close_relative + "</script>".len();
    format!(
        "{}  <script defer src=\"{}\" data-htmx-organ=\"2.0.10\"></script>\n  <script defer src=\"{}\" data-crown-theme></script>\n  <script defer src=\"{}\" data-crown-chrome=\"og-htmx\"></script>\n{}",
        &shell[..start],
        CROWN_HTMX_SCRIPT_PATH,
        CROWN_THEME_SCRIPT_PATH,
        CROWN_CHROME_SCRIPT_PATH,
        &shell[close..]
    )
}

fn render_crown_shell() -> String {
    // Every root document is born guest. Attendance is never consulted here.
    render_crown_shell_for_session(Session::Guest)
}

fn render_admin_document_patch() -> String {
    let shell = build_crown_shell_source(Session::Guest);
    let role_templates = render_admin_role_skeleton_templates(&shell, Session::Guest);
    let mut shell = shell;
    let privileged_panes = take_admin_panes(&mut shell);
    assemble_admin_document_patch(privileged_panes, role_templates)
}

fn assemble_admin_document_patch(privileged_panes: Vec<String>, role_templates: String) -> String {
    let mut admin = shell_admin_document_patch().replace("__HESTIA_CERTIFICATE_OPENER__", &hestia_certificate_opener());
    let _ = mark_patch_owned_pane(&mut admin, "admin");
    let (_, end, _) = pane_fragment_range(&admin, "admin").expect("admin pane exists");
    let dialogs = [
        drive_sheet_template(),
        hestia_certificate_dialog(),
        update_manager_dialog(),
        update_mode_delta_dialog(),
        maud::Render::render(&xenia_kit::ScheduleModal::new(xenia_kit::ux::DialogId::new("update-schedule-modal").expect("static dialog id"))).into_string(),
    ]
    .concat();
    admin.insert_str(end - "</section>".len(), &dialogs);
    format!(
        "<div data-admin-document-patch=\"true\"></div>{}{}",
        [admin, privileged_panes.join("\n")].concat(),
        role_templates
    )
}

const HESTIA_CERTIFICATE_DIALOG_ID: &str = "hestia-certificate-dialog";

fn hestia_certificate_opener() -> String {
    use maud::Render;
    use xenia_kit::{
        fragment::DataSeat,
        ux::{Button, ButtonTone, DialogId, Size},
    };
    Button {
        crown_dialog_open: Some(DialogId::new(HESTIA_CERTIFICATE_DIALOG_ID).expect("valid Hestia dialog id")),
        tone: Some(ButtonTone::Primary),
        size: Some(Size::Medium),
        left_icon: Some("◆".into()),
        aria_label: Some("Install Certificate".into()),
        seats: vec![
            DataSeat::new("data-admin-only", Some("true".into())).expect("valid Hestia admin seat"),
            DataSeat::new("data-hestia-certificate-open", None).expect("valid Hestia opener seat"),
        ],
        ..Button::new("Install Certificate")
    }
    .render()
    .into_string()
}

fn hestia_certificate_dialog() -> String {
    use maud::{html, Render};
    use xenia_kit::{
        composite::{SubTab, SubTabs},
        fragment::DataSeat,
        ux::{ActionRow, ActionRowSeats, Button, ButtonTone, Dialog, DialogId, DialogSize, LinkButton, Select, SelectOption, Size},
    };
    let seats = |name, value: Option<&str>| {
        vec![DataSeat::new(name, value.map(str::to_owned)).expect("valid Hestia seat")]
    };
    let button = |label, tone| Button {
        tone: Some(tone), size: Some(Size::Medium), button_type: true, ..Button::new(label)
    };
    let renew = Button {
        seats: seats("data-hestia-renew-open", None),
        ..button("Renew Certificate", ButtonTone::Warning)
    };
    let platform = Select {
        label: "This device".into(),
        choices: [
            ("windows", "Windows"), ("macos", "macOS"), ("linux", "Linux"),
            ("android", "Android"), ("ios", "iOS"), ("chromeos", "ChromeOS"),
        ].into_iter().map(|(value, label)| SelectOption {
            value: value.into(), label: label.into(), selected: value == "linux", disabled: false,
        }).collect(),
        seats: seats("data-hestia-certificate-platform", None),
        ..Select::default()
    };
    let mut confirmation = ActionRow::new(
        button("Cancel", ButtonTone::Secondary), button("Yes, Renew Certificate", ButtonTone::Danger),
    );
    confirmation.seats = ActionRowSeats {
        back: seats("data-hestia-renew-cancel", None),
        confirm: seats("data-hestia-renew-confirm", None),
        ..ActionRowSeats::default()
    };
    let download = LinkButton {
        tone: Some(ButtonTone::Primary), size: Some(Size::Medium),
        download: Some("homeserver-house-ca-linux.crt".into()),
        seats: seats("data-hestia-certificate-download", None),
        ..LinkButton::new("/api/admin/download-root-crt?platform=linux", "Download Certificate")
    };
    let tabs = SubTabs {
        scope: "hestia-certificate".into(), label: "Certificate views".into(), depth: 1,
        selected: Some("install".into()),
        tabs: vec![
            SubTab {
                id: "install".into(), label: "Install".into(),
                content: html! {
                    (platform)
                    ol data-hestia-certificate-steps {}
                    p.hestia-certificate-browser-note { "Firefox may use its own store: Settings → Privacy & Security → Certificates → Authorities; Chromium follows the OS store." }
                    (download)
                },
                ..SubTab::default()
            },
            SubTab {
                id: "renew".into(), label: "Renew Certificate".into(),
                content: html! {
                    section data-hestia-status aria-labelledby="hestia-certificate-status-title" {
                        h3 id="hestia-certificate-status-title" { "Certificate Status" }
                        div aria-live="polite" {
                            p data-hestia-status-note { "Loading certificate status…" }
                            dl data-hestia-status-facts hidden {
                                dt { "Hestia Root CA" } dd data-hestia-root-expiry {}
                                dt { "Nearest Service Certificate" } dd data-hestia-leaf-expiry {}
                            }
                        }
                    }
                    p.hestia-renew-warning {
                        "Routine service certificates renew automatically under the same root. Renew Certificate rotates the 10-year household root key and certificate. "
                        strong { "This disconnects your browser session immediately." }
                        " Reinstall the new certificate on every device that trusted the old root."
                    }
                    (hestia_certificate_recovery_steps())
                    p data-hestia-renew-note role="status" {}
                    (renew)
                    div data-hestia-renew-confirm-row hidden { (confirmation) }
                },
                ..SubTab::default()
            },
        ],
        ..SubTabs::default()
    };
    Dialog::new(
        DialogId::new(HESTIA_CERTIFICATE_DIALOG_ID).expect("valid Hestia dialog id"),
        "Install Household Certificate", DialogSize::Medium, tabs.render(),
    ).render().into_string()
}

fn hestia_certificate_recovery_steps() -> maud::Markup {
    maud::html! {
        ol {
            li { "Open a private or incognito browser window." }
            li { "Navigate to " code { "https://home.arpa" } "." }
            li { "Download and install the new certificate." }
            li { "Close and reopen your browser." }
        }
    }
}

fn drive_sheet_template() -> String {
    use maud::{html, Render};
    use xenia_kit::{
        composite::{DetailDanger, DetailDangerSeats, DetailFact, DetailGroup, DetailSheet, DetailSheetSeats, DriveOverviewCard, DriveOverviewCardSeats, ExplainedActionList, ExplainedActionListSeats, ExplainedActionRow, ExplainedActionRowSeats, MarkTone, StatusMark},
        fragment::DataSeat,
        ux::{Badge, Dialog, DialogId, DialogSeats, DialogSize},
    };
    let seat = |name| vec![DataSeat::new(name, None).expect("valid drive sheet seat")];
    let group = |label: &str, facts: &[(&str, &str)]| DetailGroup {
        label: label.into(), seats: vec![],
        facts: facts.iter().map(|(label, key)| DetailFact {
            label: (*label).into(), value: String::new(),
            seats: vec![DataSeat::new("data-drive-fact", Some((*key).into())).expect("valid fact seat")],
        }).collect(),
    };
    let sheet = DetailSheet {
        glyph: Some("▣".into()), name: String::new(), name_id: Some("drive-modal-title".into()), subtitle: None,
        role: None, close_label: None,
        location: Some(Badge { pill: true, outline: true, seats: seat("data-drive-location"), ..Badge::new("") }.render()),
        overview: Some(DriveOverviewCard { health: Some(StatusMark::new(MarkTone::Idle, "Not checked yet")), seats: DriveOverviewCardSeats { root: seat("data-drive-overview"), health: seat("data-drive-health"), meta: seat("data-drive-meta"), meter: seat("data-drive-meter"), space: seat("data-drive-space") }, ..Default::default() }),
        action_list: Some(ExplainedActionList { heading: Some("What you can do".into()), seats: ExplainedActionListSeats { list: seat("data-drive-options"), ..Default::default() }, ..Default::default() }),
        reading: None, value: 0.0, max: 1.0, detail: None, usage: false,
        groups: vec![],
        status: None,
        actions: None,
        danger: Some(DetailDanger {
            summary: "Advanced & destructive tools".into(),
            facts: vec![group("Drive", &[("Device", "device"), ("Partition", "partition"), ("Serial", "serial")]),
                        group("Storage", &[("Filesystem", "filesystem"), ("Encryption", "encryption"), ("Mounted at", "mount")])],
            note: None,
            actions: None,
            seats: DetailDangerSeats {
                details: seat("data-drive-danger"),
                note: seat("data-drive-prefire"),
                actions: seat("data-drive-danger-options"),
            },
        }),
        seats: DetailSheetSeats {
            name: seat("data-drive-sheet-name"), ..Default::default()
        },
    };
    let dialog = Dialog::new(
        DialogId::new("drive-details-dialog").expect("valid drive dialog id"),
        "Drive details",
        DialogSize::Medium,
        sheet.render(),
    )
    .with_seats(DialogSeats {
        dialog: seat("data-drive-modal"),
        title: seat("data-drive-dialog-title"),
        close: seat("data-manager-close"), // Dialog already emits data-modal-dismiss.
        ..DialogSeats::default()
    });
    let row = ExplainedActionRow { seats: ExplainedActionRowSeats { title: seat("data-drive-action-title"), description: seat("data-drive-action-description"), control: seat("data-drive-action-control"), ..Default::default() }, ..Default::default() };
    html! { template data-drive-sheet { (dialog.render()) } template data-drive-action-row-template { (row.render()) } }.into_string()
}

fn update_manager_dialog() -> String {
    use maud::{html, Render};
    use xenia_kit::{
        composite::{SubTab, SubTabs},
        fragment::DataSeat,
        ux::{Dialog, DialogId, DialogSeats, DialogSize},
    };

    let tabs = SubTabs {
        scope: "update-manager".into(),
        label: "Update manager views".into(),
        tabs: ["Overview", "Modules", "Schedule", "Interactables", "History"]
            .into_iter()
            .map(|name| SubTab {
                id: name.into(),
                label: name.into(),
                content: html! { div data-update-content aria-live="polite" {} },
                ..SubTab::default()
            })
            .collect(),
        ..SubTabs::default()
    };

    Dialog::new(
        DialogId::new("system-update-manager").expect("valid update dialog id"),
        "System Update Manager",
        DialogSize::Large,
        html! {
            (tabs)
            (update_outcome_templates())
            (update_manager_control_templates())
            (update_modules_templates())
            (update_history_templates())
        },
    )
    .with_seats(DialogSeats {
        dialog: vec![DataSeat::new("data-manager-modal", Some("updates".into())).expect("fixed seat")],
        ..DialogSeats::default()
    })
    .render()
    .into_string()
}

fn update_manager_seats(name: &str) -> Vec<xenia_kit::fragment::DataSeat> {
    vec![xenia_kit::fragment::DataSeat::new(name, None).expect("valid Update Manager seat")]
}

fn update_mode_delta_dialog() -> String {
    use maud::Render;
    use xenia_kit::{
        composite::{UpdateModeDelta, UpdateModeDeltaSeats},
        ux::{Dialog, DialogId, DialogSeats, DialogSize},
    };
    let marker = update_manager_seats;
    let comparison = UpdateModeDelta {
        manual_url: None,
        seats: UpdateModeDeltaSeats {
            guide_wrap: marker("data-update-mode-guide-wrap"),
            guide_link: marker("data-update-mode-guide-link"),
            ..UpdateModeDeltaSeats::default()
        },
    };
    Dialog::new(
        DialogId::new("update-mode-delta").expect("valid update mode dialog id"),
        "Safe mode vs Developer mode",
        DialogSize::Medium,
        comparison.render(),
    ).with_seats(DialogSeats {
        dialog: marker("data-update-mode-delta-dialog"),
        ..DialogSeats::default()
    }).render().into_string()
}

fn update_manager_control_templates() -> maud::Markup {
    use maud::html;
    use xenia_kit::{
        composite::{BubbleCard, Switch, UpdateCard, UpdateCardSeats, UpdateCards},
        fragment::DataSeat,
        ux::{ActionRow, ActionRowSeats, Badge, Button, ButtonTone, DialogId, Select, SelectOption, Size, Tone},
    };

    let small = |label, tone, disabled, loading| Button {
        tone: Some(tone),
        size: Some(Size::Small),
        button_type: true,
        disabled,
        loading,
        ..Button::new(label)
    };
    let seat = |name, value: &str| vec![DataSeat::new(name, Some(value.into())).expect("fixed seat")];
    let pair = |back, confirm, hook, back_action, confirm_action| {
        let mut row = ActionRow::new(back, confirm);
        row.seats = ActionRowSeats {
            back: seat(hook, back_action),
            confirm: seat(hook, confirm_action),
            ..ActionRowSeats::default()
        };
        row
    };
    let overview_actions = |busy| {
        pair(
            small("Check for updates", ButtonTone::Secondary, busy, false),
            small("Update now", ButtonTone::Primary, busy, busy),
            "data-update-action", "check", "now",
        )
    };
    let history_filter = Select {
        label: "Module".into(),
        choices: vec![SelectOption { label: "All modules".into(), ..SelectOption::default() }],
        seats: update_manager_seats("data-update-history-module"),
        ..Select::default()
    };

    // The with-diff specimens supply the kit's context, addition, and removal line skins.
    let card = |key, silenced, has_diff: bool| UpdateCard {
        silenced,
        diff: has_diff.then(|| "---\n+\n-".into()),
        seats: UpdateCardSeats {
            card: seat("data-update-card-specimen", key),
            path: update_manager_seats("data-update-card-path"),
            sentence: update_manager_seats("data-update-card-sentence"),
            diff: update_manager_seats("data-update-card-diff"),
            ..UpdateCardSeats::default()
        },
        ..UpdateCard::default()
    };
    let cards = UpdateCards {
        label: "Interactables".into(),
        cards: vec![
            card("waiting-diff", false, true),
            card("waiting-no-diff", false, false),
            card("silenced-diff", true, true),
            card("silenced-no-diff", true, false),
        ],
    };
    html! {
        template data-update-overview-template {
            div {
                div data-update-progress aria-live="polite" {}
                p { strong data-update-headline {} }
                div data-update-outcomes-host {}
                div data-update-overview-actions {}
            }
        }
        template data-update-progress-template {
            div {
                p { span data-update-progress-message {} " " span data-update-clock aria-live="off" {} }
                p { "Keep this window open and leave the HomeServer powered on." }
            }
        }
        template data-update-overview-actions-template="ready" { (overview_actions(false)) }
        template data-update-overview-actions-template="busy" { (overview_actions(true)) }
        @for disabled in [false, true] {
            template data-update-schedule-template=(if disabled { "disabled" } else { "enabled" }) {
                (Switch {
                    label: "Automatic updates".into(), disabled,
                    seats: update_manager_seats("data-update-schedule"),
                    ..Switch::default()
                })
            }
        }
        template data-update-schedule-stack-template {
            div class="ui-bubble-stack" {
                (BubbleCard {
                    title: "".into(),
                    seats: update_manager_seats("data-update-schedule-auto-card"),
                    body: html! {
                        div class="update-schedule-row" {
                            div data-update-schedule-switch-slot {}
                            span data-update-schedule-badge-slot {}
                        }
                        p data-update-schedule-unavailable hidden { "Automatic updates status unavailable" }
                    },
                    ..BubbleCard::default()
                })
                (BubbleCard {
                    title: "".into(),
                    seats: update_manager_seats("data-update-schedule-cadence-card"),
                    body: html! {
                        div class="update-schedule-row" {
                            p data-update-schedule-cadence {}
                            (Button {
                                tone: Some(ButtonTone::Secondary),
                                size: Some(Size::Small),
                                button_type: true,
                                schedule_modal_open: Some(DialogId::new("update-schedule-modal").expect("static dialog id")),
                                seats: update_manager_seats("data-update-schedule-button"),
                                ..Button::new("Change schedule")
                            })
                        }
                    },
                    ..BubbleCard::default()
                })
            }
        }
        @for (key, text, tone) in [("active", "Active", Tone::Success), ("inactive", "Inactive", Tone::Secondary), ("unavailable", "Unavailable", Tone::Warning)] {
            template data-update-schedule-badge-template=(key) {
                (Badge { text: text.into(), tone: Some(tone), pill: true, size: Some(Size::Small), outline: true, ..Badge::default() })
            }
        }
        template data-update-history-filter-template { (history_filter) }
        template data-update-cards-template { (cards) }
    }
}

fn update_modules_templates() -> maud::Markup {
    use maud::html;
    use xenia_kit::composite::{update_other_modules, UpdateModuleBubble, UpdateSafeBreaker};

    let marker = update_manager_seats;
    let breaker = UpdateSafeBreaker {
        breaker_seats: marker("data-update-safe-breaker"),
        info_seats: marker("data-update-mode-delta-open"),
        ..UpdateSafeBreaker::default()
    };
    let bubble = UpdateModuleBubble {
        summary: Some(String::new()),
        repo: Some(String::new()),
        input_seats: marker("data-update-module"),
        ..UpdateModuleBubble::default()
    };
    html! {
        template data-update-safe-breaker-template { (breaker) }
        template data-update-module-bubble-template { (bubble) }
        template data-update-other-modules-template { (update_other_modules(&[])) }
    }
}

fn update_history_templates() -> maud::Markup {
    use maud::{html, Render};
    use xenia_kit::composite::{
        UpdateHistoryFailure, UpdateHistoryList, UpdateOutcomePill, UpdateOutcomeTone,
        UpdateRunItem, UpdateRunItemSeats,
    };

    let marker = update_manager_seats;
    let run = UpdateRunItem {
        omit_status_pill: true,
        seats: UpdateRunItemSeats {
            badges: marker("data-update-history-badges"),
            time: marker("data-update-history-time"),
            meta: marker("data-update-history-meta"),
            failures: marker("data-update-history-failures"),
            ..UpdateRunItemSeats::default()
        },
        ..UpdateRunItem::default()
    };

    let module_seats = marker("data-update-history-module");
    let summary_seats = marker("data-update-history-summary");
    let details_seats = marker("data-update-history-details");
    let detail_seats = marker("data-update-history-detail");
    let failure = UpdateHistoryFailure {
        module_seats: Some(&module_seats),
        summary_seats: Some(&summary_seats),
        details_container_seats: Some(&details_seats),
        detail_seats: Some(&detail_seats),
        signal_seats: marker("data-update-history-signal"),
        copy_seats: marker("data-copy-failure"),
        ..UpdateHistoryFailure::default()
    };
    html! {
        @for tone in [UpdateOutcomeTone::Ok, UpdateOutcomeTone::Failed, UpdateOutcomeTone::Unknown] {
            template data-update-history-pill-template=(tone.as_str()) {
                (UpdateOutcomePill { tone, ..UpdateOutcomePill::default() })
            }
        }
        template data-update-run-list-template {
            (UpdateHistoryList { ordered: true, items: vec![run.render()], ..UpdateHistoryList::default() })
        }
        template data-update-history-failure-template { (failure) }

    }
}

fn devices_pane() -> String {
    use maud::{html, Render};
    use xenia_kit::ux::{Button, ButtonTone};
    use xenia_kit::{composite::{DeviceTile, DeviceTileSeats, DeviceTiles, DetailFact, DetailGroup, DetailSheet, DetailSheetSeats, EmptyState, ExplainCards, MarkTone, StatusMark, UtilityRow, UtilityRowSeats, UtilityRows, Segmented, SegmentedOption, StatTile, StatTileSeats, StatTiles, SubTab, SubTabs, ScaleStrip, ScaleBand, ScaleBandSeats, ScaleMark, ScaleTone, PaneFrame, PaneTone}, fragment::DataSeat, ux::{Badge, Cell, Size, SortDir, Table, Tone}};
    let seat = |name| vec![DataSeat::new(name, None).expect("valid device seat")];
    let part = |name: &str| DataSeat::new("data-explain-part", Some(name.into())).expect("valid explain part");
    let mut tile = DeviceTile::new("", "");
    tile.claim = Some("Claim".into());
    tile.pinned = true;
    tile.seats = DeviceTileSeats {
        tile: vec![DataSeat::new("data-device-tile", None).unwrap(), part("device-tile")], face: seat("data-device-open"), dot: seat("data-device-dot"),
        name: seat("data-device-name"), number: seat("data-device-number"), line: seat("data-device-line"),
        pin: vec![DataSeat::new("data-device-pin", None).unwrap(), part("device-pin")], claim: seat("data-dhcp-pin"),
        gauge: seat("data-device-gauge"), gauge_label: seat("data-device-gauge-label"),
    };
    let tiles = DeviceTiles { label: "Devices".into(), tiles: vec![tile], seats: vec![part("tile-grid")] };
    let facts = [("Using now", "using"), ("Saved number", "saved"), ("Last activity", "last"), ("Names", "names")]
        .into_iter().map(|(label, key)| DetailFact { label: label.into(), value: String::new(),
            seats: vec![DataSeat::new("data-device-fact", Some(key.into())).expect("valid device fact")] }).collect();
    let sheet = DetailSheet {
        glyph: None, name: String::new(), name_id: Some("devices-window-name".into()), subtitle: Some(String::new()),
        role: Some(StatusMark::new(MarkTone::Idle, "Not here")), close_label: None,
        reading: None, value: 0.0, max: 1.0, detail: None, usage: false,
        groups: vec![DetailGroup { label: "".into(), seats: vec![], facts }, DetailGroup { label: "Manage".into(), seats: seat("data-device-manage"), facts: vec![] }], status: None, actions: None,
        danger: None, location: None, overview: None, action_list: None,
        seats: DetailSheetSeats { name: seat("data-device-sheet-name"), subtitle: seat("data-device-sheet-subtitle"),
            role: seat("data-device-sheet-role"), ..Default::default() },
    };
    let rows = UtilityRows { label: "Manage".into(), rows: vec![UtilityRow { seats: UtilityRowSeats {
        row: seat("data-device-row"), label: seat("data-device-row-label"), state: seat("data-device-row-state"),
        sub: seat("data-device-row-sub"), note: seat("data-device-row-note"), actions: seat("data-device-row-actions"), body: seat("data-device-row-body"), ..Default::default()
    }, ..Default::default() }] };
    let ways = Segmented { name: "devices-internet-way".into(), label: "Internet access".into(),
        options: [("open", "Open"), ("only", "Only these sites"), ("blocked", "Blocked")].into_iter()
            .map(|(value, word)| SegmentedOption { value: value.into(), word: word.into(), checked: false }).collect(),
        busy: false, seats: seat("data-device-ways") };
    let health = StatTiles { label: "Health".into(), row: true, tiles: [
        ("load", "Load · 1 min", false), ("memory", "Memory", true),
        ("root", "Root /", true), ("network", "Network", false), ("cpu", "CPU °C", false),
    ].into_iter().map(|(key, label, meter)| StatTile {
        label: label.into(), reading: "—".into(), raised: true,
        unit: meter.then(|| "%".into()),
        seats: StatTileSeats {
            tile: vec![DataSeat::new("data-device-health-tile", Some(key.into())).expect("valid health tile seat")],
            reading: seat("data-device-health-reading"),
            unit: if key == "network" { seat("data-device-health-unit") } else { vec![] },
            meter: if meter { seat("data-device-health-meter") } else { vec![] },
            ..Default::default()
        }, ..Default::default()
    }).collect() };
    let button = |text, tone, seats| Button {
        tone: Some(tone),
        size: Some(Size::Small),
        button_type: true,
        seats,
        ..Button::new(text)
    };
    let names_table = Table {
        headers: ["Name", "Points to", "Kind"].into_iter().map(String::from).collect(),
        rows: [("built in", Some(Tone::Secondary), false), ("nickname", Some(Tone::Info), false),
               ("older name", Some(Tone::Warning), false), ("written by hand", Some(Tone::Primary), false),
               ("other", None, true)].into_iter().map(|(word, tone, outline)| vec![
            Cell::Text(String::new()), Cell::Text(String::new()),
            Cell::Badge(Badge { text: word.into(), tone, size: Some(Size::Small), pill: true, outline, seats: match word { "built in" => vec![part("built-in-badge")], "nickname" => vec![part("nickname-badge")], _ => vec![] }, ..Default::default() }),
        ]).collect(),
        initial_sort: Some((0, SortDir::Asc)), thead_seats: vec![part("names-table")],
        ..Default::default()
    };

    let names_empty = EmptyState { title: "Names are not available right now.".into(), ..Default::default() };
    let bands = [("home", "HomeServer", ScaleTone::Primary), ("reserved", "Reserved", ScaleTone::Accent),
                 ("lease", "Lease pool", ScaleTone::Success), ("spare", "Spare", ScaleTone::Muted)]
        .into_iter().map(|(id, name, tone)| {
            let keyed = |key| vec![DataSeat::new(key, Some(id.into())).expect("valid scale seat")];
            ScaleBand { id: id.into(), name: name.into(), first: 1, last: 1, tone: Some(tone),
                seats: ScaleBandSeats { band: if id == "reserved" || id == "lease" { vec![DataSeat::new("data-network-band", Some(id.into())).unwrap(), part(id)] } else { keyed("data-network-band") }, inside: keyed("data-network-inside"),
                    range: keyed("data-network-range"), caption: keyed("data-network-caption") }, ..Default::default() }
        }).collect();
    let strip = ScaleStrip { label: "Network numbers".into(), first: 1, last: 254, bands,
        seats: vec![DataSeat::new("data-network-strip", None).unwrap(), part("network-strip")], marks_seats: seat("data-network-marks"), ..Default::default() };
    let mark_example = ScaleStrip { first: 1, last: 254, marks: vec![ScaleMark { unit: 1, label: String::new() }], ..Default::default() };
    let range_row = UtilityRows { label: "Reserved addresses".into(), rows: vec![UtilityRow {
        label: "Reserved addresses".into(), state_markup: Some(html! { span data-dhcp-boundary-value { "—" } " (" span data-dhcp-boundary-min { "—" } "–" span data-dhcp-boundary-max { "—" } ")" }), note_hidden: true,
        sub: Some("The first numbers are kept for pinned devices. The rest go to whoever walks in, first come first served. Slide to keep more or fewer, then press Apply.".into()),
        actions: Some(html! {
            (Button {
                disabled: true,
                ..button("Apply", ButtonTone::Primary, seat("data-dhcp-boundary-save"))
            })
        }),
        body: Some(html! { (xenia_kit::ux::Slider { min: 0, max: 253, value: 0, disabled: true, id: Some("devices-reservation-boundary".into()), aria_label: Some("Reserved addresses".into()), input_seats: seat("data-dhcp-boundary"), ..Default::default() }) }),
        seats: UtilityRowSeats { row: vec![DataSeat::new("data-dhcp-boundary-control", None).unwrap(), part("range-row")], note: seat("data-dhcp-range-warning"), ..Default::default() },
        ..Default::default()
    }] };
    let (adblock, resolver) = dns_settings();
    let tab = |id: &str, label: &str, cards: Vec<xenia_kit::explain::Card>, content: maud::Markup| {
        let content = match id { "numbers" | "names" => PaneFrame { tone: PaneTone::Info, body: content, ..Default::default() }.render(), _ => content };
        let content = html! { (content) (ExplainCards { name: "devices".into(), cards }.render()) };
        SubTab { id: id.into(), label: label.into(), content, ..Default::default() }
    };
    let views = SubTabs {
        scope: "devices-views".into(), label: "Devices views".into(), depth: 1,
        trailing: Some(html! {
            (button("ⓘ Explain", ButtonTone::Accent, vec![
                DataSeat::new("data-explain-cards-open", Some("devices".into())).expect("valid explain opener seat"),
            ]))
            (Button {
                aria_pressed: Some(false),
                ..button("Anonymize", ButtonTone::Accent, vec![
                    part("anonymize"),
                    DataSeat::new("data-devices-anonymize", None).expect("valid device seat"),
                ])
            })
        }),
        tabs: vec![
            tab("devices", "Devices", vec![
                xenia_kit::explain_card!("tile-grid", "Your devices", "Each tile is one device your HomeServer knows.", Does, "The dot shows if it is here now, and the big number is its place on your network."),
                xenia_kit::explain_card!("device-pin", "Pinned or passing through", "A solid tile always gets the same number.", Put, "A dashed tile is here on a borrowed number; press Claim to pin it."),
                xenia_kit::explain_card!("device-tile", "The front door", "Open a tile to manage that device.", Does, "Your HomeServer is the front door: each device is let out to the internet, kept home, or let out only to places you list."),
                xenia_kit::explain_card!("anonymize", "Anonymize", "Hides names and numbers on this screen so you can show it to someone.", Limit, "Nothing on your network changes."),
            ], html! { div data-scaffold-slot="identity-roster" data-scaffold-placeholder="network device roster" { div data-devices-tiles { (xenia_kit::ux::Skeleton::new("devices", "1").expect("valid skeleton").with_children(vec![xenia_kit::ux::SkeletonChild::Line(xenia_kit::ux::SkeletonLine::Full)])) } } }),
            tab("numbers", "Numbers", vec![
                xenia_kit::explain_card!("network-strip", "The ticket counter", "Your HomeServer is a deli counter for your network.", Does, "Every device that walks in takes a numbered ticket, and that number is how it is found."),
                xenia_kit::explain_card!("reserved", "Reserved", "The first tickets are set aside for devices you pinned.", Does, "Each gets the same number every visit, like a regular with a standing order."),
                xenia_kit::explain_card!("lease", "Lease pool", "Everyone else pulls the next ticket off the roll, such as a guest's phone.", Limit, "They may get a different number next visit."),
                xenia_kit::explain_card!("range-row", "The roll", "The roll has 254 tickets and no more.", Does, "The slider moves the line between tickets set aside and tickets on the roll."),
            ], html! { p data-devices-view-error role="alert" hidden {}
                    span hidden data-scaffold-slot="dhcp-statistics" data-scaffold-placeholder="DHCP statistics" data-scaffold-state="ready" {}
                    div data-scaffold-slot="dhcp-pool-boundary" data-scaffold-placeholder="DHCP pool boundary" data-scaffold-state="ready" {
                        div data-network-overview hidden {
                            p data-network-summary {}
                            (strip.render())
                            p data-network-home {}
                        }
                        template data-network-mark-template { (mark_example.render()) }
                        (range_row.render())
                    }
            }),
            tab("ad-blocking", "Ad blocking", vec![
                xenia_kit::explain_card!("adblock-switch", "Blocked callers", "Pages call out to ad and tracking companies as they load.", Does, "With this on, your HomeServer keeps a blocked-callers list and those calls never connect, for every device at home."),
                xenia_kit::explain_card!("blocklists", "The lists", "A list is a catalog of ad sites, kept by people outside your home.", Put, "Add one for stronger blocking, or remove one if a site you need stops working."),
                xenia_kit::explain_card!("update-lists", "Keeping them fresh", "New ad sites appear every day.", Does, "Your HomeServer fetches fresh lists with each update, and Update now fetches them at once."),
            ], html! { p data-devices-view-error role="alert" hidden {} (adblock) }),
            tab("resolver", "Resolver", vec![
                xenia_kit::explain_card!("resolver-group", "Looking up a site", "Devices reach a website by its number, not its name.", Does, "Your HomeServer looks the number up, like a contact list that turns a name into a phone number."),
                xenia_kit::explain_card!("resolver-choices", "Resolver", "When your HomeServer does not know a number, it asks a directory service.", Put, "The one you pick here is who it asks."),
                xenia_kit::explain_card!("encrypted-dns", "Encrypted DNS", "This seals the question in an envelope.", Does, "Your internet company carries it but cannot read which site was asked for."),
            ], html! { p data-devices-view-error role="alert" hidden {} (resolver)
                div class="dns-status-line" role="status" { span data-dns-service-status { "Unbound unavailable · Resolver unavailable · encryption unavailable" } span data-dns-state aria-live="polite" {} }
            }),
            tab("names", "Names", vec![
                xenia_kit::explain_card!("names-table", "Local names", "A local name is a contact you saved: a short name for something at home.", Does, "Ask for the name and your HomeServer answers with its number."),
                xenia_kit::explain_card!("built-in-badge", "Built in", "These contacts came with your HomeServer, for its own apps.", Limit, "They are not changed from here, so those apps keep opening."),
                xenia_kit::explain_card!("nickname-badge", "Your devices", "A device gets its name from its own tile.", Put, "Open the tile on the Devices view, then Name, and type a short name such as office-printer."),
            ], html! {
                p { "Names that are not one device's own. Built-in names are kept by your HomeServer for its own apps so they keep working. None of these are changed from here." }
                div data-devices-built-in-names { (names_empty.render()) }
            }),
        ], ..Default::default()
    };
    html! {
        section class="pane" id="pane-devices" data-pane-panel="devices" data-view-panel="devices" data-admin-only-pane="true" data-scaffold-root data-guest-id="devices" data-scaffold-version="1" role="tabpanel" aria-label="Devices" {
            div class="devices-tablet" data-devices-tablet data-admin-only="true" data-admin-viewport="devices" {
                div class="dhcp-banner dhcp-banner--error" data-dhcp-error role="alert" hidden {}
                span hidden data-scaffold-slot="identity-boundary" data-scaffold-placeholder="network DHCP boundary" {}
                span hidden data-scaffold-slot="identity-leases" data-scaffold-placeholder="DHCP leases" {}
                span hidden data-scaffold-slot="identity-reservations" data-scaffold-placeholder="DHCP reservations" {}
                span hidden data-scaffold-slot="identity-dns" data-scaffold-placeholder="DNS records" {}
                span hidden data-scaffold-slot="identity-mutation" data-scaffold-placeholder="network change" {}
                (views.render())
            }
            template data-device-note-field { (xenia_kit::ux::EditableField {
                aria_label: Some("Device note".into()), seats: seat("data-device-note-inline"),
                ..Default::default()
            }) }
            template data-devices-view-retry-template { (button("Retry", ButtonTone::Secondary, seat("data-devices-view-retry"))) }
            template data-device-names-table { (names_table.render()) }
            template data-device-names-empty { (names_empty.render()) }
            template data-device-tile { (tiles.render()) }
            template data-device-sheet { (sheet.render()) }
            template data-device-rows { (rows.render()) }
            template data-device-row-dot-template { (xenia_kit::explain_dot!("Device", "A setting for this device.", Does, "This setting manages the device.")) }
            @for (name, tone) in [("primary", ButtonTone::Primary), ("secondary", ButtonTone::Secondary), ("danger", ButtonTone::Danger)] {
                template data-device-row-action-template=(name) { (button("", tone, vec![])) }
            }
            @for (name, tone) in [("secondary", ButtonTone::Secondary), ("danger", ButtonTone::Danger)] {
                template data-device-list-action-template=(name) { (button("", tone, vec![])) }
            }
            template data-device-ways { (ways.render()) }
            template data-device-health { (health.render()) }
            (devices_dialogs())
        }
    }.into_string()
}

fn devices_dialogs() -> maud::Markup {
    use maud::html;
    use xenia_kit::fragment::DataSeat;
    use xenia_kit::ux::{ActionRow, Button, ButtonTone, Dialog, DialogId, DialogSeats, DialogSize, Form, Input, Size};

    let seat = |name| vec![DataSeat::new(name, None).expect("valid Devices dialog seat")];
    let id = |name| DialogId::new(name).expect("valid Devices dialog id");
    let button = |text, tone, marker, modal_dismiss| Button {
        tone: Some(tone), size: Some(Size::Small), button_type: true, modal_dismiss,
        seats: seat(marker), ..Button::new(text)
    };
    let window = Dialog::new(id("devices-window"), "Device details", DialogSize::Medium, html! {})
        .with_seats(DialogSeats {
            dialog: seat("data-devices-window"),
            body: seat("data-devices-window-body"),
            close: seat("data-devices-close"),
            ..DialogSeats::default()
        });
    let sites = Dialog::new(id("devices-sites"), "Allowed websites", DialogSize::Medium, html! {
        p { "When this device is set to Allowed websites only, it can only reach the websites you list below. Everything else on the internet is blocked." }
        p data-devices-sites-error role="alert" hidden {}
        ul data-devices-sites-list {}
        (Form {
            seats: seat("data-devices-sites-form"),
            body: html! {
                div class="ui-inline-add-row" {
                    (Input { label: Some("Website address".into()), name: Some("site".into()),
                        placeholder: Some("example.com".into()), maxlength: Some(253), ..Input::default() })
                    (Button { tone: Some(ButtonTone::Secondary), size: Some(Size::Small), ..Button::new("Add") })
                }
            },
            ..Form::default()
        })
        p { "Helper domains: many websites load images or logins from a second domain. If an allowed site looks broken, add that helper domain too." }
        p { "Private Wi-Fi addresses: phones and tablets sometimes rotate their Wi-Fi address. If this device stops following its rule, re-apply it to the new entry or turn off Private Wi-Fi Address for your home network." }
        p { "Apps that skip home DNS: your HomeServer blocks apps that try to bypass your home's DNS rules, though apps connecting straight to a raw IP address can still bypass a website list." }
    }).with_seats(DialogSeats { dialog: seat("data-devices-sites"), ..DialogSeats::default() })
        .with_action_row(ActionRow::new(
            Button { size: Some(Size::Medium), ..button("Cancel", ButtonTone::Secondary, "data-devices-sites-cancel", true) },
            Button { size: Some(Size::Medium), ..button("Save", ButtonTone::Primary, "data-devices-sites-save", false) },
        ));
    let confirm = Dialog {
        actions: Some(html! {
            (button("Cancel", ButtonTone::Secondary, "data-devices-confirm-cancel", true))
            (button("Save", ButtonTone::Primary, "data-devices-confirm-save", false))
            (button("Unpin", ButtonTone::Danger, "data-devices-confirm-unpin", false))
            (button("Forget", ButtonTone::Primary, "data-devices-confirm-forget", false))
        }),
        ..Dialog::new(id("devices-confirm"), "Confirm device change", DialogSize::Small, html! {
            div data-devices-confirm-body {
                p data-devices-confirm-words {}
                (Input { label: Some("Saved number".into()), name: Some("ip".into()), ..Input::default() })
                (Input { label: Some("Name".into()), name: Some("name".into()), ..Input::default() })
                p data-devices-name-error role="alert" hidden {}
                ul data-devices-names-list hidden {}
            }
        }).with_seats(DialogSeats { dialog: seat("data-devices-confirm"), ..DialogSeats::default() })
    };
    // Follow opening order: Sites and Confirm can sit above the device window.
    html! { (window) (sites) (confirm) }
}

fn portal_kind_dot(url: Option<&str>, pointer: bool) -> String {
    use maud::Render;
    use xenia_kit::explain::{Dot, ExplainId, Pointer, Second};
    let dot = Dot::new("Kind", "Tells your HomeServer whether this is a bookmark or an app running on the HomeServer itself.", Second::Does("Choose Just a link unless you want the tile to show live service status and restart controls."));
    let dot = if pointer { dot.pointer(Pointer { id: ExplainId::new("portal-kind").expect("valid explain id"), page: "admin/portals.md", about: "adding or removing a portal", url }) } else { dot };
    dot.render().0
}

fn portal_kind_choice() -> String {
    use maud::Render;
    use xenia_kit::composite::{Choice, ChoiceOption};
    let options = [
        ("link", "fa-link", "Just a link", "A simple bookmark that opens the web address with no background service to monitor.", true),
        ("systemd", "fa-cog", "App on this box", "A service running on your HomeServer that can be checked, started, and restarted from this tile.", false),
        ("script", "fa-scroll", "Script-started", "Launched by a startup script rather than a managed service; resetting it requires restarting the HomeServer.", false),
    ].into_iter().map(|(value, icon, title, line, checked)| ChoiceOption {
        value: value.into(), icon: icon.into(), title: title.into(), line: line.into(), checked,
        ..ChoiceOption::default()
    }).collect();
    Choice { name: "type".into(), label: "Kind".into(), options, ..Choice::default() }.render().0
}

fn portal_more_options() -> String {
    use maud::{html, Render};
    use xenia_kit::{composite::CollapsibleBubble, fragment::DataSeat, ux::Input};
    let body = html! {
        div class="form-group" {
            label for="portal-services" { "Programs that run it" (xenia_kit::explain_dot!("Programs that run it", "The background service names on your HomeServer that power this app, like jellyfin.", Put, "Separate multiple names with commas.", Limit, "The tile checks whether those services are running.")) }
            (Input {
                id: Some("portal-services".into()),
                name: Some("services".into()),
                kind: Some("text".into()),
                placeholder: Some("jellyfin".into()),
                ..Input::default()
            })
            span class="error-text" data-portal-error-for="services" hidden {}
        }
        div class="form-group" {
            label for="portal-port" { "Port" (xenia_kit::explain_dot!("Port", "The network port number this app listens on, like 8096.", Put, "Enter a number from 1 to 65535.")) }
            (Input {
                id: Some("portal-port".into()),
                name: Some("port".into()),
                kind: Some("number".into()),
                min: Some("1".into()),
                max: Some("65535".into()),
                placeholder: Some("8096".into()),
                ..Input::default()
            })
            span class="error-text" data-portal-error-for="port" hidden {}
        }
    };
    CollapsibleBubble { title: "More options".into(), line: "Programs and port".into(), open: false,
        seats: vec![DataSeat::new("data-portal-service-fields", None).expect("valid portal seat")], body, ..Default::default() }.render().0
}

fn dns_settings() -> (maud::Markup, maud::Markup) {
    use maud::{html, Render};
    use xenia_kit::{composite::{Choice, ChoiceOption, PaneFrame, PaneTone}, fragment::DataSeat, ux::{Button, ButtonTone, Input, Size, Toggle}};

    let seat = |name| DataSeat::new(name, None).expect("valid DNS control seat");
    let part = |name: &str| DataSeat::new("data-explain-part", Some(name.into())).expect("valid DNS explain part");
    let control_seats = |name| vec![seat(name), seat("data-dns-resolver-control")];
    let action = |text, tone, marker, explain: Option<&str>| Button {
        tone: Some(tone),
        button_type: true,
        disabled: true,
        seats: control_seats(marker).into_iter().chain(explain.map(part)).collect(),
        ..Button::new(text)
    };
    let custom_address = || Input {
        size: Some(Size::Medium),
        disabled: true,
        seats: control_seats("data-dns-upstream-custom-addresses"),
        ..Input::default()
    };

    let adblock = html! {
        section class="dns-group dns-adblock-section" {
            div class="dns-group-heading" {
                div class="dns-label" {
                    (xenia_kit::explain_dot!("Ad blocking", "When ad blocking is on, your HomeServer refuses lookups for known ad, tracking and malware sites.", Does, "Those sites never load on any device here: phones, TVs and computers alike, with nothing to install."))
                }
                (Toggle {
                    aria_label: Some("Ad blocking".into()),
                    size: Some(Size::Medium),
                    disabled: true,
                    seats: vec![part("adblock-switch")],
                    input_seats: control_seats("data-dns-adblock"),
                    ..Toggle::default()
                })
            }
            div class="dns-help-text" {
                (xenia_kit::explain_line!("Ad blocking lists", "Each list below is a catalog of sites to refuse, refreshed with each update.", Put, "Add more for stronger blocking, or remove one if a site you need stops working."))
            }
            div class="dns-detail-line" {
                span data-dns-blocklist-status { "Blocklist unavailable" }
                (action("Update now", ButtonTone::Secondary, "data-dns-blocklist-update", Some("update-lists")))
            }
            div class="dns-blocklist-sources" data-dns-blocklist-sources data-explain-part="blocklists" {}
            div class="dns-blocklist-presets" data-dns-blocklist-presets {}
            template data-dns-source-remove-template {
                (Button {
                    tone: Some(ButtonTone::Danger),
                    size: Some(Size::Small),
                    button_type: true,
                    seats: vec![seat("data-dns-resolver-control")],
                    ..Button::new("Remove")
                })
            }
            template data-dns-preset-button-template {
                (Button {
                    tone: Some(ButtonTone::Secondary),
                    size: Some(Size::Small),
                    button_type: true,
                    seats: vec![seat("data-dns-resolver-control")],
                    ..Button::default()
                })
            }
            div class="dns-blocklist-add" {
                label for="dns-blocklist-url" { "Blocklist URL" }
                (Input {
                    id: Some("dns-blocklist-url".into()),
                    kind: Some("url".into()),
                    size: Some(Size::Medium),
                    placeholder: Some("https://example.com/blocklist.txt".into()),
                    disabled: true,
                    seats: control_seats("data-dns-blocklist-url"),
                    ..Input::default()
                })
                (action("Add", ButtonTone::Secondary, "data-dns-blocklist-add", None))
            }
            p data-dns-adblock-state role="status" aria-live="polite" {}
        }
    };

    // Attach the cards to the resolver heading and the first row, not the whole list.
    let resolver = html! {
        section class="dns-group dns-resolver-section" {
            div class="dns-label" data-explain-part="resolver-group" {
                (xenia_kit::explain_dot!("Resolver", "When a device in your home asks for a website, your HomeServer looks up where it lives by asking a resolver on the internet.", Does, "We chose Quad9 for you; you can pick another here."))
            }
            div data-scaffold-slot="dns-resolver" data-scaffold-placeholder="resolver settings" {
                div class="ui-upstream-resolver" data-dns-upstream-control {
                    (Choice { name: "dns-resolver".into(), label: "Resolver".into(), inline: true,
                        options: vec![
                            ChoiceOption { value: "quad9".into(), title: "Quad9".into(), line: "9.9.9.9 · 149.112.112.112".into(), disabled: true, seats: vec![part("resolver-choices")], input_seats: control_seats("data-dns-upstream-provider"), trailing: Some(xenia_kit::explain_dot!("Quad9", "A nonprofit resolver that never records your home's address and checks that each answer is genuine.", Does, "It refuses known malware and phishing sites before they load, and it is the one we chose for you.").align_end().render()), ..Default::default() },
                            ChoiceOption { value: "cloudflare-family".into(), title: "Family safe".into(), line: "1.1.1.3 · 1.0.0.3".into(), disabled: true, input_seats: control_seats("data-dns-upstream-provider"), trailing: Some(xenia_kit::explain_dot!("Family safe", "Blocks adult sites as well as malware for every device in your home, with nothing to install on the kids' tablets.", Does, "It is run by Cloudflare.", Limit, "A device using its own secure DNS or a VPN can get around it.").align_end().render()), ..Default::default() },
                            ChoiceOption { value: "cloudflare".into(), title: "Cloudflare".into(), line: "1.1.1.1 · 1.0.0.1".into(), disabled: true, input_seats: control_seats("data-dns-upstream-provider"), trailing: Some(xenia_kit::explain_dot!("Cloudflare", "A very fast, privacy-minded resolver run by Cloudflare.", Limit, "It adds no protection: harmful sites answer like any other.").align_end().render()), ..Default::default() },
                            ChoiceOption { value: "google".into(), title: "Google".into(), line: "8.8.8.8 · 8.8.4.4".into(), disabled: true, input_seats: control_seats("data-dns-upstream-provider"), trailing: Some(xenia_kit::explain_dot!("Google", "A fast, reliable resolver run by Google.", Limit, "Google keeps short-term logs of lookups, and it adds no protection.").align_end().render()), ..Default::default() },
                            ChoiceOption { value: "custom".into(), title: "Custom…".into(), disabled: true, input_seats: control_seats("data-dns-upstream-custom-toggle"), trailing: Some(xenia_kit::explain_dot!("Custom", "Use any resolver you trust by typing its two addresses.", Put, "Type the first address, then the second, then press Save resolver.").align_end().render()), ..Default::default() },
                        ], ..Default::default() })
                    div class="dns-custom-addresses" data-dns-upstream-custom hidden {
                        label { "First address" (custom_address()) }
                        label { "Second address" (custom_address()) }
                    }
                    div class="dns-encryption" {
                        (xenia_kit::explain_dot!("Encrypted DNS", "Seals every lookup that leaves your home, so your internet company can't read what your home looks up.", Limit, "It does not hide which servers your devices connect to afterward."))
                        (Toggle {
                            label: Some("Encrypted DNS".into()),
                            label_before: true,
                            size: Some(Size::Medium),
                            disabled: true,
                            seats: vec![part("encrypted-dns")],
                            input_seats: control_seats("data-dns-dot"),
                            ..Toggle::default()
                        })
                    }
                    (xenia_kit::explain_line!("Secure DNS and blocking", "A browser or device that uses its own secure DNS goes around this blocking.", Put, "To keep blocking on that device, turn its secure DNS off."))
                    div class="dns-actions" {
                        (action("Cancel", ButtonTone::Secondary, "data-dns-upstream-cancel", None))
                        (action("Save resolver", ButtonTone::Primary, "data-dns-upstream-save", None))
                    }
                }
            }
        }
    };

    (PaneFrame { tone: PaneTone::Success, body: adblock, ..Default::default() }.render(),
     PaneFrame { tone: PaneTone::Accent, body: resolver, ..Default::default() }.render())
}


fn render_backups_explainers(document: &str) -> String {
    document
        .replace("__BACKUPS_BOX_EXPLAIN__", &maud::Render::render(&xenia_kit::explain_dot!("In this box", "Your main drive holds your files, and the backup drive beside it is a full copy of it.", Limit, "A file leaves the copy only when you deleted it on purpose, and a copy cut short deletes nothing.")).0)
        .replace("__BACKUPS_PAIR_EXPLAIN__", &maud::Render::render(&xenia_kit::explain_dot!("Add a drive in another room", "Plug a USB drive into a HomeTV or HomeSI on your network, then choose it here.", Does, "Copies mirror to it automatically so one lost room does not take every copy.")).0)
        .replace("__BACKUPS_AWAY_EXPLAIN__", &maud::Render::render(&xenia_kit::explain_dot!("Away from home", "A copy kept with a storage provider, in case the whole box is lost.", Does, "It is locked on this box before anything leaves, so the provider never sees your files.", Limit, "The password printed on your HomeServer opens it on a new box.")).0)
        .replace("__BACKUPS_ROOM_EMPTY__", &maud::Render::render(&xenia_kit::explain_empty!("No drive in another room yet.", "Press Add a drive in another room to put a copy there.")).0)
}

fn add_tab_modal() -> String {
    use maud::{html, Render};
    use xenia_kit::{
        composite::{
            CardNote, CollapsibleBubble, EmptyState, ManagedRow, ManagedRowLink, ManagedRowSeats, ManagedRows, SubTab,
            SubTabs, Switch,
        },
        fragment::DataSeat,
        ux::{
            ActionRow, Button, ButtonTone, Card, CardBody, Dialog, DialogId,
            DialogSeats, DialogSize, Form, Input, Size, TextBox, TextBoxKind,
        },
    };
    let seat = |name| vec![DataSeat::new(name, None).expect("valid add-tab seat")];
    let form = |name, body| Form {
        class: Some("portal-form".into()),
        body,
        seats: seat(name),
        ..Form::default()
    };
    let assistant = CollapsibleBubble {
        title: "Want to build your own tab?".into(),
        line: "Prompt for your AI assistant".into(),
        open: false,
        seats: seat("data-add-tab-assistant"),
        body: html! {
            div class="portal-form" {
                (TextBox {
                    kind: TextBoxKind::Code,
                    title: Some("Prompt to copy".into()),
                    content: "Follow this HomeServer's tab-building guide, publish its first release to this HomeServer's Git server, and give me the repository link so I can add it here.\n\nBuild a custom HomeServer tab that shows ".into(),
                    copy_label: Some("Copy".into()),
                    copy_seats: seat("data-tab-copy"),
                    seats: seat("data-tab-request"),
                    ..TextBox::default()
                })
                span data-tab-guide {}
            }
        },
        ..Default::default()
    };
    let visibility = Switch {
        label: "Admin-only tab".into(),
        description: Some("Hide this tab unless someone unlocks Admin Mode with the PIN.".into()),
        name: Some("adminOnly".into()),
        seats: seat("data-add-tab-admin-only"),
        ..Switch::default()
    };
    let install = Card {
        header: Some("Install a custom tab".into()),
        body: CardBody::Markup(html! {
            p { "Add a new page to your HomeServer, built from code in a Git repository. After that, whenever new code is merged into its main branch, your HomeServer rebuilds it and the tab updates on its own." }
            (form("data-made-tab-form", html! {
                div class="form-group" {
                    label for="tab-repo" {
                        "Git repository link"
                        (xenia_kit::explain_dot!("Git repository link", "The Git address where this tab's code lives on your HomeServer's Git server.", Does, "Only add repositories you or someone you trust can change — merges to main update this tab automatically."))
                    }
                    (Input {
                        id: Some("tab-repo".into()),
                        name: Some("repo".into()),
                        kind: Some("text".into()),
                        required: true,
                        placeholder: Some("https://git.home.arpa/you/my-tab".into()),
                        ..Input::default()
                    })
                    (CardNote { body: html! { "Only add repositories you or someone you trust can change." }, ..CardNote::default() })
                }
                div data-tab-refusals aria-live="polite" {}
                (ActionRow::new(Button::dismiss("Cancel"), Button { tone: Some(ButtonTone::Primary), ..Button::new("Install tab") }))
            }))
            (assistant)
            (CardNote {
                body: html! {
                    "Custom tabs are built by your HomeServer's own "
                    a href="https://git.home.arpa/" target="_blank" rel="noopener noreferrer" { "Git server" }
                    " and "
                    a href="https://ci.home.arpa/" target="_blank" rel="noopener noreferrer" { "build server" }
                    ", which you can use for any project, not just tabs."
                },
                footer: true,
                ..CardNote::default()
            })
        }),
        ..Card::default()
    };
    let connect = Card {
        header: Some("Embed an existing web app".into()),
        body: CardBody::Markup(html! {
            p { "Show a web app already running on your home network (like Jellyfin or Home Assistant) inside a tab here. Nothing new is installed." }
            (form("data-cartridge-add-form", html! {
                div class="form-group" {
                    label for="tab-title" {
                        "Name"
                        (xenia_kit::explain_dot!("Name", "The label shown on the tab bar.", Limit, "Up to 80 characters."))
                    }
                    (Input {
                        id: Some("tab-title".into()),
                        name: Some("title".into()),
                        kind: Some("text".into()),
                        required: true,
                        maxlength: Some(80),
                        placeholder: Some("Media Server".into()),
                        ..Input::default()
                    })
                }
                div class="form-group" {
                    label for="tab-url" {
                        "Web address"
                        (xenia_kit::explain_dot!("Web address", "The full address you normally open in your browser, like http://home.arpa:8096/web/.", Limit, "Include http:// or https:// and any port number."))
                    }
                    (Input {
                        id: Some("tab-url".into()),
                        name: Some("url".into()),
                        kind: Some("url".into()),
                        required: true,
                        placeholder: Some("http://home.arpa:8096/web/".into()),
                        ..Input::default()
                    })
                }
                (ActionRow::new(Button::dismiss("Cancel"), Button { tone: Some(ButtonTone::Primary), ..Button::new("Add web app") }))
            }))
        }),
        ..Card::default()
    };
    let tabs = SubTabs {
        scope: "add-tab".into(),
        label: "Additional tabs".into(),
        depth: 1,
        selected: Some("list".into()),
        tabs: vec![
            SubTab {
                id: "list".into(),
                label: "Installed".into(),
                content: html! {
                    p class="add-tab-overview__desc" { "Add extra tabs to your HomeServer's top navigation bar — either custom tabs built from a Git repository (rebuilt automatically whenever code is merged to main) or web apps already running on your home network." }
                    (ManagedRows {
                        label: "Loaded tabs".into(),
                        rows: vec![],
                        seats: seat("data-cartridge-management-list"),
                    })
                    p data-tab-list-status role="status" aria-live="polite" hidden {}
                    template data-add-tab-row-template {
                        (ManagedRow {
                            name: String::new(),
                            source: None,
                            source_links: vec![],
                            action: Button {
                                tone: Some(ButtonTone::Secondary),
                                size: Some(Size::Small),
                                button_type: true,
                                ..Button::new("Remove")
                            },
                            seats: ManagedRowSeats {
                                row: seat("data-add-tab-row"),
                                name: seat("data-add-tab-row-name"),
                                source: seat("data-add-tab-row-source"),
                                action: seat("data-cartridge-remove"),
                            },
                        })
                    }
                    template data-add-tab-row-linked-template {
                        (ManagedRow {
                            name: String::new(),
                            source: Some("Built from main".into()),
                            source_links: vec![
                                ManagedRowLink { label: "View code".into(), href: "https://git.home.arpa/".into(), new_tab: true },
                                ManagedRowLink { label: "View build".into(), href: "https://ci.home.arpa/".into(), new_tab: true },
                            ],
                            action: Button {
                                tone: Some(ButtonTone::Secondary),
                                size: Some(Size::Small),
                                button_type: true,
                                ..Button::new("Remove")
                            },
                            seats: ManagedRowSeats {
                                row: seat("data-add-tab-row"),
                                name: seat("data-add-tab-row-name"),
                                source: seat("data-add-tab-row-source"),
                                action: seat("data-cartridge-remove"),
                            },
                        })
                    }
                    template data-add-tab-empty-template {
                        li { (EmptyState { title: "No additional tabs yet.".into(), ..EmptyState::default() }) }
                    }
                },
                ..SubTab::default()
            },
            SubTab {
                id: "add".into(),
                label: "Add a tab".into(),
                content: html! {
                    div class="ui-global-setting" { (visibility) }
                    div class="ui-stacked-cards" { (install) (connect) }
                },
                ..SubTab::default()
            },
        ],
        ..SubTabs::default()
    };
    Dialog {
        close_label: "Close Additional tabs dialog".into(),
        seats: DialogSeats {
            dialog: seat("data-add-tab-modal"),
            close: seat("data-add-tab-modal-close"),
            ..DialogSeats::default()
        },
        ..Dialog::new(
            DialogId::new("add-tab-modal").expect("static add-tab dialog id"),
            "Additional tabs",
            DialogSize::Medium,
            tabs.render(),
        )
    }.render().into_string()
}

fn headless_disconnect_pane() -> String {
    use maud::Render;
    use xenia_kit::composite::{HeadlessDisconnect, HeadlessDisconnectSeats};
    use xenia_kit::fragment::DataSeat;

    HeadlessDisconnect {
        logo: Some(maud::PreEscaped(xenia_kit::style::CORONATIO_FAVICON_SVG.into())),
        message: "You have been disconnected due to inactivity.".into(),
        action_label: "Reload Page".into(),
        footnote: Some("Product of HOMESERVER LLC".into()),
        seats: HeadlessDisconnectSeats {
            root: vec![DataSeat::new("data-crown-headless-viewport", None).expect("static seat")],
            button: vec![DataSeat::new("data-crown-headless-reload", None).expect("static seat")],
        },
    }
    .render()
    .into_string()
}

fn build_crown_shell_source(session: Session) -> String {
    let nav = render_plan_tabbar(session);
    let shell = [
        shell_document_1().to_string(),
        shell_ux_css(),
        shell_document_2().to_string(),
        shell_document_3().to_string(),
        shell_document_4().to_string(),
        shell_document_4_tail().to_string(),
    ]
    .concat();
    shell
        .replace("__PANE_STRUCTURE_OWNER__", shell_pane_structure_owner_client())
        .replace("__NATIVE_HTMX_OWNER__", shell_native_htmx_owner_client())
        .replace("__IMMORTAL_FLOOR_OWNER__", shell_immortal_floor_owner_client())
        .replace("__LINKER_CLIENT__", shell_linker_client())
        .replace("__NAV__", &nav)
        .replace("__INDICATOR_SPINE__", &render_indicator_strip(session))
        .replace("__INDICATOR_MODAL_REGISTRY__", &render_indicator_modal_registry(session))
        .replace("__UPLOAD_TREE_FRAGMENT__", render_upload_tree_placeholder())
        .replace("__STATS_ELEMENTS_FRAGMENT__", &render_stats_elements_fragment(session))
        .replace("__HEADLESS_DISCONNECT_PANE__", &headless_disconnect_pane())
        .replace("__UPDATE_MANAGER_CLIENT__", include_str!("update-manager-client.js"))
        .replace("__EXPLAIN_CLIENT__", xenia_kit::style::EXPLAIN_SCRIPT)
        .replace("__CHOICE_CLIENT__", xenia_kit::style::CHOICE_SCRIPT)
        .replace("__FOLDER_PICKER_CLIENT__", xenia_kit::style::FOLDER_PICKER_SCRIPT)
        .replace("__SCHEDULE_MODAL_CLIENT__", xenia_kit::style::SCHEDULE_MODAL_SCRIPT)
        .replace("__TABLE_SORT_CLIENT__", xenia_kit::style::TABLE_SORT_SCRIPT)
        .replace("__MODAL_DISMISS_CLIENT__", xenia_kit::style::MODAL_DISMISS_SCRIPT)
        .replace("__DHCP_CLIENT__", shell_dhcp_client())
        .replace("__UNBOUND_CLIENT__", shell_unbound_client())
        .replace(
            "__DEVICES_CLIENT__",
            &format!("{}{}", shell_backblaze_client(), shell_devices_client()),
        )
        .replace("__DEVICES_PANE__", &devices_pane())
        .replace("__PORTAL_NAME_DOT__", &maud::Render::render(&xenia_kit::explain_dot!("Name", "The title shown on this portal's tile.", Limit, "Pick something recognizable; each portal needs its own unique name.")).0)
        .replace("__PORTAL_DESCRIPTION_DOT__", &maud::Render::render(&xenia_kit::explain_dot!("Description", "A short note shown under the title on the portal tile.", Does, "Helps everyone in your household know what this tile opens.")).0)
        .replace("__PORTAL_ADDRESS_DOT__", &maud::Render::render(&xenia_kit::explain_dot!("Address", "The web address this tile opens, on your home network or on the web, like https://jellyfin.home.arpa.", Limit, "Always include http:// or https://.")).0)
        .replace("__PORTAL_KIND_DOT__", &portal_kind_dot(None, false))
        .replace("__PORTAL_KIND_CHOICE__", &portal_kind_choice())
        .replace("__PORTAL_MORE_OPTIONS__", &portal_more_options())
        .replace("__ADD_TAB_MODAL__", &add_tab_modal())
        .replace("__CARTRIDGE_PANES__", &render_cartridge_pane_hosts())
}

fn pane_fragment_range(shell: &str, pane: &str) -> Option<(usize, usize, usize)> {
    let id_attribute = format!("id=\"pane-{pane}\"");
    let mut search_from = 0usize;
    let (start, open_end) = loop {
        let relative = shell[search_from..].find("<section")?;
        let candidate = search_from + relative;
        let after_name = candidate + "<section".len();
        if !shell.as_bytes().get(after_name).is_some_and(|byte| byte.is_ascii_whitespace() || *byte == b'>') {
            search_from = after_name;
            continue;
        }
        let end = shell[candidate..].find('>')? + candidate + 1;
        let opening = &shell[candidate..end];
        let exact_id = opening.match_indices(&id_attribute).any(|(offset, _)| {
            let before = offset.checked_sub(1).and_then(|at| opening.as_bytes().get(at));
            let after = opening.as_bytes().get(offset + id_attribute.len());
            before.is_some_and(|byte| byte.is_ascii_whitespace())
                && after.is_some_and(|byte| byte.is_ascii_whitespace() || *byte == b'>')
        });
        if exact_id { break (candidate, end); }
        search_from = end;
    };
    let mut cursor = start;
    let mut depth = 0usize;
    loop {
        let next_open = shell[cursor..].find("<section").map(|offset| cursor + offset);
        let next_close = shell[cursor..].find("</section>").map(|offset| cursor + offset);
        match (next_open, next_close) {
            (Some(open), Some(close)) if open < close => {
                depth += 1;
                cursor = open + "<section".len();
            }
            (_, Some(close)) if depth > 0 => {
                depth -= 1;
                cursor = close + "</section>".len();
                if depth == 0 { return Some((start, cursor, open_end)); }
            }
            _ => return None,
        }
    }
}

fn mark_patch_owned_pane(fragment: &mut String, id: &str) -> bool {
    let Some((_, _, open_end)) = pane_fragment_range(fragment, id) else { return false; };
    fragment.insert_str(open_end - 1, " data-admin-document-patch-owned=\"true\"");
    true
}

fn take_admin_panes(shell: &mut String) -> Vec<String> {
    ["backblaze", "linker", "devices"]
        .into_iter()
        .filter_map(|id| {
            let (start, end, _) = pane_fragment_range(shell, id)?;
            let mut fragment = shell[start..end].to_string();
            if !mark_patch_owned_pane(&mut fragment, id) { return None; }
            shell.replace_range(start..end, "");
            Some(fragment)
        })
        .collect()
}

fn render_admin_role_skeleton_templates(shell: &str, _session: Session) -> String {
    let stats_shell = shell_document_2().replace("__STATS_ELEMENTS_FRAGMENT__", &render_stats_elements_fragment(Session::Admin));
    ["upload", "stats"]
        .into_iter()
        .filter_map(|id| {
            let source = if id == "stats" { stats_shell.as_str() } else { shell };
            let (fragment_start, end, open_end) = pane_fragment_range(source, id)?;
            let inner = &source[open_end..end - "</section>".len()];
            Some(format!("<template data-admin-document-patch-owned=\"true\" data-native-role-skeleton=\"{id}\" data-role=\"admin\">{inner}</template>"))
                .filter(|_| end > fragment_start)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn remove_admin_only_pane_from_guest_shell(shell: String, pane: &str) -> String {
    let Some((start, end, _)) = pane_fragment_range(&shell, pane) else { return shell; };
    format!("{}{}", &shell[..start], &shell[end..])
}

fn opening_tag_name(tag: &str) -> &str {
    tag.strip_prefix('<')
        .unwrap_or(tag)
        .trim_start_matches('/')
        .split(|ch: char| ch.is_ascii_whitespace() || ch == '>' || ch == '/')
        .next()
        .unwrap_or("")
}

fn has_html_attribute(opening_tag: &str, name: &str) -> bool {
    opening_tag.match_indices(name).any(|(offset, _)| {
        let before = offset.checked_sub(1).and_then(|at| opening_tag.as_bytes().get(at));
        let after = opening_tag.as_bytes().get(offset + name.len());
        before.is_some_and(|byte| byte.is_ascii_whitespace())
            && after.is_some_and(|byte| byte.is_ascii_whitespace() || *byte == b'=' || *byte == b'/' || *byte == b'>')
    })
}

fn element_markup_end(source: &str, start: usize, opening_end: usize, name: &str) -> usize {
    if name.is_empty()
        || source[start..opening_end].trim_end().ends_with("/>")
        || ["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr"].contains(&name)
    {
        return opening_end;
    }
    let open = format!("<{name}");
    let close = format!("</{name}");
    let mut cursor = opening_end;
    let mut depth = 1usize;
    while cursor < source.len() {
        let next_open = source[cursor..].find(&open).map(|offset| cursor + offset);
        let next_close = source[cursor..].find(&close).map(|offset| cursor + offset);
        match (next_open, next_close) {
            (Some(open_at), Some(close_at)) if open_at < close_at => {
                let after_name = open_at + open.len();
                if source.as_bytes().get(after_name).is_some_and(|byte| byte.is_ascii_whitespace() || *byte == b'>') {
                    let end = source[after_name..].find('>').map(|offset| after_name + offset + 1).unwrap_or(source.len());
                    if !source[open_at..end].trim_end().ends_with("/>") { depth += 1; }
                    cursor = end;
                } else {
                    cursor = after_name;
                }
            }
            (_, Some(close_at)) => {
                let after_name = close_at + close.len();
                if source.as_bytes().get(after_name).is_some_and(|byte| byte.is_ascii_whitespace() || *byte == b'>') {
                    let end = source[after_name..].find('>').map(|offset| after_name + offset + 1).unwrap_or(source.len());
                    depth = depth.saturating_sub(1);
                    if depth == 0 { return end; }
                    cursor = end;
                } else {
                    cursor = after_name;
                }
            }
            _ => return source.len(),
        }
    }
    source.len()
}

fn remove_admin_only_markup_from_fragment(mut shell: String) -> String {
    let mut cursor = 0usize;
    while cursor < shell.len() {
        let Some(relative) = shell[cursor..].find('<') else { break; };
        let start = cursor + relative;
        if shell[start..].starts_with("<!--") {
            cursor = shell[start + 4..].find("-->").map(|offset| start + 4 + offset + 3).unwrap_or(shell.len());
            continue;
        }
        let Some(opening_end) = shell[start..].find('>').map(|offset| start + offset + 1) else { break; };
        let tag = &shell[start..opening_end];
        if tag.starts_with("</") || tag.starts_with("<!") || tag.starts_with("<?") {
            cursor = opening_end;
            continue;
        }
        let name = opening_tag_name(tag);
        if name == "script" || name == "style" {
            let close = format!("</{name}>");
            cursor = shell[opening_end..].find(&close).map(|offset| opening_end + offset + close.len()).unwrap_or(shell.len());
            continue;
        }
        if has_html_attribute(tag, "data-admin-only") {
            let end = element_markup_end(&shell, start, opening_end, name);
            shell.replace_range(start..end, "");
            cursor = start;
        } else {
            cursor = opening_end;
        }
    }
    shell
}

fn remove_admin_only_markup(mut shell: String) -> String {
    for pane in ["stats", "upload"] {
        let Some((start, end, _)) = pane_fragment_range(&shell, pane) else { continue; };
        let guest_projection = remove_admin_only_markup_from_fragment(shell[start..end].to_string());
        shell.replace_range(start..end, &guest_projection);
    }
    shell
}

fn render_upload_tree_placeholder() -> &'static str {
    r#"<div class="directory-tree-loading" data-upload-tree-read-status role="status" hx-get="/admit/upload/tree" hx-trigger="upload-tree-admitted" hx-target="closest [data-upload-tree]" hx-swap="innerHTML" hx-request='{"timeout":8000}'>Directory contents load after this view is admitted.<div class="ui-skeleton" aria-hidden="true"><span class="ui-skeleton__line"></span><span class="ui-skeleton__line ui-skeleton__line--medium"></span><span class="ui-skeleton__line ui-skeleton__line--short"></span><span class="ui-skeleton__block"></span></div></div>"#
}

fn render_crown_shell_for_session(session: Session) -> String {
    let mut shell = build_crown_shell_source(session);
    if session == Session::Guest {
        for id in ["admin", "backblaze", "linker", "devices"] {
            shell = remove_admin_only_pane_from_guest_shell(shell, id);
        }
        shell = remove_admin_only_markup(shell);
    } else {
        let role_templates = render_admin_role_skeleton_templates(&shell, session);
        let privileged_panes = take_admin_panes(&mut shell);
        let patch = assemble_admin_document_patch(privileged_panes, role_templates);
        shell = shell.replacen(
            "<div class=\"immortal-floor-guest-slot\" data-immortal-floor-layer=\"2\" data-slot-empty=\"true\">",
            &format!("<div class=\"immortal-floor-guest-slot\" data-immortal-floor-layer=\"2\" data-slot-empty=\"true\">{patch}"),
            1,
        );
    }
    remove_inline_chrome_script(shell)
}
