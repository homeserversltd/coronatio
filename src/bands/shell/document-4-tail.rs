use std::sync::OnceLock;
use super::render::drive_sheet_template;

pub(super) fn crown_drive_templates() -> &'static str {
    static TEMPLATES: OnceLock<String> = OnceLock::new();
    TEMPLATES.get_or_init(|| drive_lifecycle_templates() + &drive_sheet_template())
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
