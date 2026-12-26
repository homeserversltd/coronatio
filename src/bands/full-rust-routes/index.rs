#[path = "upload.rs"]
mod upload;
#[path = "read.rs"]
mod read;
#[path = "dhcp.rs"]
mod dhcp;
#[path = "device-identity.rs"]
mod device_identity;
#[path = "unbound.rs"]
mod unbound;
#[path = "firewall.rs"]
mod firewall;
#[path = "wake-on-lan.rs"]
mod wake_on_lan;
#[path = "linker.rs"]
mod linker;
#[path = "backblaze.rs"]
mod backblaze;
#[path = "storage.rs"]
mod storage;
#[path = "network-notes.rs"]
mod network_notes;
#[path = "network-health.rs"]
mod network_health;
#[path = "power.rs"]
mod power;
#[path = "attendance.rs"]
mod attendance;
#[path = "portals.rs"]
mod portals;
#[path = "transmission.rs"]
mod transmission;

pub(crate) use device_identity::device_identity_payload;
pub(crate) use dhcp::{DEVICES_NUMBERS, DEVICES_NUMBERS_SAVE, devices_numbers_get, devices_numbers_save};
pub(crate) use linker::{linker_fragment_route, linker_transition_route, LinkerQuery};
pub(crate) use network_notes::canonical_network_note_mac;
pub(crate) use portals::{
    is_safe_service_name, portal_service_action_allowed, portal_service_is_allowlisted,
    read_portals_config,
};
pub(crate) use transmission::{
    transmission_keys_presence, TRANSMISSION_KEYS_READ_TARGET,
    TRANSMISSION_KEYS_REPLACE_TARGET,
};
pub(crate) use unbound::{devices_dns_gate, devices_dns_get, devices_dns_post};
pub(crate) use upload::{
    upload_display_root, upload_resolve_path, upload_root_path, upload_tree_fragment_route,
};

use attendance::attendance_limit_get_route;
use axum::{Json, Router};
use axum::body::{Body, Bytes};
use axum::extract::{Multipart, Path};
use axum::http::{Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use backblaze::{
    backblaze_bucket_delete_route, backblaze_bucket_post_route, backblaze_bucket_verify_route,
    backblaze_buckets_get_route, backblaze_config_get_route, backblaze_config_post_route,
    backblaze_item_delete_route, backblaze_item_post_route, backblaze_items_get_route,
    backblaze_run_bucket_route, backblaze_run_route, backblaze_snapshots_route,
    backblaze_status_route, backups_box_drives_eject_route, backups_box_drives_route,
    backups_box_drives_verify_route, backups_drives_route, backups_folders_route,
    backups_ledger_route, backups_pair_accept_route, backups_pair_ask_route,
    backups_pair_copy_route, backups_pair_revoke_route, backups_pairs_route,
    backups_skip_check_route,
};
use crate::bands::indicators;
use crate::bands::caduceus::{
    caduceus_http_json_with_attendance_and_document_timeout, hyalos_clear_upload_history,
    hyalos_upload_history_readback,
};
use crate::bands::caduceus_binary::{
    hestia_bundle_download_route, hestia_certificate_status_route, hestia_refresh_root_route,
};
use crate::bands::contracts::AppState;
use crate::bands::crown_law::{
    element_fragment_route, element_visibility_route, portal_kind_explain_route,
    portals_elements_fragment_route, stats_elements_fragment_route, update_mode_guide_route,
    your_own_tab_link_route,
};
use crate::bands::iris::Session;
use crate::bands::mutation_authority::{
    mutation_authority, mutation_context_refusal, mutation_refusal_readback,
    mutation_response_status, MutationRequestContext, portal_add_mutation_route,
    portal_delete_mutation_route, portal_edit_mutation_route,
};
use crate::bands::router_readback::session_projection_from_headers;
use crate::bands::routes::tab_visibility_route;
use crate::bands::upload_relay::{
    capture_upload_response, set_upload_projection_expected_sha256, UPLOAD_CHUNK_BODY_LIMIT,
    upload_chunk_route, upload_complete_route, upload_delete_route, upload_refusal_signal,
    upload_response_ok, upload_start_route,
};
use device_identity::{
    device_boundary_route, device_claim_route, device_dns_read_route, device_identity_admin,
    device_leases_route, device_reservations_route, device_roster_route,
};
use dhcp::{
    dhcp_pool_boundary_route, dhcp_read_route, dhcp_reservation_create_route,
    dhcp_reservation_delete_route, dhcp_reservation_update_route,
};
use firewall::{
    firewall_children_route, firewall_observed_route, firewall_register_route,
    firewall_unregister_route, firewall_way_route, firewall_whitelist_get_route,
    firewall_whitelist_set_route,
};
use network_health::network_health_route;
use network_notes::{network_notes_read_route, network_notes_write_route};
use portals::{
    portal_image_route, portal_service_control_route, portals_config_route,
    portals_factory_route,
};
use power::{
    power_calibration_get_route, power_calibration_post_route, power_calibration_reset_route,
    power_usage_route,
};
use read::{
    homeserver_logs_hyalos_route, indicator_legacy_read_route, internet_status_route,
    tailscale_config_route, tailscale_mutation_route,
};
use std::env;
use std::path::{Path as FsPath, PathBuf};
use storage::{
    storage_disk_census_route, storage_disk_health_route, storage_disk_wipe_route,
    storage_drive_add_route, storage_drive_remove_route, storage_forge_restore_route,
    storage_key_probe_route, storage_key_rekey_route, storage_nas_attach_route,
    storage_nas_detach_route, storage_nas_import_run_route, storage_nas_prefire_route,
    storage_nas_role_swap_route, storage_nas_setup_route, storage_partlabel_assign_route,
    storage_partlabel_unassign_route, storage_pin_verify_route, storage_shares_converge_route,
    storage_vault_unlock_route,
};
use transmission::{
    transmission_keys_replace_route, transmission_keys_rotate_route, transmission_keys_route,
    transmission_vpn_look_route, transmission_vpn_settings_get_route,
    transmission_vpn_settings_post_route,
};
use unbound::{
    dns_caduceus_mutation_route, dns_caduceus_read_route, dns_records_delete_route,
    dns_records_get_route, dns_records_post_route, dns_records_status_post_route,
};
use upload::{
    upload_blacklist_admin_route, upload_blacklist_update, upload_browse_hierarchical_route,
    upload_clobber_route, upload_clobber_update, upload_default_directory_route,
    upload_default_directory_update_route, upload_pin_required_route,
    upload_pin_required_update,
};
use wake_on_lan::wake_on_lan_wake_route;

pub(crate) fn full_rust_route_table() -> Router<AppState> {
    Router::new()
        .route("/api/tabs/visibility", post(tab_visibility_route))
        .route("/api/tabs/elements", put(element_visibility_route))
        .route("/api/tabs/elements/{tab_id}", get(element_fragment_route))
        .route("/api/stats/elements", get(stats_elements_fragment_route))
        .route("/api/portals/elements", get(portals_elements_fragment_route))
        .route("/api/explain/portal-kind", get(portal_kind_explain_route))
        .route("/api/explain/your-own-tab-link", get(your_own_tab_link_route))
        .route("/api/update/mode-guide", get(update_mode_guide_route))
        .route("/api/v1/storage/disk/census", get(storage_disk_census_route))
        .route("/api/v1/storage/disk/health", post(storage_disk_health_route))
        .route("/api/v1/storage/disk/wipe", post(storage_disk_wipe_route))
        .route("/api/v1/storage/vault/unlock", post(storage_vault_unlock_route))
        .route("/api/v1/storage/nas/setup", post(storage_nas_setup_route))
        .route("/api/v1/storage/nas/prefire", post(storage_nas_prefire_route))
        .route("/api/v1/storage/drive/add", post(storage_drive_add_route))
        .route("/api/v1/storage/drive/remove", post(storage_drive_remove_route))
        .route("/api/v1/storage/nas-import/run", post(storage_nas_import_run_route))
        .route("/api/v1/storage/shares/converge", post(storage_shares_converge_route))
        .route("/api/v1/storage/nas/attach", post(storage_nas_attach_route))
        .route("/api/v1/storage/nas/key/probe", post(storage_key_probe_route))
        .route("/api/v1/storage/nas/key/rekey", post(storage_key_rekey_route))
        .route("/api/v1/storage/disk/partlabel/assign", post(storage_partlabel_assign_route))
        .route("/api/v1/storage/disk/partlabel/unassign", post(storage_partlabel_unassign_route))
        .route("/api/v1/exousia/verify", post(storage_pin_verify_route))
        .route("/api/v1/storage/backup/forgejo/nas-restore", post(storage_forge_restore_route))
        .route("/api/v1/storage/nas/detach", post(storage_nas_detach_route))
        .route("/api/v1/storage/nas/role/swap", post(storage_nas_role_swap_route))
        .route("/api/admin/logs/homeserver", get(homeserver_logs_hyalos_route))
        .route("/api/admin/download-root-crt", get(hestia_bundle_download_route))
        .route("/api/admin/cert/status", get(hestia_certificate_status_route))
        .route("/api/admin/refresh-root-crt", post(hestia_refresh_root_route))

        .route("/api/status/services", get(indicator_legacy_read_route))
        .route("/api/status", get(internet_status_route))
        .route("/api/uptime", get(uptime_route))
        .route("/api/status/tailscale", get(indicator_legacy_read_route))
        .route("/api/status/tailscale/connect", post(tailscale_mutation_route))
        .route("/api/status/tailscale/authkey", post(tailscale_mutation_route))
        .route("/api/status/tailscale/disconnect", post(tailscale_mutation_route))
        .route("/api/status/tailscale/enable", post(tailscale_mutation_route))
        .route("/api/status/tailscale/disable", post(tailscale_mutation_route))
        .route("/api/status/tailscale/config", get(tailscale_config_route).post(tailscale_mutation_route))
        .route("/api/status/tailscale/update-tailnet", post(tailscale_mutation_route))
        .route("/api/status/vpn/pia", get(indicator_legacy_read_route))
        .route("/api/status/vpn/transmission", get(indicator_legacy_read_route))
        .route("/api/status/vpn/look", post(transmission_vpn_look_route))
        .route("/api/transmission/keys", get(transmission_keys_route))
        .route("/api/transmission/keys/replace", post(transmission_keys_replace_route))
        .route("/api/transmission/keys/rotate", post(transmission_keys_rotate_route))
        .route("/api/v1/transmission/vpn/settings", get(transmission_vpn_settings_get_route).post(transmission_vpn_settings_post_route))
        .route("/api/files/browse-hierarchical", get(upload_browse_hierarchical_route))
        .route("/api/files/upload", post(upload_file_route).layer(axum::extract::DefaultBodyLimit::disable()))
        .route("/api/files/upload/start", post(upload_start_route))
        .route(
            "/api/files/upload/{upload_id}/chunk/{index}",
            post(upload_chunk_route)
                .layer(tower_http::limit::RequestBodyLimitLayer::new(UPLOAD_CHUNK_BODY_LIMIT)),
        )
        .route("/api/files/upload/{upload_id}/complete", post(upload_complete_route))
        .route("/api/files/upload/{upload_id}", delete(upload_delete_route))
        .route("/api/upload/history", get(upload_history_admin_route))
        .route("/api/upload/history/clear", post(upload_admin_mutation_route))
        .route("/api/upload/default-directory", get(upload_default_directory_route).post(upload_default_directory_update_route))
        .route("/api/upload/blacklist/list", get(upload_blacklist_admin_route))
        .route("/api/upload/blacklist/update", put(upload_admin_mutation_route))
        .route("/api/upload/pin-required-status", get(upload_pin_required_route).post(upload_admin_mutation_route))
        .route("/api/upload/clobber-status", get(upload_clobber_route).post(upload_admin_mutation_route))
        .route("/api/portals", get(portals_config_route).post(portal_add_mutation_route))
        .route(
            "/api/portals/{portal_name}",
            put(portal_edit_mutation_route)
                .delete(portal_delete_mutation_route)
                // Named portals have mutation handlers, but no API read handler.
                .fallback(|method: Method| async move {
                    if method == Method::GET || method == Method::HEAD {
                        StatusCode::NOT_FOUND
                    } else {
                        StatusCode::METHOD_NOT_ALLOWED
                    }
                }),
        )
        .route("/api/portals/factory", get(portals_factory_route))
        .route("/api/service/control", post(portal_service_control_route))
        .route("/api/portals/images/{filename}", get(portal_image_route))
        .route("/api/status/internet/speedtest", post(internet_speedtest_route))
        .route("/api/status/power/usage", get(power_usage_route))
        .route("/status/power/usage", get(power_usage_route))
        .route("/api/status/power/calibration", get(power_calibration_get_route).post(power_calibration_post_route))
        .route("/api/status/power/calibration/reset", post(power_calibration_reset_route))
        .route("/api/status/attendance/limit", get(attendance_limit_get_route))
        .route("/api/network/notes", get(network_notes_read_route).put(network_notes_write_route))
        .route("/api/network/health", get(network_health_route))
        .route("/api/wakeonlan/wake", post(wake_on_lan_wake_route))
        .route("/api/network/device", get(device_roster_route))
        .route("/api/network/device/claim", post(device_claim_route))
        .route("/api/network/dhcp/boundary", get(device_boundary_route))
        .route("/api/network/dhcp/leases", get(device_leases_route))
        .route("/api/network/dhcp/reservations", get(device_reservations_route))
        .route("/api/network/dns/read", get(device_dns_read_route))
        .route("/api/dhcp/status", get(dhcp_read_route))
        .route("/api/dhcp/leases", get(dhcp_read_route))
        .route("/api/dhcp/reservations", get(dhcp_read_route).post(dhcp_reservation_create_route))
        .route("/api/dhcp/reservations/{reservation_id}", put(dhcp_reservation_update_route).delete(dhcp_reservation_delete_route))
        .route("/api/dhcp/config", get(dhcp_read_route))
        .route("/api/dhcp/health", get(dhcp_read_route))
        .route("/api/dhcp/statistics", get(dhcp_read_route))
        .route("/api/dhcp/pool-boundary", get(dhcp_read_route).post(dhcp_pool_boundary_route))
        .route("/api/dns/records", get(dns_records_get_route).post(dns_records_post_route))
        .route("/api/dns/records/status", post(dns_records_status_post_route))
        .route("/api/dns/records/{name}", delete(dns_records_delete_route))
        .route("/api/v1/network/dns/read", get(dns_caduceus_read_route))
        .route("/api/v1/network/dns/resolver/status", get(dns_caduceus_read_route))
        .route("/api/v1/network/dns/device-name/create", post(dns_caduceus_mutation_route))
        .route("/api/v1/network/identity/device/add", post(dns_caduceus_mutation_route))
        .route("/api/v1/network/identity/device/plan", post(dns_caduceus_mutation_route))
        .route("/api/v1/network/dns/device-name/remove", post(dns_caduceus_mutation_route))
        .route("/api/v1/network/dns/blocklist/update", post(dns_caduceus_mutation_route))
        .route("/api/v1/network/dns/blocklist/source/add", post(dns_caduceus_mutation_route))
        .route("/api/v1/network/dns/blocklist/source/remove", post(dns_caduceus_mutation_route))
        .route("/api/v1/network/dns/adblock", post(dns_caduceus_mutation_route))
        .route("/api/v1/network/dns/upstream", post(dns_caduceus_mutation_route))
        .route("/api/firewall/observed", get(firewall_observed_route))
        .route("/api/firewall/children", get(firewall_children_route).post(firewall_register_route))
        .route("/api/firewall/way", post(firewall_way_route))
        .route("/api/firewall/children/{mac}", delete(firewall_unregister_route))
        .route("/api/firewall/children/{mac}/whitelist", get(firewall_whitelist_get_route).put(firewall_whitelist_set_route))
        .route("/api/backups/ledger", post(backups_ledger_route))
        .route("/api/backups/drives", post(backups_drives_route))
        .route("/api/backups/pairs", post(backups_pairs_route))
        .route("/api/backups/pairs/ask", post(backups_pair_ask_route))
        .route("/api/backups/pairs/accept", post(backups_pair_accept_route))
        .route("/api/backups/pairs/revoke", post(backups_pair_revoke_route))
        .route("/api/backups/pairs/copy-now", post(backups_pair_copy_route))
        .route("/api/backups/box-drives", post(backups_box_drives_route))
        .route("/api/backups/box-drives-verify", post(backups_box_drives_verify_route))
        .route("/api/backups/box-drives/eject", post(backups_box_drives_eject_route))
        .route("/api/backups/folders", post(backups_folders_route))
        .route("/api/backups/skip-check", post(backups_skip_check_route))
        .route("/api/backblaze/status", get(backblaze_status_route))
        .route("/api/backblaze/snapshots", get(backblaze_snapshots_route))
        .route("/api/backblaze/run", post(backblaze_run_route))
        .route("/api/backblaze/config", get(backblaze_config_get_route).post(backblaze_config_post_route))
        .route("/api/backblaze/buckets", get(backblaze_buckets_get_route).post(backblaze_bucket_post_route))
        .route("/api/backblaze/buckets/{bucket}", delete(backblaze_bucket_delete_route))
        .route("/api/backblaze/buckets/{bucket}/verify", post(backblaze_bucket_verify_route))
        .route("/api/backblaze/buckets/{bucket}/items", get(backblaze_items_get_route).post(backblaze_item_post_route).delete(backblaze_item_delete_route))
        .route("/api/backblaze/buckets/{bucket}/run", post(backblaze_run_bucket_route))
}

// Axum 0.7 treated any JSON extraction failure as a missing optional body.
// Keep that policy for handlers that supply their own defaults or refusals.
pub(crate) struct OptionalJson<T>(Option<Json<T>>);

impl<T, S> axum::extract::FromRequest<S> for OptionalJson<T>
where
    T: serde::de::DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = std::convert::Infallible;

    async fn from_request(request: axum::extract::Request, state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(Json::<T>::from_request(request, state).await.ok()))
    }
}

const MULTIPART_UPLOAD_CHUNK_SIZE: u64 = 4 * 1024 * 1024;
const MULTIPART_UPLOAD_FRAME_SIZE: usize = 64 * 1024;

struct TransientUploadSpool {
    path: PathBuf,
}

impl Drop for TransientUploadSpool {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn create_transient_upload_spool() -> Result<(TransientUploadSpool, tokio::fs::File), String> {
    use std::os::unix::fs::OpenOptionsExt as _;
    let path = env::temp_dir().join(format!(
        "coronatio-upload-{}-{}",
        std::process::id(),
        uuid::Uuid::new_v4()
    ));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true).mode(0o600);
    let file = options
        .open(&path)
        .map_err(|_| "upload-spool-create-failed".to_string())?;
    Ok((TransientUploadSpool { path }, tokio::fs::File::from_std(file)))
}

async fn multipart_upload_body_range(
    path: &FsPath,
    offset: u64,
    length: u64,
) -> Result<Body, String> {
    let mut file = tokio::fs::File::open(path)
        .await
        .map_err(|_| "upload-spool-open-failed".to_string())?;
    tokio::io::AsyncSeekExt::seek(&mut file, std::io::SeekFrom::Start(offset))
        .await
        .map_err(|_| "upload-spool-seek-failed".to_string())?;
    let stream = futures_util::stream::try_unfold((file, length), |(mut file, remaining)| async move {
        if remaining == 0 {
            return Ok(None);
        }
        let mut buffer = vec![0u8; remaining.min(MULTIPART_UPLOAD_FRAME_SIZE as u64) as usize];
        let read = tokio::io::AsyncReadExt::read(&mut file, &mut buffer).await?;
        if read == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "upload spool ended before the declared chunk range",
            ));
        }
        buffer.truncate(read);
        Ok(Some((Bytes::from(buffer), (file, remaining - read as u64))))
    });
    Ok(Body::from_stream(stream))
}

fn upload_forward_headers(
    source: &axum::http::HeaderMap,
    content_type: Option<&'static str>,
) -> axum::http::HeaderMap {
    let mut headers = source.clone();
    headers.remove(axum::http::header::CONTENT_LENGTH);
    headers.remove(axum::http::header::CONTENT_TYPE);
    if let Some(content_type) = content_type {
        headers.insert(
            axum::http::header::CONTENT_TYPE,
            axum::http::HeaderValue::from_static(content_type),
        );
    }
    headers
}

fn upload_submit_response(
    status: StatusCode,
    ok: bool,
    filename: &str,
    byte_count: u64,
    destination: &str,
    caduceus: serde_json::Value,
) -> Response {
    let status = if !ok && status.is_success() {
        StatusCode::SERVICE_UNAVAILABLE
    } else {
        status
    };
    let signal = if ok {
        "none".to_string()
    } else {
        upload_refusal_signal(Some(&caduceus))
    };
    (
        status,
        Json(serde_json::json!({
            "schema": "coronatio.upload.submit.v1",
            "ok": ok,
            "accepted": ok,
            "filename": filename,
            "bytes": byte_count,
            "destination": destination,
            "authority": "Coronatio Rust upload route to Caduceus",
            "caduceus": caduceus,
            "firstMissingSignal": signal
        })),
    )
        .into_response()
}

async fn upload_file_route(headers: axum::http::HeaderMap, mut multipart: Multipart) -> Response {
    let mut filename = "upload.bin".to_string();
    let mut destination = "/mnt/nas".to_string();
    let mut spool: Option<TransientUploadSpool> = None;
    let mut byte_count = 0u64;
    let mut payload_sha256: Option<String> = None;

    loop {
        let mut field = match multipart.next_field().await {
            Ok(Some(field)) => field,
            Ok(None) => break,
            Err(error) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({
                        "schema": "coronatio.upload.error.v1",
                        "ok": false,
                        "error": error.to_string(),
                        "firstMissingSignal": "upload-form-read-failed"
                    })),
                )
                    .into_response();
            }
        };
        let name = field.name().unwrap_or("").to_string();
        if name == "path" || name == "destination" {
            if let Ok(text) = field.text().await {
                if !text.trim().is_empty() {
                    destination = text.trim().to_string();
                }
            }
            continue;
        }
        if name == "file" {
            if let Some(raw_name) = field.file_name() {
                filename = raw_name.to_string();
            }
            let (next_spool, mut output) = match create_transient_upload_spool() {
                Ok(spool) => spool,
                Err(signal) => {
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(serde_json::json!({
                            "schema": "coronatio.upload.error.v1",
                            "ok": false,
                            "firstMissingSignal": signal
                        })),
                    )
                        .into_response();
                }
            };
            use sha2::Digest as _;
            let mut hasher = sha2::Sha256::new();
            let mut next_byte_count = 0u64;
            loop {
                let chunk = match field.chunk().await {
                    Ok(Some(chunk)) => chunk,
                    Ok(None) => break,
                    Err(error) => {
                        return (
                            StatusCode::BAD_REQUEST,
                            Json(serde_json::json!({
                                "schema": "coronatio.upload.error.v1",
                                "ok": false,
                                "error": error.to_string(),
                                "firstMissingSignal": "upload-form-read-failed"
                            })),
                        )
                            .into_response();
                    }
                };
                if tokio::io::AsyncWriteExt::write_all(&mut output, &chunk).await.is_err() {
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(serde_json::json!({
                            "schema": "coronatio.upload.error.v1",
                            "ok": false,
                            "firstMissingSignal": "upload-spool-write-failed"
                        })),
                    )
                        .into_response();
                }
                let Some(count) = next_byte_count.checked_add(chunk.len() as u64) else {
                    return (
                        StatusCode::BAD_REQUEST,
                        Json(serde_json::json!({
                            "schema": "coronatio.upload.error.v1",
                            "ok": false,
                            "firstMissingSignal": "upload-size-overflow"
                        })),
                    )
                        .into_response();
                };
                next_byte_count = count;
                hasher.update(&chunk);
            }
            if tokio::io::AsyncWriteExt::flush(&mut output).await.is_err() {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({
                        "schema": "coronatio.upload.error.v1",
                        "ok": false,
                        "firstMissingSignal": "upload-spool-flush-failed"
                    })),
                )
                    .into_response();
            }
            drop(output);
            spool = Some(next_spool);
            byte_count = next_byte_count;
            payload_sha256 = Some(hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect());
        }
    }

    if spool.is_none() || byte_count == 0 {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "schema": "coronatio.upload.error.v1",
                "ok": false,
                "error": "file field is empty or missing",
                "firstMissingSignal": "upload-file-missing"
            })),
        )
            .into_response();
    }

    let start_body = serde_json::json!({
        "filename": filename,
        "total_size": byte_count,
        "target_dir": destination,
        "chunk_size": MULTIPART_UPLOAD_CHUNK_SIZE
    });
    let start_headers = upload_forward_headers(&headers, Some("application/json"));
    let start_response = upload_start_route(start_headers, Body::from(start_body.to_string())).await;
    let (start_response, start_readback) = capture_upload_response(start_response).await;
    let start_status = start_response.status();
    if !upload_response_ok(start_status, start_readback.as_ref()) {
        return start_response;
    }
    let Some(start_readback) = start_readback else {
        return upload_submit_response(
            start_status,
            false,
            &filename,
            byte_count,
            &destination,
            serde_json::json!({"ok":false,"firstMissingSignal":"upload-start-response-invalid"}),
        );
    };
    let upload_id = start_readback
        .get("upload_id")
        .or_else(|| start_readback.get("uploadId"))
        .or_else(|| start_readback.get("id"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_string);
    let Some(upload_id) = upload_id else {
        return upload_submit_response(
            StatusCode::BAD_GATEWAY,
            false,
            &filename,
            byte_count,
            &destination,
            serde_json::json!({"ok":false,"firstMissingSignal":"upload-start-id-missing"}),
        );
    };
    if let Some(sha256) = payload_sha256 {
        set_upload_projection_expected_sha256(&upload_id, sha256);
    }

    let spool = spool.expect("a non-empty file field created a transient spool");
    let mut offset = 0u64;
    let mut index = 0u64;
    while offset < byte_count {
        let chunk_bytes = (byte_count - offset).min(MULTIPART_UPLOAD_CHUNK_SIZE);
        let body = match multipart_upload_body_range(&spool.path, offset, chunk_bytes).await {
            Ok(body) => body,
            Err(signal) => {
                let abort_headers = upload_forward_headers(&headers, None);
                let _ = upload_delete_route(
                    Path(upload_id.clone()),
                    abort_headers,
                    Body::empty(),
                )
                .await;
                return upload_submit_response(
                    StatusCode::SERVICE_UNAVAILABLE,
                    false,
                    &filename,
                    byte_count,
                    &destination,
                    serde_json::json!({"ok":false,"firstMissingSignal":signal}),
                );
            }
        };
        let chunk_headers = upload_forward_headers(&headers, Some("application/octet-stream"));
        let chunk_response = upload_chunk_route(
            Path((upload_id.clone(), index.to_string())),
            chunk_headers,
            body,
        )
        .await;
        let (chunk_response, chunk_readback) = capture_upload_response(chunk_response).await;
        if !chunk_response.status().is_success() {
            let abort_headers = upload_forward_headers(&headers, None);
            let _ = upload_delete_route(
                Path(upload_id.clone()),
                abort_headers,
                Body::empty(),
            )
            .await;
            return upload_submit_response(
                chunk_response.status(),
                false,
                &filename,
                byte_count,
                &destination,
                chunk_readback.unwrap_or_else(|| serde_json::json!({
                    "ok": false,
                    "firstMissingSignal": "upload-chunk-response-invalid"
                })),
            );
        }
        offset += chunk_bytes;
        index += 1;
    }

    let complete_headers = upload_forward_headers(&headers, None);
    let complete_response = upload_complete_route(
        Path(upload_id),
        complete_headers,
        Body::empty(),
    )
    .await;
    let (complete_response, complete_readback) = capture_upload_response(complete_response).await;
    let complete_status = complete_response.status();
    let complete_readback = complete_readback.unwrap_or_else(|| serde_json::json!({
        "ok": false,
        "firstMissingSignal": "upload-complete-response-invalid"
    }));
    let ok = complete_status.is_success()
        && complete_readback.get("ok").and_then(serde_json::Value::as_bool) == Some(true);
    upload_submit_response(
        complete_status,
        ok,
        &filename,
        byte_count,
        &destination,
        complete_readback,
    )
}


pub(crate) fn upload_admin_read_refusal_response(path: &str) -> Response {
    (StatusCode::UNAUTHORIZED, Json(serde_json::json!({"schema": "coronatio.upload.admin.read.refusal.v1", "success": false, "accepted": false, "family": "file-ingress", "error": "admin-session-required", "firstMissingSignal": "admin-session-required", "path": path}))).into_response()
}

async fn upload_history_admin_route(headers: axum::http::HeaderMap) -> Response {
    if session_projection_from_headers(&headers).await != Session::Admin { return upload_admin_read_refusal_response("/api/upload/history"); }
    upload_history_route().await.into_response()
}

async fn upload_history_route() -> impl IntoResponse {
    match hyalos_upload_history_readback().await {
        Some(history) => (StatusCode::OK, Json(serde_json::json!({
            "schema": "coronatio.upload.history.v1",
            "ok": true,
            "history": history,
        }))),
        _ => (StatusCode::SERVICE_UNAVAILABLE, Json(serde_json::json!({
            "schema": "coronatio.upload.history.v1",
            "ok": false,
            "message": "Could not load upload history. Try again.",
        }))),
    }
}

async fn clear_upload_history_route(headers: axum::http::HeaderMap) -> Response {
    let readback = hyalos_clear_upload_history(&headers).await;
    let ok = readback.ok && (200..300).contains(&readback.status)
        && readback.body.get("ok").and_then(serde_json::Value::as_bool) == Some(true);
    let (status, message) = if ok {
        (StatusCode::OK, "Upload history cleared.")
    } else {
        match StatusCode::from_u16(readback.status) {
            Ok(status) if status.is_client_error() => (status, "This device refused to clear upload history."),
            Ok(status) if status.is_server_error() => (status, "Could not clear upload history. Try again."),
            _ => (StatusCode::SERVICE_UNAVAILABLE, "Could not clear upload history. Try again."),
        }
    };
    (status, Json(serde_json::json!({
        "schema": "coronatio.upload.history.clear.v1",
        "ok": ok,
        "message": message,
    }))).into_response()
}

async fn uptime_route() -> impl IntoResponse {
    let readback = indicators::caduceus_stats_sample().await;
    let (uptime_seconds, first_missing_signal) = match readback {
        sample if sample.ok => {
            let seconds = sample.body.get("uptime")
                .and_then(|uptime| uptime.get("seconds"))
                .and_then(serde_json::Value::as_f64)
                .map(|seconds| seconds.round() as u64);
            let signal = if seconds.is_some() { "none" } else { "uptime-unavailable" };
            (seconds, signal.to_string())
        }
        sample => (None, sample.first_missing_signal),
    };
    let uptime = uptime_seconds
        .map(format_duration)
        .unwrap_or_else(|| "uptime unavailable".to_string());
    (
        StatusCode::OK,
        Json(serde_json::json!({
            "schema": "coronatio.uptime.v1",
            "ok": uptime_seconds.is_some(),
            "path": "/api/uptime",
            "uptime": uptime,
            "uptimeSeconds": uptime_seconds,
            "firstMissingSignal": first_missing_signal
        })),
    )
        .into_response()
}

fn format_duration(mut seconds: u64) -> String {
    let days = seconds / 86_400;
    seconds %= 86_400;
    let hours = seconds / 3_600;
    seconds %= 3_600;
    let minutes = seconds / 60;
    if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else {
        format!("{minutes}m")
    }
}

async fn upload_admin_mutation_route(headers: axum::http::HeaderMap, method: Method, uri: Uri, body: Bytes) -> Response {
    let path = uri.path();
    if let Some(refusal) = mutation_context_refusal(&headers) {
        let caduceus = mutation_refusal_readback(path, refusal);
        return (mutation_response_status(&caduceus), Json(serde_json::json!({
            "schema": "coronatio.homeserver.route.mutation.v1",
            "ok": false,
            "accepted": false,
            "method": method.as_str(),
            "path": path,
            "family": homeserver_route_family(path),
            "authority": "Caduceus staff transition membrane",
            "caduceus": caduceus,
            "firstMissingSignal": caduceus.first_missing_signal,
        }))).into_response();
    }
    if path == "/api/upload/history/clear" {
        return clear_upload_history_route(headers).await;
    }
    let payload = serde_json::from_slice(&body).unwrap_or_else(|_| serde_json::json!({}));
    match path {
        "/api/upload/blacklist/update" => upload_blacklist_update(&headers, payload).await,
        "/api/upload/pin-required-status" => upload_pin_required_update(&headers, payload).await,
        "/api/upload/clobber-status" => upload_clobber_update(&headers, payload).await,
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn internet_speedtest_route(headers: axum::http::HeaderMap) -> Response {
    let path = "/api/status/internet/speedtest";
    if let Some(refusal) = device_identity_admin(&headers, path).await {
        return refusal;
    }
    // Caduceus answers the named POST speedtest door with caduceus.network.speedtest.v1:
    // ok, download and upload in Mbps, latency in ms, mutationPerformed false,
    // firstMissingSignal. The face reads exactly download, upload, latency and
    // firstMissingSignal, so the receipt passes through unchanged. Coronatio's
    // own door stays POST behind the admin session; the downstream verb is
    // the actuator's, not a reason to relax the caller's gate.
    let readback = async {
        let target = "/api/v1/network/seat-bandwidth/capture-a-speedtest-of-download-upload-and-latency-from-this-seat";
        let context = MutationRequestContext::from_headers(&headers);
        match mutation_authority().authorize(&context).await {
            Ok(attendance) => caduceus_http_json_with_attendance_and_document_timeout(
                "POST", target, serde_json::json!({}),
                Some(&attendance.proof), Some(&attendance.document),
                std::time::Duration::from_secs(120),
            ).await,
            Err(refusal) => mutation_refusal_readback(target, refusal),
        }
    }.await;
    if readback.ok {
        return (StatusCode::OK, Json(readback.body)).into_response();
    }
    (mutation_response_status(&readback), Json(readback.body)).into_response()
}

pub(crate) fn homeserver_route_family(path: &str) -> &'static str {
    if path.contains("/storage/") || path.contains("/vault") || path.contains("/crypto") || path.contains("/keyman") {
        "admin-storage"
    } else if path.contains("/updates") || path.contains("/system/update") || path.contains("/backup") {
        "update-and-backup"
    } else if path.contains("tailscale") || path.contains("vpn") || path.contains("network") || path.contains("dhcp") || path.contains("kea") || path.contains("wakeonlan") {
        "network-control"
    } else if path.contains("upload") || path.contains("files") {
        "file-ingress"
    } else if path.contains("portals") || path.contains("service/control") {
        "portal-service"
    } else if path.contains("tabs") || path.contains("setstarredtab") {
        "tab-registry"
    } else {
        "crown-route"
    }
}
