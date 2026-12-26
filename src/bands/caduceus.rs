use axum::Json;
use axum::body::Bytes;
use axum::extract::{Form, Path};
use axum::http::{header, HeaderValue, Method, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use crate::bands::load_trace;
use crate::bands::crown_law::{
    caduceus_admin_service_state, html_escape, render_admin_service_card_result_html,
};
use crate::bands::full_rust_routes::{
    transmission_keys_presence, TRANSMISSION_KEYS_READ_TARGET,
    TRANSMISSION_KEYS_REPLACE_TARGET, upload_display_root, upload_resolve_path,
    upload_root_path,
};
use crate::bands::mutation_authority::{
    admin_fragment_caduceus_json_request, admin_fragment_caduceus_request,
    admin_fragment_context_refusal, caduceus_actuate, caduceus_actuate_json,
    caduceus_actuate_json_with_timeout, mutation_authority, mutation_config_set,
    mutation_refusal_readback, mutation_response_status, MutationAttendance, MutationRefusal,
    MutationRequestContext,
};
use crate::bands::router_readback::{
    admin_admission_refusal, expired_attendance_fragment_response,
};
use crate::bands::routes::{
    ADMIN_USER_KEYS_AUTO_UNLOCK, ADMIN_USER_KEYS_DELETE, ADMIN_USER_KEYS_PUT,
    ADMIN_USER_KEYS_SERVICE,
};
use crate::bands::shell::{
    CROWN_CONTENT_SECURITY_POLICY, face_stage_async, face_stage_route_gate, FaceStage,
};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use std::time::Duration;

use std::time::Instant;

pub(crate) async fn caduceus_status_route(_headers: axum::http::HeaderMap) -> impl IntoResponse {
    let (health, update, staff) = async { (
        caduceus_http("GET", "/health").await,
        caduceus_http("POST", "/api/v1/appliance/harmonia-update-engine/read-the-harmonia-update-profile-state-and-route-presence").await,
        caduceus_http("POST", "/api/v1/appliance/caduceus-doors/read-the-door-route-list-of-the-active-profile").await,
    ) }.await;
    let ok = health.ok && update.ok && staff.ok;
    let first_missing_signal = if ok {
        "none".to_string()
    } else if !health.ok {
        health.first_missing_signal.clone()
    } else if !update.ok {
        update.first_missing_signal.clone()
    } else {
        staff.first_missing_signal.clone()
    };
    (
        if ok {
            StatusCode::OK
        } else {
            StatusCode::SERVICE_UNAVAILABLE
        },
        Json(serde_json::json!({
            "schema": "coronatio.caduceus.status.v1",
            "ok": ok,
            "caduceusBase": caduceus_transport_readback(),
            "health": health,
            "update": update,
            "staff": staff,
            "firstMissingSignal": first_missing_signal
        })),
    )
}

pub(crate) async fn caduceus_update_check_route(headers: axum::http::HeaderMap) -> impl IntoResponse {
    caduceus_mutation_route(&headers, "update_check", "/api/v1/appliance/harmonia-update-engine/verify-whether-a-harmonia-update-is-available-and-record-the-check").await
}

pub(crate) async fn caduceus_update_now_route(headers: axum::http::HeaderMap) -> impl IntoResponse {
    caduceus_mutation_route(&headers, "update_now", "/api/v1/appliance/harmonia-update-engine/converge-this-appliance-to-the-latest-harmonia-sources-now").await
}

pub(crate) async fn caduceus_update_service_status_route(headers: axum::http::HeaderMap) -> impl IntoResponse {
    let path = "/api/v1/update/service/status";
    let readback = admin_fragment_caduceus_request(&headers, "GET", path).await;
    let status = mutation_response_status(&readback);
    let ok = readback.ok;
    let first_missing_signal = readback.first_missing_signal.clone();
    (
        status,
        Json(serde_json::json!({
            "schema": "coronatio.caduceus.update.service.status.v1",
            "ok": ok,
            "readback": readback,
            "firstMissingSignal": first_missing_signal,
        })),
    )
}

pub(crate) async fn caduceus_update_service_toggle_route(
    headers: axum::http::HeaderMap,
    Json(body): Json<serde_json::Value>,
) -> impl IntoResponse {
    let path = "/api/v1/update/service/toggle";
    let readback = caduceus_actuate_json(
        &mutation_authority(),
        &headers,
        path,
        body,
    ).await;
    let status = mutation_response_status(&readback);
    let ok = readback.ok;
    let first_missing_signal = readback.first_missing_signal.clone();
    (
        status,
        Json(serde_json::json!({
            "schema": "coronatio.caduceus.mutation.v1",
            "ok": ok,
            "accepted": ok,
            "route": "update_service_toggle",
            "readback": readback,
            "firstMissingSignal": first_missing_signal,
        })),
    )
}

async fn update_manager_read(headers: &axum::http::HeaderMap, path: &str) -> (StatusCode, Json<serde_json::Value>) {
    let readback = admin_fragment_caduceus_request(headers, "GET", path).await;
    let status = mutation_response_status(&readback);
    let ok = readback.ok;
    (status, Json(serde_json::json!({"ok": ok, "readback": readback})))
}

pub(crate) async fn update_manager_named_read(headers: &axum::http::HeaderMap, path: &str) -> (StatusCode, Json<serde_json::Value>) {
    update_manager_named_read_with_body(headers, path, serde_json::json!({})).await
}

async fn update_manager_named_read_with_body(
    headers: &axum::http::HeaderMap,
    path: &str,
    body: serde_json::Value,
) -> (StatusCode, Json<serde_json::Value>) {
    let readback = admin_fragment_caduceus_json_request(headers, "POST", path, body).await;
    let status = mutation_response_status(&readback);
    let ok = readback.ok;
    (status, Json(serde_json::json!({"ok": ok, "readback": readback})))
}

pub(crate) async fn update_manager_status(headers: axum::http::HeaderMap) -> impl IntoResponse { update_manager_named_read(&headers, "/api/v1/appliance/harmonia-update-engine/read-the-harmonia-update-profile-state-and-route-presence").await }
pub(crate) async fn update_manager_modules(headers: axum::http::HeaderMap) -> impl IntoResponse { update_manager_named_read(&headers, "/api/v1/appliance/harmonia-module-profile/list-all-modules-with-enabled-state-and-metadata").await }
pub(crate) async fn update_manager_history(headers: axum::http::HeaderMap) -> impl IntoResponse { update_manager_named_read(&headers, "/api/v1/appliance/harmonia-update-engine/list-every-harmonia-update-history-entry").await }
pub(crate) async fn update_manager_interactables(headers: axum::http::HeaderMap) -> impl IntoResponse { update_manager_named_read(&headers, "/api/v1/appliance/harmonia-pending-interactables/list-every-pending-harmonia-interactable").await }

fn update_manager_segment(id: &str) -> Option<String> {
    if id.is_empty() || id.len() > 512 || id.chars().any(char::is_control) { return None; }
    let mut encoded = String::new();
    for b in id.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'~') { encoded.push(b as char); }
        else { encoded.push_str(&format!("%{b:02X}")); }
    }
    Some(encoded)
}

async fn update_manager_mutation(headers: &axum::http::HeaderMap, path: &str, body: Option<serde_json::Value>) -> (StatusCode, Json<serde_json::Value>) {
    let authority = mutation_authority();
    let readback = match body {
        Some(body) => caduceus_actuate_json(&authority, headers, path, body).await,
        None => caduceus_actuate(&authority, headers, path).await,
    };
    let status = mutation_response_status(&readback);
    let ok = readback.ok;
    (status, Json(serde_json::json!({"ok": ok, "accepted": ok, "readback": readback})))
}

pub(crate) async fn update_manager_module(headers: axum::http::HeaderMap, Path(id): Path<String>, Json(body): Json<serde_json::Value>) -> (StatusCode, Json<serde_json::Value>) {
    let Some(_) = update_manager_segment(&id) else { return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"ok":false}))); };
    let Some(enabled) = body.get("enabled").and_then(serde_json::Value::as_bool) else { return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"ok":false}))); };
    update_manager_mutation(&headers, "/api/v1/appliance/harmonia-module-profile/set-one-module-enabled-state-by-its-id", Some(serde_json::json!({"id":id,"state":if enabled { "on" } else { "off" }}))).await
}

pub(crate) async fn update_manager_module_mode(
    headers: axum::http::HeaderMap,
    Json(body): Json<serde_json::Value>,
) -> (StatusCode, Json<serde_json::Value>) {
    let valid = match body.as_object() {
        Some(fields) if fields.is_empty() => true,
        Some(fields) if fields.len() == 2 => {
            let module = fields.get("module").and_then(serde_json::Value::as_str);
            let mode = fields.get("mode").and_then(serde_json::Value::as_str);
            // Module IDs follow the Caduceus update/module-mode seat.
            module.is_some_and(|id| {
                id.len() <= 64
                    && id.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
                    && id.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'))
            }) && matches!(mode, Some("safe" | "developer"))
        }
        _ => false,
    };
    if !valid {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"ok": false})));
    }
    if matches!(face_stage_async().await, FaceStage::Vault) {
        return (StatusCode::LOCKED, Json(serde_json::json!({"code": "face-stage-vault"})));
    }
    update_manager_mutation(&headers, "/api/v1/update/module-mode", Some(body)).await
}

pub(crate) async fn update_manager_schedule(
    headers: axum::http::HeaderMap,
    body: Bytes,
) -> (StatusCode, Json<serde_json::Value>) {
    let bad_request = || (StatusCode::BAD_REQUEST, Json(serde_json::json!({"ok": false})));
    let Ok(body) = serde_json::from_slice::<serde_json::Value>(&body) else { return bad_request(); };
    let valid = match body.as_object() {
        Some(fields) if fields.is_empty() => true,
        Some(fields) if fields.len() == 1 => match fields.get("calendar") {
            Some(serde_json::Value::Null) => true,
            Some(serde_json::Value::String(calendar)) => {
                !calendar.is_empty() && calendar.len() <= 128 && !calendar.contains(['\r', '\n'])
            }
            _ => false,
        },
        _ => false,
    };
    if !valid { return bad_request(); }
    if matches!(face_stage_async().await, FaceStage::Vault) {
        return (StatusCode::LOCKED, Json(serde_json::json!({"code": "face-stage-vault"})));
    }
    update_manager_mutation(&headers, "/api/v1/update/schedule", Some(body)).await
}

pub(crate) async fn update_manager_interactable(headers: axum::http::HeaderMap, Path((id, action)): Path<(String, String)>) -> (StatusCode, Json<serde_json::Value>) {
    let Some(_) = update_manager_segment(&id) else { return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"ok":false}))); };
    if !matches!(action.as_str(), "run" | "silence" | "unsilence") { return (StatusCode::NOT_FOUND, Json(serde_json::json!({"ok":false}))); }
    let path = match action.as_str() {
        "run" => "/api/v1/appliance/harmonia-pending-interactables/run-one-pending-harmonia-interactable-by-its-id",
        "silence" => "/api/v1/appliance/harmonia-pending-interactables/set-one-harmonia-interactable-silenced-on-by-its-id",
        "unsilence" => "/api/v1/appliance/harmonia-pending-interactables/set-one-harmonia-interactable-silenced-off-by-its-id",
        _ => unreachable!(),
    };
    update_manager_mutation(&headers, path, Some(serde_json::json!({"id": id}))).await
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct KeymanDoorRequest {
    #[serde(default)]
    target: Option<String>,
    #[serde(default)]
    device: Option<String>,
    #[serde(default)]
    strategy: Option<String>,
    #[serde(default)]
    password: Option<String>,
    #[serde(default, alias = "current_password")]
    current_password: Option<String>,
    #[serde(default, alias = "old_password")]
    old_password: Option<String>,
    #[serde(default, alias = "new_password")]
    new_password: Option<String>,
    #[serde(default, alias = "old_vault_password")]
    old_vault_password: Option<String>,
    #[serde(default, alias = "old_device_passwords")]
    old_device_passwords: Option<std::collections::BTreeMap<String, String>>,
}

fn keyman_text(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.trim().is_empty()).map(|value| value.trim().to_string())
}

pub(crate) fn redact_keyman_receipt(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Array(values) => serde_json::Value::Array(values.into_iter().map(redact_keyman_receipt).collect()),
        serde_json::Value::Object(values) => {
            let values = values.into_iter().filter_map(|(key, value)| {
                let sensitive = ["password", "secret", "token", "credential", "key_material"]
                    .iter()
                    .any(|needle| key.to_ascii_lowercase().contains(needle));
                (!sensitive).then(|| (key, redact_keyman_receipt(value)))
            }).collect();
            serde_json::Value::Object(values)
        }
        value => value,
    }
}

fn keyman_response(readback: CaduceusHttpReadback) -> (StatusCode, Json<serde_json::Value>) {
    let status = mutation_response_status(&readback);
    let ok = readback.ok;
    let first_missing_signal = readback.first_missing_signal.clone();
    let receipt = redact_keyman_receipt(readback.body);
    let receipt_family = receipt.get("receiptFamily").or_else(|| receipt.get("receipt_family")).cloned();
    (
        status,
        Json(serde_json::json!({
            "schema": "coronatio.caduceus.keyman.v1",
            "ok": ok,
            "receipt": receipt,
            "receiptFamily": receipt_family,
            "firstMissingSignal": first_missing_signal,
        })),
    )
}

fn keyman_input_error(signal: &str) -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::BAD_REQUEST,
        Json(serde_json::json!({
            "schema": "coronatio.caduceus.keyman.v1",
            "ok": false,
            "firstMissingSignal": signal,
        })),
    )
}

// Allow time for the receipt after the companion door's stand-in child deadline (300 s).
const KEYMAN_MUTATION_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(310);

async fn keyman_mutation_readback(
    headers: axum::http::HeaderMap,
    path: &'static str,
    body: serde_json::Value,
) -> CaduceusHttpReadback {
    caduceus_actuate_json_with_timeout(&mutation_authority(), &headers, path, body, KEYMAN_MUTATION_TIMEOUT).await
}

pub(crate) async fn caduceus_keyman_create_key_route(headers: axum::http::HeaderMap, Json(request): Json<KeymanDoorRequest>) -> impl IntoResponse {
    let (Some(target), Some(strategy), Some(password)) = (keyman_text(request.target), keyman_text(request.strategy), request.password.filter(|value| !value.is_empty())) else {
        return keyman_input_error("keyman-create-fields-required");
    };
    let mut body = serde_json::json!({"target": target, "strategy": strategy, "password": password});
    if matches!(target.as_str(), "vault" | "both") {
        let Some(old_password) = request.old_vault_password.filter(|value| !value.is_empty()) else {
            return keyman_input_error("keyman-current-password-required");
        };
        body["old_vault_password"] = serde_json::Value::String(old_password);
    }
    if matches!(target.as_str(), "external" | "both") {
        let Some(old_passwords) = request.old_device_passwords.filter(|passwords| {
            !passwords.is_empty() && passwords.iter().all(|(device, password)| {
                device.starts_with("/dev/") && !password.is_empty()
            })
        }) else {
            return keyman_input_error("keyman-current-password-required");
        };
        body["old_device_passwords"] = serde_json::json!(old_passwords);
    }
    keyman_response(keyman_mutation_readback(
        headers,
        "/api/v1/storage/keyman-vault/add-a-new-key-to-a-named-target-of-vault-external-or-both-under-a-named-strategy",
        body,
    ).await)
}

pub(crate) async fn caduceus_keyman_update_key_route(headers: axum::http::HeaderMap, Json(request): Json<KeymanDoorRequest>) -> impl IntoResponse {
    let (Some(device), Some(strategy), Some(current_password)) = (keyman_text(request.device), keyman_text(request.strategy), request.current_password.filter(|value| !value.is_empty())) else {
        return keyman_input_error("keyman-update-fields-required");
    };
    keyman_response(keyman_mutation_readback(
        headers,
        "/api/v1/storage/keyman-vault/rekey-the-named-device-under-a-named-strategy-with-the-current-password",
        serde_json::json!({"device": device, "strategy": strategy, "current_password": current_password}),
    ).await)
}

pub(crate) async fn caduceus_keyman_admin_password_route(headers: axum::http::HeaderMap, Json(request): Json<KeymanDoorRequest>) -> impl IntoResponse {
    let (Some(old_password), Some(new_password)) = (request.old_password.filter(|value| !value.is_empty()), request.new_password.filter(|value| !value.is_empty())) else {
        return keyman_input_error("keyman-admin-password-fields-required");
    };
    keyman_response(keyman_mutation_readback(
        headers,
        "/api/v1/storage/keyman-vault/set-the-keyman-admin-password-from-an-old-password-to-a-new-password",
        serde_json::json!({"old_password": old_password, "new_password": new_password}),
    ).await)
}

pub(crate) async fn caduceus_keyman_key_status_route(headers: axum::http::HeaderMap, Json(_): Json<KeymanDoorRequest>) -> impl IntoResponse {
    keyman_response(caduceus_actuate_json(
        &mutation_authority(), &headers,
        "/api/v1/storage/keyman-vault/status-the-keyman-vault-key-state",
        serde_json::json!({}),
    ).await)
}

async fn caduceus_mutation_readback(headers: &axum::http::HeaderMap, path: &str) -> CaduceusHttpReadback {
    caduceus_actuate(
        &mutation_authority(),
        &headers,
        path,
    ).await
}

async fn caduceus_mutation_route(headers: &axum::http::HeaderMap, route: &str, path: &str) -> (StatusCode, Json<serde_json::Value>) {
    let readback = caduceus_mutation_readback(headers, path).await;
    (
        mutation_response_status(&readback),
        Json(serde_json::json!({
            "schema": "coronatio.caduceus.mutation.v1",
            "ok": readback.ok,
            "accepted": readback.ok,
            "route": route,
            "readback": readback,
            "firstMissingSignal": readback.first_missing_signal
        })),
    )
}

pub(crate) async fn caduceus_config_set(headers: &axum::http::HeaderMap, path: &str, value: serde_json::Value) -> CaduceusHttpReadback {
    mutation_config_set(
        &mutation_authority(),
        &headers,
        path,
        value,
    ).await
}

pub(crate) async fn caduceus_tab_visibility_lkg_read(tab: &str) -> Option<Vec<String>> {
    let readback = caduceus_http_json(
        "POST",
        "/api/v1/appliance/tab-visibility-lkg/read-the-last-known-good-visible-elements-of-one-tab",
        serde_json::json!({"tab": tab}),
        None,
    ).await;
    if !readback.ok || readback.body.get("ok").and_then(serde_json::Value::as_bool) != Some(true)
        || readback.body.get("present").and_then(serde_json::Value::as_bool) != Some(true) {
        return None;
    }
    serde_json::from_value(readback.body.get("elements")?.clone()).ok()
}

pub(crate) async fn caduceus_tab_visibility_lkg_set(headers: &axum::http::HeaderMap, tab: &str, elements: &[String]) {
    let readback = caduceus_actuate_json(
        &mutation_authority(), headers,
        "/api/v1/appliance/tab-visibility-lkg/set-the-last-known-good-visible-elements-of-one-tab",
        serde_json::json!({"tab": tab, "elements": elements}),
    ).await;
    if !readback.ok {
        eprintln!("tab visibility LKG set failed: {}", readback.first_missing_signal);
    }
}

pub(crate) async fn caduceus_tab_visibility_lkg_clear(headers: &axum::http::HeaderMap, tab: &str) {
    let readback = caduceus_actuate_json(
        &mutation_authority(), headers,
        "/api/v1/appliance/tab-visibility-lkg/clear-the-last-known-good-visible-elements-of-one-tab",
        serde_json::json!({"tab": tab}),
    ).await;
    if !readback.ok {
        eprintln!("tab visibility LKG clear failed: {}", readback.first_missing_signal);
    }
}

// IRIS T01/T02 permits a guest to choose an already guest-visible regular tab.
// This is deliberately separate from caduceus_config_set: every other config
// mutation remains bound to the Coronatio attendance authority.
pub(crate) async fn caduceus_guest_star_set(headers: &axum::http::HeaderMap, value: serde_json::Value) -> CaduceusHttpReadback {
    if crate::bands::caduceus_access::attendance_from_headers(headers).is_some() {
        return caduceus_config_set(headers, "tabs.starred", value).await;
    }
    caduceus_http_json(
        "POST",
        "/api/v1/appliance/household-config/set-one-household-config-value-by-its-path",
        serde_json::json!({"path": "tabs.starred", "value": value}),
        None,
    ).await
}


#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CaduceusHttpReadback {
    pub(crate) ok: bool,
    pub(crate) status: u16,
    pub(crate) path: String,
    pub(crate) body: serde_json::Value,
    pub(crate) first_missing_signal: String,
}

pub(crate) const CADUCEUS_STAFF_RECEIPT_SCHEMA: &str = "caduceus.staff.receipt.v1";

pub(crate) fn caduceus_receipt_matches_path(body: &serde_json::Value, path: &str) -> bool {
    let Some(path) = path.strip_prefix("/api/v1/").filter(|path| !path.is_empty()) else {
        return false;
    };
    let (noun, verb) = path.rsplit_once('/').unwrap_or((path, ""));
    body.get("schema").and_then(serde_json::Value::as_str) == Some(CADUCEUS_STAFF_RECEIPT_SCHEMA)
        && body.pointer("/stop/noun").and_then(serde_json::Value::as_str) == Some(noun)
        && body.pointer("/stop/verb").and_then(serde_json::Value::as_str) == Some(verb)
}

pub(crate) fn caduceus_socket_path() -> std::path::PathBuf {
    crate::bands::caduceus_access::staff_socket_path()
}

fn caduceus_transport_readback() -> &'static str { "caduceus-uds" }

pub(crate) async fn caduceus_http(method: &str, path: &str) -> CaduceusHttpReadback {
    caduceus_http_timeout(method, path, Duration::from_secs(4)).await
}

pub(crate) async fn caduceus_http_timeout(method: &str, path: &str, timeout: Duration) -> CaduceusHttpReadback {
    caduceus_http_with_attendance_and_document_timeout(method, path, None, None, timeout).await
}

async fn caduceus_http_with_attendance(method: &str, path: &str, attendance: Option<&crate::bands::caduceus_access::AttendanceProof>) -> CaduceusHttpReadback {
    caduceus_http_with_attendance_and_document(method, path, attendance, None).await
}

pub(crate) async fn caduceus_http_with_attendance_and_document(
    method: &str,
    path: &str,
    attendance: Option<&crate::bands::caduceus_access::AttendanceProof>,
    document: Option<&str>,
) -> CaduceusHttpReadback {
    caduceus_http_with_attendance_and_document_timeout(
        method,
        path,
        attendance,
        document,
        Duration::from_secs(4),
    ).await
}

pub(crate) async fn caduceus_http_with_attendance_and_document_timeout(
    method: &str,
    path: &str,
    attendance: Option<&crate::bands::caduceus_access::AttendanceProof>,
    document: Option<&str>,
    timeout: Duration,
) -> CaduceusHttpReadback {
    caduceus_http_request(method, path, None, attendance, document, timeout).await
}

pub(crate) async fn caduceus_http_json(
    method: &str,
    path: &str,
    body: serde_json::Value,
    attendance: Option<&crate::bands::caduceus_access::AttendanceProof>,
) -> CaduceusHttpReadback {
    caduceus_http_json_with_attendance(method, path, body, attendance).await
}

async fn caduceus_http_json_with_attendance(method: &str, path: &str, body: serde_json::Value, attendance: Option<&crate::bands::caduceus_access::AttendanceProof>) -> CaduceusHttpReadback {
    caduceus_http_json_with_attendance_and_document(method, path, body, attendance, None).await
}

pub(crate) fn caduceus_hyalos_reflect_best_effort(
    kind: &'static str,
    level: String,
    message: String,
    correlation_id: Option<String>,
    attributes_redacted: Option<serde_json::Value>,
) {
    #[derive(Debug)]
    struct HyalosReflect {
        kind: &'static str,
        level: String,
        message: String,
        correlation_id: Option<String>,
        attributes_redacted: Option<serde_json::Value>,
    }

    static SENDER: OnceLock<tokio::sync::mpsc::Sender<HyalosReflect>> = OnceLock::new();
    let Ok(runtime) = tokio::runtime::Handle::try_current() else { return; };
    let sender = SENDER.get_or_init(|| {
        let (sender, mut receiver) = tokio::sync::mpsc::channel::<HyalosReflect>(128);
        runtime.spawn(async move {
                while let Some(event) = receiver.recv().await {
                    let mut body = serde_json::json!({
                        "organ": "coronatio",
                        "kind": event.kind,
                        "level": event.level,
                        "message": event.message,
                    });
                    if let Some(correlation_id) = event.correlation_id {
                        body["correlation_id"] = serde_json::Value::String(correlation_id);
                    }
                    if let Some(attributes_redacted) = event.attributes_redacted {
                        body["attributes_redacted"] = attributes_redacted;
                    }
                    let _ = caduceus_http_json_with_attendance_and_document_timeout(
                        "POST",
                        "/api/v1/appliance/hyalos-appliance-log/add-one-reflection-deed-to-the-appliance-log-by-offering-it",
                        body,
                        None,
                        None,
                        Duration::from_secs(2),
                    ).await;
                }
            });
        sender
    });
    let _ = sender.try_send(HyalosReflect { kind, level, message, correlation_id, attributes_redacted });
}

pub(crate) async fn caduceus_http_json_with_attendance_and_document(
    method: &str,
    path: &str,
    body: serde_json::Value,
    attendance: Option<&crate::bands::caduceus_access::AttendanceProof>,
    document: Option<&str>,
) -> CaduceusHttpReadback {
    caduceus_http_json_with_attendance_and_document_timeout(
        method,
        path,
        body,
        attendance,
        document,
        Duration::from_secs(4),
    ).await
}

pub(crate) async fn caduceus_http_json_with_attendance_and_document_timeout(
    method: &str,
    path: &str,
    body: serde_json::Value,
    attendance: Option<&crate::bands::caduceus_access::AttendanceProof>,
    document: Option<&str>,
    timeout: Duration,
) -> CaduceusHttpReadback {
    caduceus_http_request(method, path, Some(body), attendance, document, timeout).await
}

const CADUCEUS_RESPONSE_LIMIT: usize = 16 * 1024 * 1024;

// Hyper owns HTTP framing. Observe write completion only to preserve the
// existing distinction between request-write and response-read failures.
struct CaduceusIo<'a> {
    stream: tokio::net::UnixStream,
    request_flushed: &'a std::sync::atomic::AtomicBool,
}

impl tokio::io::AsyncRead for CaduceusIo<'_> {
    fn poll_read(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::pin::Pin::new(&mut self.stream).poll_read(cx, buf)
    }
}

impl tokio::io::AsyncWrite for CaduceusIo<'_> {
    fn poll_write(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &[u8],
    ) -> std::task::Poll<std::io::Result<usize>> {
        self.request_flushed.store(false, std::sync::atomic::Ordering::Relaxed);
        std::pin::Pin::new(&mut self.stream).poll_write(cx, buf)
    }

    fn poll_flush(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        let result = std::pin::Pin::new(&mut self.stream).poll_flush(cx);
        if matches!(result, std::task::Poll::Ready(Ok(()))) {
            self.request_flushed.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        result
    }

    fn poll_shutdown(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::pin::Pin::new(&mut self.stream).poll_shutdown(cx)
    }
}

async fn caduceus_exchange(
    stream: tokio::net::UnixStream,
    request: hyper::Request<http_body_util::Full<Bytes>>,
    deadline: tokio::time::Instant,
) -> Result<(StatusCode, axum::http::HeaderMap, Vec<u8>), &'static str> {
    use http_body_util::BodyExt;
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

    let request_flushed = AtomicBool::new(false);
    let exchange = async {
        let io = hyper_util::rt::TokioIo::new(CaduceusIo { stream, request_flushed: &request_flushed });
        let (mut sender, connection) = hyper::client::conn::http1::handshake(io)
            .await.map_err(|_| "caduceus-write-failed")?;
        let receive = async {
            let (parts, mut incoming) = sender.send_request(request).await.map_err(|error| {
                if error.is_incomplete_message() || error.is_parse() {
                    "caduceus-empty-response"
                } else if request_flushed.load(Relaxed) {
                    "caduceus-read-failed"
                } else {
                    "caduceus-write-failed"
                }
            })?.into_parts();
            if hyper::body::Body::size_hint(&incoming).lower() > CADUCEUS_RESPONSE_LIMIT as u64 {
                return Err("caduceus-response-too-large");
            }
            let mut body = Vec::new();
            while let Some(frame) = incoming.frame().await {
                if let Ok(data) = frame.map_err(|_| "caduceus-read-failed")?.into_data() {
                    if body.len().saturating_add(data.len()) > CADUCEUS_RESPONSE_LIMIT {
                        return Err("caduceus-response-too-large");
                    }
                    body.extend_from_slice(&data);
                }
            }
            Ok((parts.status, parts.headers, body))
        };
        // Drive the connection in this same future. Cancelling or timing out
        // drops the socket, including while reading the response body.
        tokio::pin!(receive);
        tokio::select! {
            biased;
            result = &mut receive => result,
            _ = connection => receive.await,
        }
    };
    tokio::time::timeout_at(deadline, exchange).await.map_err(|_| {
        if request_flushed.load(Relaxed) { "caduceus-read-timeout" } else { "caduceus-write-timeout" }
    })?
}

async fn caduceus_http_request(
    method: &str,
    path: &str,
    body: Option<serde_json::Value>,
    attendance: Option<&crate::bands::caduceus_access::AttendanceProof>,
    document: Option<&str>,
    timeout: Duration,
) -> CaduceusHttpReadback {
    let started = Instant::now();
    let deadline = tokio::time::Instant::from_std(started) + timeout;
    let stream = match tokio::time::timeout_at(deadline, tokio::net::UnixStream::connect(caduceus_socket_path())).await {
        Ok(Ok(stream)) => stream,
        Err(_) => return failed_caduceus_call(path, "caduceus-connect-timeout", started, None),
        Ok(Err(error)) if error.kind() == std::io::ErrorKind::TimedOut => {
            return failed_caduceus_call(path, "caduceus-connect-timeout", started, None);
        }
        Ok(Err(_)) => return failed_caduceus_call(path, "caduceus-unreachable", started, None),
    };
    let dispatch = load_trace::begin_dispatch();
    let mut request = hyper::Request::builder()
        .method(method)
        .uri(path)
        .version(axum::http::Version::HTTP_11)
        .header(header::HOST, "caduceus.local")
        .header(header::CONNECTION, "close");
    if let Some(document) = document {
        request = request.header("x-caduceus-document", document);
    }
    if let Some(attendance) = attendance {
        let Ok(mut value) = HeaderValue::from_str(attendance.expose()) else {
            return failed_caduceus_call(path, "caduceus-write-failed", started, Some(&dispatch));
        };
        value.set_sensitive(true);
        request = request.header("x-caduceus-attendance", value);
    }
    if let Some(headers) = request.headers_mut() {
        headers.extend(dispatch.headers().clone());
    }
    let body = if let Some(body) = body {
        request = request.header(header::CONTENT_TYPE, "application/json");
        serde_json::to_vec(&body).unwrap_or_else(|_| b"{}".to_vec())
    } else {
        Vec::new()
    };
    let request = request.header(header::CONTENT_LENGTH, body.len())
        .body(http_body_util::Full::new(Bytes::from(body)));
    let Ok(request) = request else {
        return failed_caduceus_call(path, "caduceus-write-failed", started, Some(&dispatch));
    };
    match caduceus_exchange(stream, request, deadline).await {
        Ok((status, headers, body)) => match std::str::from_utf8(&body) {
            Ok(body) => project_caduceus_response(path, status.as_u16(), &headers, body, started.elapsed(), dispatch),
            Err(_) => failed_caduceus_call(path, "caduceus-read-failed", started, Some(&dispatch)),
        },
        Err(signal) => failed_caduceus_call(path, signal, started, Some(&dispatch)),
    }
}

fn project_caduceus_response(
    path: &str,
    status: u16,
    headers: &axum::http::HeaderMap,
    body_text: &str,
    io_duration: Duration,
    dispatch: load_trace::Dispatch,
) -> CaduceusHttpReadback {
    let status_valid = (100..=599).contains(&status);
    let provider = load_trace::parse_provider_headers(headers);
    let decode_started = load_trace::current().and_then(|scope| scope.stage_start());
    let parsed_body = serde_json::from_str(body_text).unwrap_or_else(|_| serde_json::json!({"raw": body_text}));
    let (body, body_context) = load_trace::capture_provider_body(parsed_body);
    let body_ok = body
        .get("ok")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(status_valid && status < 400);
    let ok = status_valid && status < 400 && body_ok;
    let first_missing_signal = if !status_valid {
        "caduceus-http-status-invalid".to_owned()
    } else {
        let door_signal = (!ok)
            .then(|| body.get("doorSignal").and_then(serde_json::Value::as_str))
            .flatten()
            .filter(|signal| *signal != "none");
        door_signal
            .or_else(|| body.get("firstMissingSignal")
                .or_else(|| body.get("first_missing_signal"))
                .and_then(serde_json::Value::as_str))
            .unwrap_or(if status < 400 && body_ok { "none" } else { "caduceus-http-not-ok" })
            .to_string()
    };
    load_trace::record_provider_response(
        &dispatch,
        provider,
        body_context,
        io_duration,
        decode_started.map(|started| started.elapsed()),
        ok,
        (!ok).then_some(first_missing_signal.as_str()),
    );
    CaduceusHttpReadback {
        ok,
        status,
        path: path.to_string(),
        body,
        first_missing_signal,
    }
}

fn failed_caduceus_call(path: &str, signal: &str, started: Instant, dispatch: Option<&load_trace::Dispatch>) -> CaduceusHttpReadback {
    if let Some(dispatch) = dispatch {
        load_trace::record_dispatch_failure(dispatch, started.elapsed(), signal);
    } else {
        load_trace::record_transport_failure(path, started.elapsed(), signal);
    }
    CaduceusHttpReadback {
        ok: false,
        status: 0,
        path: path.to_string(),
        body: serde_json::json!({"error": "caduceus-upstream-failed"}),
        first_missing_signal: signal.to_owned(),
    }
}

fn caduceus_failure_readback(path: &str, signal: &str) -> CaduceusHttpReadback {
    CaduceusHttpReadback {
        ok: false,
        status: StatusCode::SERVICE_UNAVAILABLE.as_u16(),
        path: path.to_owned(),
        body: serde_json::json!({"error": "caduceus-upstream-failed"}),
        first_missing_signal: signal.to_owned(),
    }
}


pub(crate) async fn hyalos_tail_readback(kind: Option<&str>, count: usize) -> CaduceusHttpReadback {
    let mut body = serde_json::json!({"count": count.clamp(1, 1000)});
    if let Some(kind) = kind { body["kind"] = serde_json::json!(kind); }
    caduceus_http_json("POST", "/api/v1/appliance/hyalos-appliance-log/read-the-newest-appliance-log-lines-filtered-by-kind-organ-world-level-and-ok", body, None).await
}

pub(crate) async fn hyalos_upload_history_readback() -> Option<Vec<serde_json::Value>> {
    let readback = caduceus_http_json("POST", "/api/v1/appliance/hyalos-appliance-log/read-the-newest-appliance-log-lines-filtered-by-kind-organ-world-level-and-ok", serde_json::json!({"kind": "upload", "organ": "file-ingress", "count": 100}), None).await;
    if !readback.ok || !(200..300).contains(&readback.status) {
        return None;
    }
    hyalos_upload_history_from_tail(&readback)
}

fn hyalos_upload_history_from_tail(readback: &CaduceusHttpReadback) -> Option<Vec<serde_json::Value>> {
    use serde_json::Value;

    fn order_key(row: &Value) -> (&str, Option<i64>) {
        // The door speaks UTC. Strip its zone suffix so an exact second sorts before its fractions.
        let at = row.get("at").and_then(Value::as_str).unwrap_or("");
        let utc = at.trim_end_matches('Z').trim_end_matches("+00:00");
        (utc, row.get("id").and_then(Value::as_i64))
    }

    let mut uploads = readback.body.get("events")?.as_array()?.iter().filter(|row| {
        row.get("organ").and_then(Value::as_str) == Some("file-ingress")
            && row.get("verb").and_then(Value::as_str) == Some("upload")
    }).collect::<Vec<_>>();
    uploads.sort_by_key(|row| std::cmp::Reverse(order_key(row)));

    let root = upload_root_path();
    let display_root = upload_display_root(&root);
    Some(uploads.into_iter().take(100).map(|row| {
        let family = row.get("families").and_then(|value| value.get("upload"));
        let field = |key| family.and_then(|value| value.get(key));
        let filename = |value: &Value| value.as_str().filter(|name| {
            !name.trim().is_empty() && *name != "." && *name != ".." && !name.contains(['/', '\\', '\0'])
        }).map(str::to_owned);
        let name = field("filename").and_then(filename)
            .or_else(|| row.get("target").and_then(filename))
            .unwrap_or_else(|| "A file (name not recorded)".to_owned());
        let folder = field("destination").and_then(Value::as_str)
            .and_then(|path| upload_resolve_path(&root, &display_root, path))
            .and_then(|path| path.strip_prefix(&root).ok().map(|relative| relative.display().to_string()))
            .map(|relative| if relative.is_empty() { "Storage root".to_owned() } else { relative })
            .unwrap_or_else(|| "Folder not recorded".to_owned());
        let size = field("bytes").and_then(Value::as_u64)
            .map(hyalos_upload_history_size).unwrap_or_else(|| "Size not recorded".to_owned());
        serde_json::json!({
            "name": name,
            "size": size,
            "folder": folder,
            "at": row.get("at").and_then(Value::as_str),
            "success": matches!(row.get("outcome").and_then(Value::as_str), Some("ok" | "success")),
        })
    }).collect())
}

fn hyalos_upload_history_size(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = 1024 * KIB;
    const GIB: u64 = 1024 * MIB;
    // At one decimal place, half a tenth of the smaller unit rounds up.
    const FIRST_MB: u64 = MIB - KIB / 20;
    const FIRST_GB: u64 = GIB - MIB / 20;

    let (scale, unit) = match bytes {
        0..=1023 => {
            let kilobytes = format!("{:.3}", bytes as f64 / KIB as f64);
            return format!("{} KB", kilobytes.trim_end_matches('0').trim_end_matches('.'));
        }
        FIRST_GB.. => (GIB, "GB"),
        FIRST_MB.. => (MIB, "MB"),
        _ => (KIB, "KB"),
    };
    format!("{:.1} {unit}", bytes as f64 / scale as f64)
}

pub(crate) async fn hyalos_clear_upload_history(headers: &axum::http::HeaderMap) -> CaduceusHttpReadback {
    admin_fragment_caduceus_json_request(
        headers,
        "POST",
        "/api/v1/log/clear",
        serde_json::json!({"kind": "change", "verb": "upload"}),
    ).await
}

fn hyalos_channel_clear_refusal_response(schema: &str, path: &str) -> Response {
    (
        StatusCode::GONE,
        Json(serde_json::json!({
            "schema": schema,
            "ok": false,
            "success": false,
            "accepted": false,
            "error": "hyalos-channel-append-only",
            "message": "Hyalos channel is append-only; log truncation is not permitted.",
            "path": path,
            "authority": "Coronatio Hyalos consumer",
            "firstMissingSignal": "hyalos-channel-append-only"
        })),
    )
        .into_response()
}


#[derive(Debug, Clone)]
pub(crate) struct AdminMutationResult {
    pub(crate) action: String,
    pub(crate) title: String,
    pub(crate) message: String,
    pub(crate) ok: bool,
    pub(crate) first_missing_signal: String,
}


fn admin_membrane_refusal_fragment(surface: &str, first_missing_signal: &str) -> String {
    format!(
        r#"<div class="update-status-container error" data-admin-membrane-refusal="true" data-cartridge-fault-kind="{}" data-og-affordance="toast-mapped-to-result-strip"><strong>Enter Admin Mode</strong><span>{}</span><code>{}</code></div>"#,
        html_escape(first_missing_signal),
        html_escape(surface),
        html_escape(first_missing_signal),
    )
}

fn admin_html_fragment_response(status: StatusCode, body: String) -> Response {
    let mut response = (status, Html(body)).into_response();
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(CROWN_CONTENT_SECURITY_POLICY));
    response
}

const KEYMAN_USER_KEYS_LIST: &str = "/api/v1/storage/keyman-vault/list-the-user-managed-keys-in-the-secrets-register";
const KEYMAN_USER_KEYS_PUT: &str = "/api/v1/storage/keyman-vault/set-a-named-value-into-the-keyman-vault-with-an-optional-about-note";
const KEYMAN_USER_KEYS_DELETE: &str = "/api/v1/storage/keyman-vault/delete-a-user-managed-key-from-the-keyman-vault-and-secrets-register";
const VAULT_AUTO_UNLOCK_POSTURE: &str = "/api/v1/storage/vault-unlock/set-vault-auto-unlock-posture-on-or-off";

pub(crate) async fn admin_user_keys_attendance_gate(
    mut request: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    if let Some(response) = admin_admission_refusal(request.headers()).await { return response; }
    let context = MutationRequestContext::attended_document_from_headers(request.headers());
    if context.document.is_none() || context.attendance.is_none() {
        return StatusCode::NOT_FOUND.into_response();
    }
    match mutation_authority().authorize(&context).await {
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
    let markup = async {
        let status = match action {
            Ok(Some(action)) => Some(action.status(&attendance).await?),
            Ok(None) => None,
            Err(message) => Some(message),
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
        Ok(render_admin_user_keys(entries.map(Vec::as_slice), presence, status, vault_auto_unlock_gate().await))
    }.await;
    let markup = match markup { Ok(markup) => markup, Err(()) => return expired_attendance_fragment_response() };
    admin_html_fragment_response(StatusCode::OK, markup)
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
    let status_error = status_message.is_some_and(|message| !matches!(message, "Key saved." | "Key deleted." | "PIA VPN credentials updated." | "Transmission credentials updated." | "Vault auto-unlock enabled." | "Vault auto-unlock disabled."));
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
const ADMIN_SERVICE_ACTION_TIMEOUT: Duration = Duration::from_secs(120);

fn admin_service_status_target(toggle_id: &str) -> Option<&'static str> {
    match toggle_id {
        "ssh-password-authentication" | "ssh-service" => Some(ADMIN_SSH_STATUS_PATH),
        "samba-file-sharing" => Some(ADMIN_SAMBA_STATUS_PATH),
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
    use maud::html;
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
        }.into_string()
    } else if readback.ok { "<p class=\"error\" data-admin-log-error>The appliance did not return activity events.</p>".to_string() }
    else { format!(r#"<p class="error" data-admin-log-error>Could not read activity: <code>{}</code></p>"#, html_escape(&readback.first_missing_signal)) };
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
    html! { section data-dialog-form-fields data-admin-log-page tabindex="0" aria-label="Activity events" { (filters) (maud::PreEscaped(page)) }
        div { div data-admin-log-clear-status role="status" {}
            div class="admin-log-footer" { div { (newer) (older) } div { (support) (clear) } }
        }
    }.into_string()
}

pub(crate) async fn admin_logs_fragment_route(headers: axum::http::HeaderMap, uri: Uri) -> Response {
    if let Some(response) = admin_admission_refusal(&headers).await { return response; }
    let (offset, limit, kind) = admin_log_pagination(&uri);
    let path = "/api/v1/appliance/hyalos-appliance-log/list-one-page-of-the-appliance-log-by-its-offset-and-limit";
    let context = MutationRequestContext::attended_document_from_headers(&headers);
    let (readback, level) = async {
        let attendance = match mutation_authority().authorize(&context).await {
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
    admin_html_fragment_response(StatusCode::OK, admin_logs_page_fragment(&readback, level, offset, limit, kind))
}

pub(crate) async fn admin_logs_clear_fragment_route(headers: axum::http::HeaderMap) -> Response {
    if let Some(response) = admin_admission_refusal(&headers).await { return response; }
    const PATH: &str = "/api/v1/log/clear";
    let attended_headers = headers.clone();
    let mut readback = caduceus_actuate_json(&mutation_authority(), &attended_headers, PATH, serde_json::json!({})).await;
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
        return admin_logs_fragment_route(headers, Uri::from_static("/admit/admin/action/view-logs")).await;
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
    admin_html_fragment_response(status, format!(r#"<p data-admin-log-clear-refusal>{message}</p>"#))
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

fn admin_restart_row(row: &serde_json::Value) -> Option<String> {
    use maud::html;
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
    let markup = html! {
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
    };
    Some(markup.into_string())
}

pub(crate) async fn admin_restart_list_fragment_route(headers: axum::http::HeaderMap) -> Response {
    if let Some(response) = admin_admission_refusal(&headers).await { return response; }
    const PATH: &str = "/api/v1/appliance/restartable";
    let readback = admin_fragment_caduceus_request(&headers, "GET", PATH).await;
    if readback.status == 401 { return expired_attendance_fragment_response(); }
    let rows = readback.body.get("restartable").and_then(serde_json::Value::as_array)
        .filter(|_| admin_control_confirmed(&readback))
        .and_then(|rows| rows.iter().map(admin_restart_row).collect::<Option<Vec<_>>>());
    let content = match rows {
        Some(rows) if rows.is_empty() => "<p>Nothing to restart.</p>".to_string(),
        Some(rows) => format!(r#"<ul class="admin-restart-rows" role="list">{}</ul>"#, rows.concat()),
        None => {
            let signal = admin_control_failure_signal(&readback, "caduceus-restartable-unconfirmed");
            format!(r#"<p role="status">Could not load the restart list: <code>{}</code></p>"#, html_escape(&signal))
        }
    };
    admin_html_fragment_response(StatusCode::OK, format!(
        r#"<section data-admin-restart-list aria-label="Restartable services">{content}</section>"#,
    ))
}

pub(crate) async fn admin_restart_service_fragment_route(headers: axum::http::HeaderMap, Path(name): Path<String>) -> Response {
    if let Some(response) = admin_admission_refusal(&headers).await { return response; }
    const PATH: &str = "/api/v1/appliance/restartable-services/restart-one-listed-face-or-guest-service-by-its-restartable-name";
    let readback = caduceus_actuate_json_with_timeout(
            &mutation_authority(), &headers, PATH, serde_json::json!({"name": name}), ADMIN_SERVICE_ACTION_TIMEOUT,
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
    admin_html_fragment_response(status, format!(
        r#"<span data-admin-restart-result data-ok="{ok}" data-first-missing-signal="{}"></span>"#,
        html_escape(&signal),
    ))
}

async fn admin_ssh_service_toggle_fragment(headers: axum::http::HeaderMap) -> Response {
    let (status_readback, ok, message, first_missing_signal) = async {
        let read_status = || admin_fragment_caduceus_request(&headers, "GET", ADMIN_SSH_STATUS_PATH);
        let before = read_status().await;
        let active = before.body.pointer("/readback/service/active")
            .and_then(serde_json::Value::as_bool)
            .filter(|_| admin_control_confirmed(&before));
        let (ok, message, signal) = if let Some(active) = active {
            let path = if active { "/api/v1/settings/ssh/off" } else { "/api/v1/settings/ssh/on" };
            let readback = caduceus_actuate_json_with_timeout(
                &mutation_authority(), &headers, path, serde_json::json!({}), ADMIN_SERVICE_ACTION_TIMEOUT,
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

pub(crate) async fn admin_toggle_fragment_route(headers: axum::http::HeaderMap, Path(toggle_id): Path<String>) -> impl IntoResponse {
    if admin_service_status_target(&toggle_id).is_some() {
        if let Some(response) = admin_admission_refusal(&headers).await { return response; }
    }
    if let Some(refusal) = admin_fragment_context_refusal(&headers) {
        let readback = mutation_refusal_readback("/api/v1/appliance/report", refusal);
        return admin_html_fragment_response(
            StatusCode::OK,
            render_admin_service_card_result_html(&toggle_id, Some(&readback), None),
        );
    }
    if toggle_id == "ssh-service" {
        return admin_ssh_service_toggle_fragment(headers).await;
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
        let read_status = || admin_fragment_caduceus_request(&headers, "GET", status_path);
        let mut before = read_status().await;
        let state = caduceus_admin_service_state(&read_id, &before);
        // An unavailable card also has enabled=false; that is not permission to ask for on.
        if !admin_control_confirmed(&before) || state.state == "Unavailable" {
            let signal = admin_control_failure_signal(&before, unknown_signal);
            before.ok = false;
            before.first_missing_signal = signal.clone();
            return (before, false, format!("Could not read {label} status; no change was requested."), signal);
        }
        let path = if state.enabled { off_path } else { on_path };
        let readback = caduceus_actuate_json_with_timeout(
            &mutation_authority(), &headers, path, serde_json::json!({}), ADMIN_SERVICE_ACTION_TIMEOUT,
        ).await;
        let ok = admin_control_confirmed(&readback);
        let (message, signal) = if ok {
            ("Caduceus accepted the mutation; card re-read real state.".to_string(), "none".to_string())
        } else {
            (format!("{label} could not be changed."), admin_control_failure_signal(&readback, "caduceus-action-unconfirmed"))
        };
        (read_status().await, ok, message, signal)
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

pub(crate) async fn admin_service_card_fragment_route(headers: axum::http::HeaderMap, Path(toggle_id): Path<String>) -> impl IntoResponse {
    if admin_service_status_target(&toggle_id).is_some() {
        if let Some(response) = admin_admission_refusal(&headers).await { return response; }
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
    let readback = if matches!(toggle_id.as_str(), "ssh-password-authentication" | "ssh-service" | "samba-file-sharing") {
        admin_fragment_caduceus_request(&headers, "GET", path).await
    } else {
        admin_fragment_caduceus_json_request(&headers, "POST", path, serde_json::json!({})).await
    };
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

pub(crate) async fn admin_action_fragment_route(headers: axum::http::HeaderMap, Path(action_id): Path<String>, request_method: Method) -> impl IntoResponse {
    let power = matches!(action_id.as_str(), "restart" | "shutdown");
    // This shared fragment route also accepts GET; a read must never send a power action.
    if power && request_method != Method::POST {
        return (StatusCode::METHOD_NOT_ALLOWED, [(header::ALLOW, "POST")]).into_response();
    }
    if admin_action_target(&action_id).is_some() {
        if let Some(response) = admin_admission_refusal(&headers).await { return response; }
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
                &mutation_authority(), &attended_headers, path, serde_json::json!({}), ADMIN_SERVICE_ACTION_TIMEOUT,
            ).await;
        readback.ok = admin_control_confirmed(&readback);
        if !readback.ok {
            readback.first_missing_signal = admin_control_failure_signal(&readback, "caduceus-action-unconfirmed");
        }
        readback
    } else if action_id == "update" {
        caduceus_mutation_readback(&headers, path).await
    } else {
        admin_fragment_caduceus_request(&headers, method, path).await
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
    let body = format!(
        r#"<div class="update-status-container {class}" data-admin-action-result-fragment="{}" data-admin-action-route="{}" data-og-affordance="toast-mapped-to-result-strip"><strong>{}</strong><span>{}</span><code>{}</code></div>"#,
        html_escape(&action_id),
        html_escape(path),
        html_escape(title),
        html_escape(message),
        html_escape(if readback.ok { "none" } else { &readback.first_missing_signal }),
    );
    admin_html_fragment_response(status, body)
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
