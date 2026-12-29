use std::sync::Arc;
use crate::bands::caduceus_access::AttendanceCacheService;
use axum::extract::State;
use crate::bands::contracts::AppState;
use super::transport::caduceus_mutation_readback;
use super::{
    caduceus_http, caduceus_http_json_with_attendance_and_document,
    caduceus_http_json_with_attendance_and_document_timeout, CaduceusHttpReadback,
};
use axum::Json;
use axum::extract::{Form, Path};
use axum::http::{header, HeaderValue, Method, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use crate::bands::crown_law::{
    caduceus_admin_service_state, render_admin_service_card_result_html,
};
use crate::bands::mutation_authority::{
    admin_fragment_caduceus_json_request, admin_fragment_caduceus_request,
    admin_fragment_context_refusal, caduceus_actuate_json, caduceus_actuate_json_with_timeout,
    mutation_authority, mutation_refusal_readback, mutation_response_status, MutationAttendance,
    MutationRefusal, MutationRequestContext,
};
use crate::bands::router_readback::{
    admin_admission_refusal, expired_attendance_fragment_response,
};
use crate::bands::routes::{
    ADMIN_USER_KEYS_AUTO_UNLOCK, ADMIN_USER_KEYS_DELETE, ADMIN_USER_KEYS_PUT,
    ADMIN_USER_KEYS_SERVICE,
};
use crate::bands::shell::{face_stage_route_gate, CROWN_CONTENT_SECURITY_POLICY};
use crate::bands::surfaces::{
    transmission_keys_presence, TRANSMISSION_KEYS_READ_TARGET, TRANSMISSION_KEYS_REPLACE_TARGET,
};
use maud::html;
use serde::Deserialize;
use std::time::Duration;
use xenia_kit::ux::{Toast, ToastKind};

#[derive(Debug, Clone)]
pub(crate) struct AdminMutationResult {
    pub(crate) action: String,
    pub(crate) title: String,
    pub(crate) message: String,
    pub(crate) ok: bool,
    pub(crate) first_missing_signal: String,
}


fn admin_membrane_refusal_fragment(surface: &str, first_missing_signal: &str) -> String {
    html! {
        div class="update-status-container error" data-admin-membrane-refusal="true"
            data-cartridge-fault-kind=(first_missing_signal) data-og-affordance="toast-mapped-to-result-strip" {
            strong { "Enter Admin Mode" }
            span { (surface) }
            code { (first_missing_signal) }
        }
    }.into_string()
}

fn admin_html_fragment_response(status: StatusCode, body: String) -> Response {
    let mut response = (status, Html(body)).into_response();
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(CROWN_CONTENT_SECURITY_POLICY));
    response
}

fn admin_fragment_with_toast(fragment: String, kind: ToastKind, message: &str) -> String {
    use maud::PreEscaped;
    html! { (PreEscaped(fragment)) (Toast::new(kind, message)) }.into_string()
}

const KEYMAN_USER_KEYS_LIST: &str = "/api/v1/storage/keyman-vault/list-the-user-managed-keys-in-the-secrets-register";
const KEYMAN_USER_KEYS_PUT: &str = "/api/v1/storage/keyman-vault/set-a-named-value-into-the-keyman-vault-with-an-optional-about-note";
const KEYMAN_USER_KEYS_DELETE: &str = "/api/v1/storage/keyman-vault/delete-a-user-managed-key-from-the-keyman-vault-and-secrets-register";
const VAULT_AUTO_UNLOCK_POSTURE: &str = "/api/v1/storage/vault-unlock/set-vault-auto-unlock-posture-on-or-off";

pub(crate) async fn admin_user_keys_attendance_gate(
    State(state): State<AppState>,
    mut request: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    if let Some(response) = admin_admission_refusal(&state.attendance_cache, request.headers()).await { return response; }
    let context = MutationRequestContext::attended_document_from_headers(request.headers());
    if context.document.is_none() || context.attendance.is_none() {
        return StatusCode::NOT_FOUND.into_response();
    }
    match mutation_authority(&state.attendance_cache).authorize(&context).await {
        Ok(attendance) => {
            request.extensions_mut().insert(attendance);
            next.run(request).await
        }
        Err(refusal) if refusal.status == 401 => expired_attendance_fragment_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

#[derive(Deserialize)]
pub(crate) struct AdminUserKeyPut {
    name: String,
    about: Option<String>,
    value: String,
    value_verify: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct AdminUserKeyDelete {
    name: String,
}

#[derive(Deserialize)]
pub(crate) struct AdminVaultAutoUnlock {
    enabled: bool,
    passphrase: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct AdminServiceCredentials {
    service: String,
    username: String,
    password: String,
    password_verify: Option<String>,
}

fn valid_user_key_name(name: &str) -> bool {
    (1..=64).contains(&name.len()) && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

async fn admin_user_keys_call(
    attendance: &MutationAttendance,
    path: &str,
    payload: serde_json::Value,
    timeout_seconds: u64,
) -> CaduceusHttpReadback {
    caduceus_http_json_with_attendance_and_document_timeout(
        "POST", path, payload, Some(&attendance.proof), Some(&attendance.document),
        Duration::from_secs(timeout_seconds),
    ).await
}

pub(crate) async fn admin_user_keys_fragment_route(axum::Extension(attendance): axum::Extension<MutationAttendance>) -> Response {
    refresh_admin_user_keys(attendance, Ok(None)).await
}

pub(crate) async fn admin_user_keys_put_route(
    axum::Extension(attendance): axum::Extension<MutationAttendance>,
    form: Result<Form<AdminUserKeyPut>, axum::extract::rejection::FormRejection>,
) -> Response {
    let action = match form {
        Ok(Form(AdminUserKeyPut { name, about, value, value_verify })) if valid_user_key_name(&name) && !value.is_empty() => {
            let about = about.filter(|note| !note.trim().is_empty());
            if value_verify.as_deref().is_some_and(|verify| !verify.is_empty() && verify != value) {
                Err("Key values do not match.")
            } else if name.contains(&value) || about.as_deref().is_some_and(|note| note.contains(&value)) {
                Err("Keep the key value out of the name and public note.")
            } else {
                Ok(Some(AdminUserKeysAction::Put { name, about, value }))
            }
        }
        _ => Err("Enter a key name (letters, numbers and underscores only) and a value."),
    };
    refresh_admin_user_keys(attendance, action).await
}

pub(crate) async fn admin_user_keys_delete_route(
    axum::Extension(attendance): axum::Extension<MutationAttendance>,
    form: Result<Form<AdminUserKeyDelete>, axum::extract::rejection::FormRejection>,
) -> Response {
    let action = match form {
        Ok(Form(AdminUserKeyDelete { name })) if valid_user_key_name(&name) => Ok(Some(AdminUserKeysAction::Delete { name })),
        _ => Err("Choose a valid key name to delete."),
    };
    refresh_admin_user_keys(attendance, action).await
}

pub(crate) async fn admin_user_keys_service_route(
    axum::Extension(attendance): axum::Extension<MutationAttendance>,
    form: Result<Form<AdminServiceCredentials>, axum::extract::rejection::FormRejection>,
) -> Response {
    let action = match form {
        Ok(Form(credentials)) if matches!(credentials.service.as_str(), "pia" | "transmission")
            && !credentials.username.is_empty() && !credentials.password.is_empty() =>
        {
            if credentials.password_verify.as_deref().is_some_and(|verify| !verify.is_empty() && verify != credentials.password) {
                Err("Passwords do not match.")
            } else {
                Ok(Some(AdminUserKeysAction::Service(credentials)))
            }
        }
        _ => Err("Enter a username and password for PIA VPN or Transmission."),
    };
    refresh_admin_user_keys(attendance, action).await
}

pub(crate) async fn admin_user_keys_auto_unlock_route(
    axum::Extension(attendance): axum::Extension<MutationAttendance>,
    input: Result<Json<AdminVaultAutoUnlock>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let action = match input {
        Ok(Json(input)) if input.enabled => Ok(Some(AdminUserKeysAction::AutoUnlock { enabled: true, passphrase: None })),
        Ok(Json(input)) => Ok(Some(AdminUserKeysAction::AutoUnlock { enabled: false, passphrase: input.passphrase })),
        Err(_) => Err("Choose an auto-unlock setting."),
    };
    refresh_admin_user_keys(attendance, action).await
}

enum AdminUserKeysAction {
    Put { name: String, about: Option<String>, value: String },
    Delete { name: String },
    Service(AdminServiceCredentials),
    AutoUnlock { enabled: bool, passphrase: Option<String> },
}

impl AdminUserKeysAction {
    async fn status(self, attendance: &MutationAttendance) -> Result<&'static str, ()> {
        use serde_json::Value;
        // Allow the declared Caduceus deadlines to finish. Mutation replies are
        // never rendered, even when upstream returns diagnostic text.
        let (readback, success, unconfirmed) = match self {
            Self::Put { name, about, value } => (
                admin_user_keys_call(attendance, KEYMAN_USER_KEYS_PUT, serde_json::json!({"name": name, "about": about, "value": value}), 72).await,
                "Key saved.", "The vault did not confirm the save.",
            ),
            Self::Delete { name } => (
                admin_user_keys_call(attendance, KEYMAN_USER_KEYS_DELETE, serde_json::json!({"name": name}), 62).await,
                "Key deleted.", "The vault did not confirm the deletion.",
            ),
            Self::Service(AdminServiceCredentials { service, username, password, .. }) => {
                let success = if service == "pia" { "PIA VPN credentials updated." } else { "Transmission credentials updated." };
                let payload = serde_json::json!({"service": service, "username": username, "password": password});
                (admin_user_keys_call(attendance, TRANSMISSION_KEYS_REPLACE_TARGET, payload, 180).await,
                    success, "The service credential update could not be confirmed.")
            }
            Self::AutoUnlock { enabled, passphrase } => {
                match vault_auto_unlock_gate().await {
                    Some((Some(true), Some(_))) => {},
                    Some((Some(false), _)) => return Ok("The vault must be mounted first."),
                    _ => return Ok("The vault auto-unlock status is unavailable."),
                }
                let payload = if enabled { serde_json::json!({"enabled": true}) }
                    else if let Some(passphrase) = passphrase { serde_json::json!({"enabled": false, "passphrase": passphrase}) }
                    else { serde_json::json!({"enabled": false}) };
                let result = admin_user_keys_call(attendance, VAULT_AUTO_UNLOCK_POSTURE, payload, 120).await;
                if result.status == 401 { return Err(()); }
                if result.ok && (200..300).contains(&result.status)
                    && result.body.get("ok").and_then(Value::as_bool) == Some(true)
                    && result.body.get("success").and_then(Value::as_bool) == Some(true) {
                    return Ok(if enabled { "Vault auto-unlock enabled." } else { "Vault auto-unlock disabled." });
                }
                return Ok(match result.body.get("firstMissingSignal").and_then(Value::as_str) {
                    Some("vault-auto-decrypt-passphrase-required") => "Enter your current vault password to disable auto-unlock.",
                    Some("vault-auto-decrypt-passphrase-invalid") => "The current vault password was not accepted.",
                    Some("vault-must-be-mounted") => "The vault must be mounted first.",
                    _ => "The vault did not confirm the auto-unlock change.",
                });
            }
        };
        if readback.status == 401 { return Err(()); }
        Ok(if readback.ok && (200..300).contains(&readback.status) && readback.body.get("ok").and_then(|ok| ok.as_bool()) == Some(true) {
            success
        } else {
            unconfirmed
        })
    }
}

async fn vault_auto_unlock_gate() -> Option<(Option<bool>, Option<bool>)> {
    use serde_json::Value;
    let named = caduceus_http("POST", "/api/v1/appliance/exousia-attendance/status-vault-unlock-and-pin-required-in-one-read").await;
    let gate = if named.ok && (200..300).contains(&named.status) && named.body.pointer("/vault/mounted").and_then(Value::as_bool).is_some() {
        named
    } else {
        caduceus_http("GET", "/api/v1/access/gate").await
    };
    if !gate.ok || !(200..300).contains(&gate.status) || gate.body.pointer("/vault/readable").and_then(Value::as_bool) != Some(true) {
        return None;
    }
    Some((gate.body.pointer("/vault/mounted").and_then(Value::as_bool),
          gate.body.pointer("/vault/auto_decrypt_enabled").and_then(Value::as_bool)))
}

async fn refresh_admin_user_keys(
    attendance: MutationAttendance,
    action: Result<Option<AdminUserKeysAction>, &'static str>,
) -> Response {
    // Keep upstream reply fields out of load traces on this sensitive surface.
    let rendered: Result<(String, Option<(ToastKind, &'static str)>), ()> = async {
        let mut toast = None;
        let status = match action {
            Ok(Some(action)) => {
                let message = action.status(&attendance).await?;
                let kind = if admin_user_keys_status_success(message) { ToastKind::Success } else { ToastKind::Error };
                toast = Some((kind, message));
                Some(message)
            }
            Ok(None) => None,
            Err(message) => {
                toast = Some((ToastKind::Error, message));
                Some(message)
            }
        };
        let readback = admin_user_keys_call(&attendance, KEYMAN_USER_KEYS_LIST, serde_json::json!({}), 32).await;
        if readback.status == 401 { return Err(()); }
        let entries = (readback.ok && (200..300).contains(&readback.status))
            .then(|| readback.body.get("entries").and_then(serde_json::Value::as_array))
            .flatten();
        let service_keys = caduceus_http("POST", TRANSMISSION_KEYS_READ_TARGET).await;
        let presence = if service_keys.ok && (200..300).contains(&service_keys.status) {
            transmission_keys_presence(&service_keys.body)
        } else {
            (None, None)
        };
        Ok((render_admin_user_keys(entries.map(Vec::as_slice), presence, status, vault_auto_unlock_gate().await), toast))
    }.await;
    let (markup, toast) = match rendered { Ok(rendered) => rendered, Err(()) => return expired_attendance_fragment_response() };
    let markup = match toast {
        Some((kind, message)) => admin_fragment_with_toast(markup, kind, message),
        None => markup,
    };
    admin_html_fragment_response(StatusCode::OK, markup)
}

fn admin_user_keys_status_success(message: &str) -> bool {
    matches!(message, "Key saved." | "Key deleted." | "PIA VPN credentials updated." | "Transmission credentials updated." | "Vault auto-unlock enabled." | "Vault auto-unlock disabled.")
}

fn render_admin_user_keys(entries: Option<&[serde_json::Value]>, presence: (Option<bool>, Option<bool>), status: Option<&'static str>, vault: Option<(Option<bool>, Option<bool>)>) -> String {
    use maud::Render;
    use xenia_kit::fragment::DataSeat;
    use xenia_kit::keys_modal::{KeyDeleteAction, KeyEntry, KeyEntryState, KeyFormKind, KeyFormTarget, VaultAutoUnlockSection, VaultAutoUnlockState, YourKeysBody};
    use xenia_kit::ux::{Hx, Swap};

    let seat = |name| DataSeat::new(name, None).expect("static form seat");
    let hx = |path: &str| Hx {
        post: Some(path.into()), target: Some("#admin-user-keys-slot".into()),
        swap: Some(Swap::InnerHtml), ..Hx::default()
    };
    let target = |path: &str, submit: &str, fields: Vec<(String, String)>, marker| KeyFormTarget {
        action: Some(path.into()), hx: Some(hx(path)), hidden_fields: fields,
        submit_label: submit.into(), seats: vec![seat(marker)], ..KeyFormTarget::default()
    };
    let state = |present| match present {
        Some(true) => KeyEntryState::Set, Some(false) => KeyEntryState::Unset, None => KeyEntryState::Unavailable,
    };
    let service = |id: &str, label: &str, about: &str, submit: &str, present| KeyEntry {
        id: id.into(), label: label.into(), about: Some(about.into()), state: state(present),
        status_label: None, prompt: None,
        form_kind: KeyFormKind::Credentials {
            username_name: "username".into(), password_name: "password".into(),
            username_label: "New Username".into(), password_label: "New Password".into(),
            verify_label: "Verify New Password".into(),
        },
        form: target(ADMIN_USER_KEYS_SERVICE, submit, vec![("service".into(), id.into())], "data-admin-service-credentials"),
        delete: None, tile_seats: vec![],
    };
    let mut keys = vec![
        service("pia", "PIA VPN", "VPN tunnel login", "Update PIA Key", presence.0),
        service("transmission", "Transmission", "Web & RPC login", "Update Transmission", presence.1),
    ];
    if let Some(entries) = entries {
        for (i, entry) in entries.iter().enumerate() {
            // The producer omits this flag after filtering; reject explicit builtins.
            if !matches!(entry.get("builtin"), None | Some(serde_json::Value::Bool(false))) { continue; }
            let Some(name) = entry.get("name").and_then(|name| name.as_str()).filter(|name| valid_user_key_name(name)) else { continue; };
            let about = entry.get("about").and_then(|about| about.as_str()).unwrap_or_default();
            keys.push(KeyEntry {
                id: format!("user-{i}"), label: name.into(), about: Some(about.into()), state: KeyEntryState::Set,
                status_label: None, prompt: None,
                form_kind: KeyFormKind::SecretValue {
                    value_name: "value".into(), value_label: "New Key Value".into(),
                    verify_label: "Verify New Key Value".into(), minlength: None, maxlength: None,
                },
                form: target(ADMIN_USER_KEYS_PUT, "Update Key", vec![("name".into(), name.into()), ("about".into(), about.into())], "data-admin-user-key-put"),
                delete: Some(KeyDeleteAction {
                    label: "Delete".into(), confirm: Some(format!("Delete the key {name}?")),
                    action: Some(ADMIN_USER_KEYS_DELETE.into()), hx: Some(hx(ADMIN_USER_KEYS_DELETE)),
                    hidden_fields: vec![("name".into(), name.into())], seats: vec![seat("data-admin-user-key-delete")],
                    ..KeyDeleteAction::default()
                }),
                tile_seats: vec![],
            });
        }
    }
    let add = KeyEntry {
        id: "add".into(), label: "Add a key".into(), about: Some("Store a personal key for your scripts".into()),
        state: KeyEntryState::Unset, status_label: None,
        prompt: Some("Add a new key to your vault. If the name already exists, this replaces it.".into()),
        form_kind: KeyFormKind::AddKey { name_field: "name".into(), about_field: "about".into(), value_field: "value".into(), name_pattern: None },
        form: target(ADMIN_USER_KEYS_PUT, "Add Key", vec![], "data-admin-user-key-put"), delete: None, tile_seats: vec![],
    };
    let list_failed = entries.is_none();
    let status_message = status.or(if list_failed { Some("Your keys could not be listed. Close and reopen this window to try again.") } else { None });
    let status_error = status_message.is_some_and(|message| !admin_user_keys_status_success(message));
    let vault_state = match vault {
        Some((Some(false), _)) => VaultAutoUnlockState::Unmounted,
        Some((Some(true), Some(true))) => VaultAutoUnlockState::Enabled,
        Some((Some(true), Some(false))) => VaultAutoUnlockState::Disabled,
        _ => VaultAutoUnlockState::Unavailable,
    };
    let auto_form = |marker| KeyFormTarget {
        action: Some(ADMIN_USER_KEYS_AUTO_UNLOCK.into()), seats: vec![seat(marker)], ..KeyFormTarget::default()
    };
    YourKeysBody {
        blurb: "These are your appliance service credentials and personal vault keys. Values are never shown back to you.".into(),
        status_message: status_message.map(str::to_owned), status_error, entries: keys, add_entry: Some(add),
        vault_auto_unlock: Some(VaultAutoUnlockSection {
            state: vault_state, enable_form: Some(auto_form("data-vault-auto-unlock-enable")),
            disable_form: Some(auto_form("data-vault-auto-unlock-disable")), password_field: "passphrase".into(),
            ..VaultAutoUnlockSection::default()
        }), ..YourKeysBody::default()
    }.render().into_string()
}

const ADMIN_SSH_STATUS_PATH: &str = "/api/v1/settings/ssh/status";
const ADMIN_SAMBA_STATUS_PATH: &str = "/api/v1/settings/samba/status";
const ADMIN_SUDO_MODE_PATH: &str = "/api/v1/access/sudo/mode";
const ADMIN_SERVICE_ACTION_TIMEOUT: Duration = Duration::from_secs(120);

fn admin_service_status_target(toggle_id: &str) -> Option<&'static str> {
    match toggle_id {
        "ssh-password-authentication" | "ssh-service" => Some(ADMIN_SSH_STATUS_PATH),
        "samba-file-sharing" => Some(ADMIN_SAMBA_STATUS_PATH),
        "passwordless-sudo" => Some(ADMIN_SUDO_MODE_PATH),
        _ => None,
    }
}

fn admin_action_target(action_id: &str) -> Option<(&'static str, &'static str, &'static str, bool)> {
    match action_id {
        "restart" => Some(("Restart", "POST", "/api/v1/appliance/power/reboot", true)),
        "shutdown" => Some(("Shutdown", "POST", "/api/v1/appliance/power/poweroff", true)),
        "view-logs" => Some(("View Logs", "GET", "/api/admin/logs/homeserver", false)),
        _ => None,
    }
}

const ADMIN_LOG_PAGE_LIMIT: usize = 100;

fn admin_log_pagination(uri: &Uri) -> (usize, usize, Option<&'static str>) {
    let mut offset = 0;
    let mut limit = ADMIN_LOG_PAGE_LIMIT;
    let mut kind = None;
    for pair in uri.query().unwrap_or_default().split('&') {
        let Some((key, value)) = pair.split_once('=') else { continue; };
        match key {
            "offset" => offset = value.parse::<usize>().unwrap_or(0),
            "limit" => limit = value.parse::<usize>().unwrap_or(ADMIN_LOG_PAGE_LIMIT).clamp(1, 5000),
            "kind" => kind = match value {
                "change" => Some("change"), "access" => Some("access"), "state" => Some("state"),
                "fault" => Some("fault"), "run" => Some("run"), "step" => Some("step"), _ => None,
            },
            _ => {}
        }
    }
    (offset, limit, kind)
}

// Preserve the complete recorded row behind the activity disclosure.
fn admin_logs_page_fragment(readback: &CaduceusHttpReadback, level: Option<u64>, offset: usize, limit: usize, kind: Option<&str>) -> String {
    use xenia_kit::{composite::CollapsibleBubble, fragment::DataSeat, ux::{Badge, Button, ButtonTone, Cell, DialogId, Hx, Size, Swap, Table, Tone}};

    let rows = readback.body.get("rows").and_then(serde_json::Value::as_array);
    let total = readback.body.get("total_lines").and_then(serde_json::Value::as_u64).unwrap_or(0) as usize;
    let returned = rows.map_or(0, Vec::len);
    let previous = offset.saturating_sub(limit);
    let next = offset.saturating_add(returned);
    let detail = match level {
        Some(n @ 1..=5) => format!("{} ({n} of 5)", ["Basic", "Standard", "Detailed", "Verbose", "Everything"][(n - 1) as usize]),
        _ => "Unavailable".to_string(),
    };
    let kind_query = kind.map_or_else(String::new, |value| format!("&kind={value}"));
    let seat = |name, value: Option<String>| DataSeat::new(name, value).expect("static activity seat");
    let filters = [(None, "Everything"), (Some("fault"), "Problems"), (Some("change"), "Changes"),
        (Some("access"), "Sign-ins & access"), (Some("run"), "Updates & tasks"), (Some("state"), "Status")]
        .into_iter().map(|(filter, caption)| {
            let active = kind == filter;
            let suffix = filter.map_or_else(String::new, |value| format!("&kind={value}"));
            Button {
                tone: Some(if active { ButtonTone::Primary } else { ButtonTone::Secondary }),
                size: Some(Size::Small), button_type: true, aria_pressed: Some(active),
                hx: Hx { get: Some(format!("/admit/admin/action/view-logs?offset=0&limit={limit}{suffix}")),
                    target: Some("#admin-log-slot".into()), swap: Some(Swap::InnerHtml), ..Hx::default() },
                seats: vec![seat("data-admin-log-filter", Some(filter.unwrap_or("all").into()))],
                ..Button::new(caption)
            }
        }).collect::<Vec<_>>();
    let steps = Button { tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true,
        aria_pressed: Some(false), seats: vec![seat("data-admin-log-steps", None)], ..Button::new("Show individual steps") };
    let filters = html! { div class="admin-log-filters" role="group" aria-label="Filter activity" { @for button in filters { (button) } (steps) } };
    let page = if let Some(rows) = rows.filter(|rows| readback.ok && rows.iter().all(serde_json::Value::is_object)) {
        let visible = rows.iter().filter(|row| row.get("kind").and_then(serde_json::Value::as_str) != Some("step")).count();
        let entries = rows.iter().map(|row| {
            let text = |key| row.get(key).and_then(serde_json::Value::as_str).unwrap_or_default();
            let at = text("at");
            let utc = at.strip_suffix('Z').or_else(|| at.strip_suffix("+00:00")).unwrap_or(at).replacen('T', " ", 1);
            let actor = row.get("who").and_then(serde_json::Value::as_str).filter(|v| !v.is_empty())
                .or_else(|| row.get("actor").and_then(serde_json::Value::as_str).filter(|v| !v.is_empty()))
                .unwrap_or(text("organ"));
            let by = match actor { "caduceus-attendance" | "caduceus" => "Appliance", "harmonia" => "Automatic updates", "owner" => "You", _ => actor };
            let kind = text("kind");
            let (kind_word, tone, fallback) = match kind {
                "fault" => ("Problem", Tone::Danger, "The appliance reported a problem"),
                "change" => ("Change", Tone::Primary, "A change was recorded"),
                "access" => ("Access", Tone::Info, "A sign-in or access event was recorded"),
                "run" => ("Task", Tone::Success, "An update or task event was recorded"),
                "state" => ("Status", Tone::Secondary, "The appliance reported its status"),
                "step" => ("Step", Tone::Secondary, "An individual task step was recorded"),
                _ => ("Activity", Tone::Secondary, "An activity event was recorded"),
            };
            let sentence = match (kind, text("organ"), text("verb"), text("target")) {
                ("change", _, "upload", target) if !target.is_empty() => format!("A file upload was recorded for {target}"),
                ("run", "box-sync", "push", "nas") => "A backup to network storage was attempted".to_string(),
                ("run", "harmonia", verb, _) if verb.starts_with("harmonia.run_profile") => {
                    match row.pointer("/families/harmonia/updated").and_then(serde_json::Value::as_array) {
                        Some(updated) if !updated.is_empty() => format!("An automatic update reported {} updated components", updated.len()),
                        _ => "An automatic update was attempted".to_string(),
                    }
                }
                (_, "keyman", "export", _) => "A service key export was attempted".to_string(),
                (_, "keyman", "create-key" | "update-key" | "admin-password", _) => "A service key or password change was attempted".to_string(),
                _ => fallback.to_string(),
            };
            let human_duration = row.get("duration_ms").and_then(serde_json::Value::as_u64).map(|ms| {
                if ms < 1000 { "under a second".to_string() }
                else if ms < 60_000 { format!("{} s", ms / 1000) }
                else { format!("{} min {} s", ms / 60_000, (ms / 1000) % 60) }
            });
            let technical = row.to_string();
            let copy = Button { tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true,
                seats: vec![seat("data-admin-log-copy", None)], ..Button::new("Copy") };
            let disclosure = CollapsibleBubble { title: "Technical details".into(), body: html! { code data-admin-log-line { (technical) } (copy) }, ..CollapsibleBubble::default() };
            let event = html! { div data-admin-log-kind=(kind) {
                (Badge { text: kind_word.into(), tone: Some(tone), size: Some(Size::Small), ..Badge::default() })
                " " (sentence) @if let Some(duration) = &human_duration { " · " (duration) } "." (disclosure)
            } };
            let result = match text("outcome") {
                "ok" | "success" | "done" => if row.get("trouble").and_then(serde_json::Value::as_bool) == Some(true) { "⚠ Needs attention" } else { "✓ Done" },
                "failed" | "failure" | "error" => "✕ Failed",
                "refused" | "warning" => "⚠ Needs attention",
                _ if row.get("trouble").and_then(serde_json::Value::as_bool) == Some(true) => "⚠ Needs attention",
                _ => "Result unavailable",
            };
            vec![Cell::Markup(html! { time datetime=(at) title=(at) { (utc) " UTC" } }),
                Cell::Markup(html! { span title=(actor) { (by) } }), Cell::Markup(event), Cell::Text(result.into())]
        }).collect();
        let table = Table { headers: ["When", "By", "What happened", "Result"].into_iter().map(String::from).collect(), rows: entries,
            ruled: true, stack_list: true, region_label: Some("Activity events".into()), unsortable_columns: vec![0, 1, 2, 3], ..Table::default() };
        html! { p aria-live="polite" { "Showing the latest " span data-admin-log-shown { (visible) } " of " (total) " events · Detail: " (detail) }
            @if returned == 0 { p data-admin-log-empty { "No activity has been recorded." } }
            @else { (table) }
        }
    } else if readback.ok {
        html! { p class="error" data-admin-log-error { "The appliance did not return activity events." } }
    } else {
        html! { p class="error" data-admin-log-error { "Could not read activity: " code { (readback.first_missing_signal) } } }
    };
    let pager = |caption: &str, direction: &str, page_offset, disabled| Button {
        tone: Some(ButtonTone::Secondary), button_type: true, disabled,
        hx: Hx { get: Some(format!("/admit/admin/action/view-logs?offset={page_offset}&limit={limit}{kind_query}")), target: Some("#admin-log-slot".into()), swap: Some(Swap::InnerHtml), ..Hx::default() },
        seats: vec![seat("data-admin-log-pager", Some(direction.into()))], ..Button::new(caption)
    };
    let newer = pager("‹ Newer", "previous", previous, offset == 0);
    let older = pager("Older ›", "next", next, returned == 0 || next >= total);
    let support = Button { tone: Some(ButtonTone::Secondary), button_type: true,
        seats: vec![seat("data-admin-log-copy-support", None)], ..Button::new("Copy for support") };
    let clear = Button { tone: Some(ButtonTone::Secondary), button_type: true,
        crown_dialog_open: Some(DialogId::new("admin-appliance-logs-clear-confirm").expect("valid dialog id")),
        ..Button::new("Clear log…") };
    html! { section data-dialog-form-fields data-admin-log-page tabindex="0" aria-label="Activity events" { (filters) (page) }
        div { div data-admin-log-clear-status role="status" {}
            div class="admin-log-footer" { div { (newer) (older) } div { (support) (clear) } }
        }
    }.into_string()
}

pub(crate) async fn admin_logs_fragment_route(State(state): State<AppState>, headers: axum::http::HeaderMap, uri: Uri) -> Response {
    admin_logs_fragment_response(state, headers, uri, None).await
}

async fn admin_logs_fragment_response(
    state: AppState,
    headers: axum::http::HeaderMap,
    uri: Uri,
    toast: Option<(ToastKind, &'static str)>,
) -> Response {
    if let Some(response) = admin_admission_refusal(&state.attendance_cache, &headers).await { return response; }
    let (offset, limit, kind) = admin_log_pagination(&uri);
    let path = "/api/v1/appliance/hyalos-appliance-log/list-one-page-of-the-appliance-log-by-its-offset-and-limit";
    let context = MutationRequestContext::attended_document_from_headers(&headers);
    let (readback, level) = async {
        let attendance = match mutation_authority(&state.attendance_cache).authorize(&context).await {
            Ok(attendance) => attendance,
            Err(refusal) => return (mutation_refusal_readback(path, refusal), None),
        };
        let proof = Some(&attendance.proof);
        let document = Some(attendance.document.as_str());
        let mut body = serde_json::json!({"offset": offset, "limit": limit});
        if let Some(kind) = kind { body["kind"] = kind.into(); }
        let readback = caduceus_http_json_with_attendance_and_document("POST", path, body, proof, document).await;
        let level = if readback.ok {
            // The page waits for this optional level read for at most its timeout.
            Some(caduceus_http_json_with_attendance_and_document_timeout(
                "POST", "/api/v1/appliance/hyalos-appliance-log/read-the-appliance-log-level", serde_json::json!({}), proof, document, Duration::from_millis(750),
            ).await)
        } else { None };
        let level = level.filter(|reply| reply.ok && (200..300).contains(&reply.status))
            .and_then(|reply| reply.body.get("level").and_then(serde_json::Value::as_u64))
            .filter(|level| (1..=5).contains(level));
        (readback, level)
    }.await;
    if readback.status == 401 { return expired_attendance_fragment_response(); }
    log_admin_action_admission(&headers, "/admit/admin/action/view-logs", &readback, StatusCode::OK);
    let body = admin_logs_page_fragment(&readback, level, offset, limit, kind);
    let body = match toast {
        Some((kind, message)) => admin_fragment_with_toast(body, kind, message),
        None => body,
    };
    admin_html_fragment_response(StatusCode::OK, body)
}

pub(crate) async fn admin_logs_clear_fragment_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    if let Some(response) = admin_admission_refusal(&state.attendance_cache, &headers).await { return response; }
    const PATH: &str = "/api/v1/log/clear";
    let attended_headers = headers.clone();
    let mut readback = caduceus_actuate_json(&mutation_authority(&state.attendance_cache), &attended_headers, PATH, serde_json::json!({})).await;
    let cleared = readback.ok
        && (200..300).contains(&readback.status)
        && readback.body.get("ok").and_then(serde_json::Value::as_bool) == Some(true);
    let status = if cleared {
        StatusCode::OK
    } else {
        // A successful HTTP reply does not by itself confirm the clear.
        readback.ok = false;
        if readback.first_missing_signal.is_empty() || readback.first_missing_signal == "none" {
            readback.first_missing_signal = "caduceus-log-clear-unconfirmed".to_owned();
        }
        StatusCode::from_u16(readback.status).ok()
            .filter(|status| status.is_client_error() || status.is_server_error())
            .unwrap_or(StatusCode::BAD_GATEWAY)
    };
    if status == StatusCode::UNAUTHORIZED { return expired_attendance_fragment_response(); }
    log_admin_action_admission(&headers, "/admit/admin/action/view-logs-clear", &readback, status);
    if cleared {
        // Start the new page at the beginning of what is now in the log.
        return admin_logs_fragment_response(
            state,
            headers,
            Uri::from_static("/admit/admin/action/view-logs"),
            Some((ToastKind::Success, "Appliance log cleared.")),
        ).await;
    }
    let message = match status {
        StatusCode::UNAUTHORIZED => "Enter Admin Mode to clear appliance logs.",
        StatusCode::BAD_REQUEST if readback.first_missing_signal == "caduceus-attendance-document-required" =>
            "Enter Admin Mode to clear appliance logs.",
        StatusCode::NOT_FOUND => "Clearing appliance logs is not available on this device yet.",
        _ if readback.status == 0 => "The appliance did not confirm the log was cleared. Reopen Appliance Logs to see what remains.",
        status if status.is_client_error() => "The appliance refused to clear the log.",
        _ => "Could not clear the appliance log. Try again.",
    };
    let body = admin_fragment_with_toast(html! { p data-admin-log-clear-refusal { (message) } }.into_string(), ToastKind::Error, message);
    admin_html_fragment_response(status, body)
}

fn admin_control_confirmed(readback: &CaduceusHttpReadback) -> bool {
    readback.ok
        && (200..300).contains(&readback.status)
        && readback.body.get("ok").and_then(serde_json::Value::as_bool) == Some(true)
}

fn admin_control_failure_signal(readback: &CaduceusHttpReadback, fallback: &str) -> String {
    [
        readback.body.get("firstMissingSignal").and_then(serde_json::Value::as_str),
        Some(readback.first_missing_signal.as_str()),
    ]
    .into_iter()
    .flatten()
    .find(|signal| !signal.is_empty() && *signal != "none")
    .unwrap_or(fallback)
    .to_string()
}

fn admin_restart_row(row: &serde_json::Value) -> Option<maud::Markup> {
    use xenia_kit::fragment::DataSeat;
    use xenia_kit::ux::{Button, ButtonTone, Size};

    let raw_name = row.get("name")?.as_str()?;
    let raw_label = row.get("label")?.as_str()?;
    let raw_kind = row.get("kind")?.as_str()?;
    let restart_seats = |control: &str| vec![
        DataSeat::new("data-admin-restart-name", Some(raw_name.into())).expect("static restart name seat"),
        DataSeat::new("data-admin-restart-kind", Some(raw_kind.into())).expect("static restart kind seat"),
        DataSeat::new("data-admin-restart-control", Some(control.into())).expect("static restart control seat"),
    ];
    Some(html! {
        li class="admin-restart-row" {
            div {
                strong data-admin-restart-label { (raw_label) }
                @if raw_kind == "face" { " " small { "(this website)" } }
                div data-admin-restart-status role="status" {}
            }
            div class="admin-restart-actions" {
                (Button {
                    tone: Some(ButtonTone::Secondary),
                    size: Some(Size::Small),
                    button_type: true,
                    aria_label: Some(format!("Restart {raw_label}")),
                    seats: restart_seats("begin"),
                    ..Button::new("Restart")
                })
                div class="admin-restart-confirm" data-admin-restart-confirmation hidden role="group" aria-label=(format!("Confirm restart of {raw_label}")) {
                    p data-admin-restart-confirm-message {}
                    (Button {
                        tone: Some(ButtonTone::Secondary),
                        size: Some(Size::Small),
                        button_type: true,
                        seats: vec![DataSeat::new("data-admin-restart-cancel", None).expect("static restart cancel seat")],
                        ..Button::new("Cancel")
                    })
                    (Button {
                        tone: Some(ButtonTone::Primary),
                        size: Some(Size::Small),
                        button_type: true,
                        seats: restart_seats("confirm"),
                        ..Button::new("Restart now")
                    })
                }
            }
        }
    })
}

pub(crate) async fn admin_restart_list_fragment_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    if let Some(response) = admin_admission_refusal(&state.attendance_cache, &headers).await { return response; }
    const PATH: &str = "/api/v1/appliance/restartable";
    let readback = admin_fragment_caduceus_request(&state.attendance_cache, &headers, "GET", PATH).await;
    if readback.status == 401 { return expired_attendance_fragment_response(); }
    let rows = readback.body.get("restartable").and_then(serde_json::Value::as_array)
        .filter(|_| admin_control_confirmed(&readback))
        .and_then(|rows| rows.iter().map(admin_restart_row).collect::<Option<Vec<_>>>());
    let body = html! {
        section data-admin-restart-list aria-label="Restartable services" {
            @match rows {
                Some(rows) if rows.is_empty() => { p { "Nothing to restart." } }
                Some(rows) => { ul class="admin-restart-rows" role="list" { @for row in rows { (row) } } }
                None => { p role="status" {
                    "Could not load the restart list: "
                    code { (admin_control_failure_signal(&readback, "caduceus-restartable-unconfirmed")) }
                } }
            }
        }
    };
    admin_html_fragment_response(StatusCode::OK, body.into_string())
}

pub(crate) async fn admin_restart_service_fragment_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Path(name): Path<String>) -> Response {
    if let Some(response) = admin_admission_refusal(&state.attendance_cache, &headers).await { return response; }
    const PATH: &str = "/api/v1/appliance/restartable-services/restart-one-listed-face-or-guest-service-by-its-restartable-name";
    let readback = caduceus_actuate_json_with_timeout(
            &mutation_authority(&state.attendance_cache), &headers, PATH, serde_json::json!({"name": name}), ADMIN_SERVICE_ACTION_TIMEOUT,
        ).await;
    if readback.status == 401 { return expired_attendance_fragment_response(); }
    let ok = admin_control_confirmed(&readback);
    let (status, signal) = if ok {
        (StatusCode::OK, readback.first_missing_signal)
    } else {
        let status = StatusCode::from_u16(readback.status).ok()
            .filter(|status| status.is_client_error() || status.is_server_error())
            .unwrap_or(StatusCode::BAD_GATEWAY);
        (status, admin_control_failure_signal(&readback, "caduceus-restart-unconfirmed"))
    };
    admin_html_fragment_response(status, html! {
        span data-admin-restart-result data-ok=(ok.to_string()) data-first-missing-signal=(signal) {}
    }.into_string())
}

async fn admin_ssh_service_toggle_fragment(attendance_cache: &Arc<AttendanceCacheService>, headers: axum::http::HeaderMap) -> Response {
    let (status_readback, ok, message, first_missing_signal) = async {
        let read_status = || admin_fragment_caduceus_request(attendance_cache, &headers, "GET", ADMIN_SSH_STATUS_PATH);
        let before = read_status().await;
        let active = before.body.pointer("/readback/service/active")
            .and_then(serde_json::Value::as_bool)
            .filter(|_| admin_control_confirmed(&before));
        let (ok, message, signal) = if let Some(active) = active {
            let path = if active { "/api/v1/settings/ssh/off" } else { "/api/v1/settings/ssh/on" };
            let readback = caduceus_actuate_json_with_timeout(
                &mutation_authority(attendance_cache), &headers, path, serde_json::json!({}), ADMIN_SERVICE_ACTION_TIMEOUT,
            ).await;
            if admin_control_confirmed(&readback) {
                (true, "Caduceus accepted the mutation; card re-read real state.", "none".to_string())
            } else {
                (false, "SSH Service could not be changed.", admin_control_failure_signal(&readback, "caduceus-action-unconfirmed"))
            }
        } else {
            (
                false,
                "Could not read SSH Service status; no change was requested.",
                admin_control_failure_signal(&before, "ssh-service-readback-unknown"),
            )
        };
        (read_status().await, ok, message, signal)
    }.await;
    if status_readback.status == 401 { return expired_attendance_fragment_response(); }
    let result = AdminMutationResult {
        action: "ssh-service".to_string(),
        title: "SSH Service".to_string(),
        message: message.to_string(),
        ok,
        first_missing_signal,
    };
    admin_html_fragment_response(
        StatusCode::OK,
        render_admin_service_card_result_html("ssh-service", Some(&status_readback), Some(&result)),
    )
}

pub(crate) async fn admin_toggle_fragment_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Path(toggle_id): Path<String>) -> impl IntoResponse {
    if admin_service_status_target(&toggle_id).is_some() {
        if let Some(response) = admin_admission_refusal(&state.attendance_cache, &headers).await { return response; }
    }
    if let Some(refusal) = admin_fragment_context_refusal(&headers) {
        let readback = mutation_refusal_readback("/api/v1/appliance/report", refusal);
        return admin_html_fragment_response(
            StatusCode::OK,
            render_admin_service_card_result_html(&toggle_id, Some(&readback), None),
        );
    }
    if toggle_id == "ssh-service" {
        return admin_ssh_service_toggle_fragment(&state.attendance_cache, headers).await;
    }
    let (label, status_path, on_path, off_path, unknown_signal) = match toggle_id.as_str() {
        "ssh-password-authentication" => (
            "SSH Password Authentication", ADMIN_SSH_STATUS_PATH,
            "/api/v1/settings/ssh/password/on", "/api/v1/settings/ssh/password/off",
            "ssh-password-authentication-readback-unknown",
        ),
        "samba-file-sharing" => (
            "Samba File Sharing", ADMIN_SAMBA_STATUS_PATH,
            "/api/v1/settings/samba/on", "/api/v1/settings/samba/off",
            "samba-service-readback-unknown",
        ),
        "passwordless-sudo" => (
            "Passwordless sudo", ADMIN_SUDO_MODE_PATH,
            ADMIN_SUDO_MODE_PATH, ADMIN_SUDO_MODE_PATH,
            "passwordless-sudo-readback-unknown",
        ),
        _ => {
            let readback = mutation_refusal_readback(
                "/api/v1/appliance/report",
                MutationRefusal { code: "unknown-admin-toggle".to_string(), status: 404 },
            );
            return admin_html_fragment_response(
                StatusCode::NOT_FOUND,
                render_admin_service_card_result_html(&toggle_id, Some(&readback), None),
            );
        }
    };
    let read_id = toggle_id.clone();
    let (status_readback, ok, message, first_missing_signal) = async {
        let read_status = || admin_fragment_caduceus_request(&state.attendance_cache, &headers, "GET", status_path);
        let mut before = read_status().await;
        let service_state = caduceus_admin_service_state(&read_id, &before);
        // An unavailable card also has enabled=false; that is not permission to ask for on.
        if !admin_control_confirmed(&before) || service_state.state == "Unavailable" {
            let signal = admin_control_failure_signal(&before, unknown_signal);
            before.ok = false;
            before.first_missing_signal = signal.clone();
            return (before, false, format!("Could not read {label} status; no change was requested."), signal);
        }
        let desired = !service_state.enabled;
        let path = if desired { on_path } else { off_path };
        let body = if path == ADMIN_SUDO_MODE_PATH {
            serde_json::json!({"passwordless_sudo": desired})
        } else {
            serde_json::json!({})
        };
        let readback = caduceus_actuate_json_with_timeout(
            &mutation_authority(&state.attendance_cache), &headers, path, body, ADMIN_SERVICE_ACTION_TIMEOUT,
        ).await;
        let ok = admin_control_confirmed(&readback);
        let after = read_status().await;
        if ok && path == ADMIN_SUDO_MODE_PATH {
            let state = caduceus_admin_service_state(&read_id, &after);
            let signal = if !admin_control_confirmed(&after) || state.state == "Unavailable" {
                Some(admin_control_failure_signal(&after, unknown_signal))
            } else if state.enabled != desired {
                Some("passwordless-sudo-readback-mismatch".to_string())
            } else {
                None
            };
            if let Some(signal) = signal {
                return (after, false, format!("Could not confirm {label} status after the change."), signal);
            }
        }
        let (message, signal) = if ok {
            ("Caduceus accepted the mutation; card re-read real state.".to_string(), "none".to_string())
        } else {
            (format!("{label} could not be changed."), admin_control_failure_signal(&readback, "caduceus-action-unconfirmed"))
        };
        (after, ok, message, signal)
    }.await;
    if status_readback.status == 401 { return expired_attendance_fragment_response(); }
    let result = AdminMutationResult {
        action: toggle_id.clone(),
        title: label.to_string(),
        message,
        ok,
        first_missing_signal,
    };
    admin_html_fragment_response(StatusCode::OK, render_admin_service_card_result_html(&toggle_id, Some(&status_readback), Some(&result)))
}

pub(crate) async fn admin_service_card_fragment_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Path(toggle_id): Path<String>) -> impl IntoResponse {
    if admin_service_status_target(&toggle_id).is_some() {
        if let Some(response) = admin_admission_refusal(&state.attendance_cache, &headers).await { return response; }
    }
    if let Some(refusal) = admin_fragment_context_refusal(&headers) {
        let readback = mutation_refusal_readback("/api/v1/appliance/report", refusal);
        return admin_html_fragment_response(
            StatusCode::OK,
            render_admin_service_card_result_html(&toggle_id, Some(&readback), None),
        );
    }
    let Some(path) = admin_service_status_target(&toggle_id) else {
        let readback = mutation_refusal_readback(
            "/api/v1/appliance/report",
            MutationRefusal { code: "unknown-admin-service".to_string(), status: 404 },
        );
        return admin_html_fragment_response(
            StatusCode::NOT_FOUND,
            render_admin_service_card_result_html(&toggle_id, Some(&readback), None),
        );
    };
    let readback = admin_fragment_caduceus_request(&state.attendance_cache, &headers, "GET", path).await;
    if readback.status == 401 { return expired_attendance_fragment_response(); }
    admin_html_fragment_response(StatusCode::OK, render_admin_service_card_result_html(&toggle_id, Some(&readback), None))
}

pub(crate) async fn admin_action_fragment_gate(
    Path(action_id): Path<String>,
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    // An unknown action is local; do not even call the upstream face-stage gate.
    if admin_action_target(&action_id).is_none() {
        return next.run(request).await;
    }
    face_stage_route_gate(request, next).await
}

pub(crate) async fn admin_action_fragment_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Path(action_id): Path<String>, request_method: Method) -> impl IntoResponse {
    let power = matches!(action_id.as_str(), "restart" | "shutdown");
    // This shared fragment route also accepts GET; a read must never send a power action.
    if power && request_method != Method::POST {
        return (StatusCode::METHOD_NOT_ALLOWED, [(header::ALLOW, "POST")]).into_response();
    }
    if admin_action_target(&action_id).is_some() {
        if let Some(response) = admin_admission_refusal(&state.attendance_cache, &headers).await { return response; }
    }
    let route = format!("/admit/admin/action/{action_id}");
    if let Some(refusal) = admin_fragment_context_refusal(&headers) {
        let readback = mutation_refusal_readback("/api/v1/appliance/report", refusal);
        log_admin_action_admission(&headers, &route, &readback, mutation_response_status(&readback));
        return admin_html_fragment_response(
            mutation_response_status(&readback),
            admin_membrane_refusal_fragment(&action_id, &readback.first_missing_signal),
        );
    }
    let Some((title, method, path, mutation)) = admin_action_target(&action_id) else {
        let readback = mutation_refusal_readback("/api/v1/appliance/report", MutationRefusal { code: "unknown-admin-action".to_string(), status: 404 });
        log_admin_action_admission(&headers, &route, &readback, StatusCode::NOT_FOUND);
        return admin_html_fragment_response(
            StatusCode::NOT_FOUND,
            admin_membrane_refusal_fragment("unknown admin action", "unknown-admin-action"),
        );
    };
    let readback = if power {
        let attended_headers = headers.clone();
        let mut readback = caduceus_actuate_json_with_timeout(
                &mutation_authority(&state.attendance_cache), &attended_headers, path, serde_json::json!({}), ADMIN_SERVICE_ACTION_TIMEOUT,
            ).await;
        readback.ok = admin_control_confirmed(&readback);
        if !readback.ok {
            readback.first_missing_signal = admin_control_failure_signal(&readback, "caduceus-action-unconfirmed");
        }
        readback
    } else if action_id == "update" {
        caduceus_mutation_readback(&state.attendance_cache, &headers, path).await
    } else {
        admin_fragment_caduceus_request(&state.attendance_cache, &headers, method, path).await
    };
    if readback.status == 401 { return expired_attendance_fragment_response(); }
    let status = if mutation { mutation_response_status(&readback) } else { StatusCode::OK };
    log_admin_action_admission(&headers, &route, &readback, status);
    let class = if readback.ok { "success" } else { "error" };
    let message = if readback.ok {
        if mutation { "Caduceus accepted the action." } else { "Readback returned through the Caduceus/crown route." }
    } else if power {
        "The HomeServer did not confirm the action."
    } else if mutation {
        "Caduceus actuator is not wired or unavailable; no optimistic success was rendered."
    } else {
        "Readback route unavailable; no fabricated logs were rendered."
    };
    let signal = if readback.ok { "none" } else { &readback.first_missing_signal };
    let body = html! {
        div class=(format!("update-status-container {class}")) data-admin-action-result-fragment=(action_id)
            data-admin-action-route=(path) data-og-affordance="toast-mapped-to-result-strip" {
            strong { (title) }
            span { (message) }
            code { (signal) }
        }
    };
    admin_html_fragment_response(status, body.into_string())
}

fn log_admin_action_admission(headers: &axum::http::HeaderMap, route: &str, readback: &CaduceusHttpReadback, status: StatusCode) {
    let origin = headers.get(header::ORIGIN).and_then(|value| value.to_str().ok());
    let document = crate::bands::caduceus_access::document_incarnation_from_headers(headers);
    eprintln!("{}", serde_json::json!({
        "event": "coronatio.admin-action.admission",
        "route": route,
        "upstreamOutcomeCode": if readback.ok { "none" } else { readback.first_missing_signal.as_str() },
        "mappedHttpStatus": status.as_u16(),
        "origin": origin,
        "documentId": document,
    }));
}
