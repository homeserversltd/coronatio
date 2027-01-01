use std::sync::Arc;
use crate::bands::caduceus_access::AttendanceCacheService;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use crate::bands::contracts::AppState;
use super::CaduceusHttpReadback;
use axum::Json;
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use crate::bands::mutation_authority::{
    caduceus_actuate_json, caduceus_actuate_json_with_timeout, mutation_authority,
    mutation_response_status,
};
use serde::Deserialize;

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
    #[serde(default, alias = "owner_password")]
    owner_password: Option<String>,
    #[serde(default, alias = "confirm_evict_factory_skeleton_key")]
    confirm_evict_factory_skeleton_key: Option<bool>,
    #[serde(default, alias = "old_vault_password")]
    old_vault_password: Option<String>,
    #[serde(default, alias = "old_device_passwords")]
    old_device_passwords: Option<std::collections::BTreeMap<String, String>>,
}

fn keyman_text(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.trim().is_empty()).map(|value| value.trim().to_string())
}

pub(crate) fn redact_keyman_receipt(value: serde_json::Value) -> serde_json::Value {
    super::redact_receipt(value, super::ReceiptRedaction::KeymanFields)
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
            "ok": false,
            "firstMissingSignal": signal,
        })),
    )
}

// Allow time for the receipt after the companion door's stand-in child deadline (300 s).
const KEYMAN_MUTATION_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(310);

async fn keyman_mutation_readback(
    attendance_cache: &Arc<AttendanceCacheService>,
    headers: axum::http::HeaderMap,
    path: &'static str,
    body: serde_json::Value,
) -> CaduceusHttpReadback {
    caduceus_actuate_json_with_timeout(&mutation_authority(attendance_cache), &headers, path, body, KEYMAN_MUTATION_TIMEOUT).await
}

pub(crate) async fn caduceus_keyman_create_key_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(request): Json<KeymanDoorRequest>) -> impl IntoResponse {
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
        &state.attendance_cache,
        headers,
        "/api/v1/storage/keyman-vault/add-a-new-key-to-a-named-target-of-vault-external-or-both-under-a-named-strategy",
        body,
    ).await)
}

pub(crate) async fn caduceus_keyman_update_key_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(request): Json<KeymanDoorRequest>) -> impl IntoResponse {
    let (Some(device), Some(strategy), Some(current_password)) = (keyman_text(request.device), keyman_text(request.strategy), request.current_password.filter(|value| !value.is_empty())) else {
        return keyman_input_error("keyman-update-fields-required");
    };
    keyman_response(keyman_mutation_readback(
        &state.attendance_cache,
        headers,
        "/api/v1/storage/keyman-vault/rekey-the-named-device-under-a-named-strategy-with-the-current-password",
        serde_json::json!({"device": device, "strategy": strategy, "current_password": current_password}),
    ).await)
}

pub(crate) async fn caduceus_keyman_admin_password_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(request): Json<KeymanDoorRequest>) -> impl IntoResponse {
    let (Some(old_password), Some(new_password)) = (request.old_password.filter(|value| !value.is_empty()), request.new_password.filter(|value| !value.is_empty())) else {
        return keyman_input_error("keyman-admin-password-fields-required");
    };
    keyman_response(keyman_mutation_readback(
        &state.attendance_cache,
        headers,
        "/api/v1/storage/keyman-vault/set-the-keyman-admin-password-from-an-old-password-to-a-new-password",
        serde_json::json!({"old_password": old_password, "new_password": new_password}),
    ).await)
}

pub(crate) async fn caduceus_keyman_flip_breaker_route(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    request: Result<Json<KeymanDoorRequest>, JsonRejection>,
) -> impl IntoResponse {
    let (status, body) = match request {
        Ok(Json(KeymanDoorRequest { owner_password: Some(password), confirm_evict_factory_skeleton_key: Some(true), .. }))
            if !password.trim().is_empty() => {
            let readback = keyman_mutation_readback(
                &state.attendance_cache,
                headers,
                "/api/v1/storage/keyman-vault/evict-the-factory-skeleton-key-and-flip-the-ownership-breaker",
                serde_json::json!({"owner_password": &password, "confirm_evict_factory_skeleton_key": true}),
            ).await;
            let (status, Json(mut body)) = keyman_response(readback);
            // Keep the status classification, but scrub every upstream-controlled field
            // after projection, including object keys and the two outer strings.
            for name in ["receipt", "receiptFamily", "firstMissingSignal"] {
                super::redaction::withhold_echoed_secret(&mut body[name], &password);
            }
            (status, Json(body))
        }
        _ => keyman_input_error("keyman-breaker-fields-required"),
    };
    (status, [(header::CACHE_CONTROL, "no-store")], body)
}

pub(crate) async fn caduceus_keyman_key_status_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(_): Json<KeymanDoorRequest>) -> impl IntoResponse {
    keyman_response(caduceus_actuate_json(
        &mutation_authority(&state.attendance_cache), &headers,
        "/api/v1/storage/keyman-vault/status-the-keyman-vault-key-state",
        serde_json::json!({}),
    ).await)
}
