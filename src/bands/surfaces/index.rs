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

pub(crate) use attendance::cached_attendance_limit_seconds;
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

pub(crate) use read::homeserver_route_family;
use read::OptionalJson;

use axum::Router;
use axum::http::{Method, StatusCode};
use axum::routing::{delete, get, post, put};
use crate::bands::caduceus_binary::{
    hestia_bundle_download_route, hestia_certificate_status_route, hestia_refresh_root_route,
};
use crate::bands::contracts::AppState;
use crate::bands::crown_law::{
    element_fragment_route, element_visibility_route, portal_kind_explain_route,
    portals_elements_fragment_route, stats_elements_fragment_route, update_mode_guide_route,
    your_own_tab_link_route,
};
use crate::bands::mutation_authority::{
    portal_add_mutation_route, portal_delete_mutation_route, portal_edit_mutation_route,
};
use crate::bands::routes::tab_visibility_route;
use crate::bands::upload_relay::{
    upload_chunk_route, upload_complete_route, upload_delete_route, upload_start_route,
    UPLOAD_CHUNK_BODY_LIMIT,
};

pub(crate) fn surface_route_table() -> Router<AppState> {
    Router::new()
        .route("/api/tabs/visibility", post(tab_visibility_route))
        .route("/api/tabs/elements", put(element_visibility_route))
        .route("/api/tabs/elements/{tab_id}", get(element_fragment_route))
        .route("/api/stats/elements", get(stats_elements_fragment_route))
        .route("/api/portals/elements", get(portals_elements_fragment_route))
        .route("/api/explain/portal-kind", get(portal_kind_explain_route))
        .route("/api/explain/your-own-tab-link", get(your_own_tab_link_route))
        .route("/api/update/mode-guide", get(update_mode_guide_route))
        .route("/api/v1/storage/disk/census", get(storage::storage_disk_census_route))
        .route("/api/v1/storage/disk/health", post(storage::storage_disk_health_route))
        .route("/api/v1/storage/disk/wipe", post(storage::storage_disk_wipe_route))
        .route("/api/v1/storage/vault/unlock", post(storage::storage_vault_unlock_route))
        .route("/api/v1/storage/nas/setup", post(storage::storage_nas_setup_route))
        .route("/api/v1/storage/nas/prefire", post(storage::storage_nas_prefire_route))
        .route("/api/v1/storage/drive/add", post(storage::storage_drive_add_route))
        .route("/api/v1/storage/drive/remove", post(storage::storage_drive_remove_route))
        .route("/api/v1/storage/nas-import/run", post(storage::storage_nas_import_run_route))
        .route("/api/v1/storage/shares/converge", post(storage::storage_shares_converge_route))
        .route("/api/v1/storage/nas/attach", post(storage::storage_nas_attach_route))
        .route("/api/v1/storage/nas/key/probe", post(storage::storage_key_probe_route))
        .route("/api/v1/storage/nas/key/rekey", post(storage::storage_key_rekey_route))
        .route("/api/v1/storage/disk/partlabel/assign", post(storage::storage_partlabel_assign_route))
        .route("/api/v1/storage/disk/partlabel/unassign", post(storage::storage_partlabel_unassign_route))
        .route("/api/v1/exousia/verify", post(storage::storage_pin_verify_route))
        .route("/api/v1/storage/backup/forgejo/nas-restore", post(storage::storage_forge_restore_route))
        .route("/api/v1/storage/nas/detach", post(storage::storage_nas_detach_route))
        .route("/api/v1/storage/nas/role/swap", post(storage::storage_nas_role_swap_route))
        .route("/api/admin/logs/homeserver", get(read::homeserver_logs_hyalos_route))
        .route("/api/admin/download-root-crt", get(hestia_bundle_download_route))
        .route("/api/admin/cert/status", get(hestia_certificate_status_route))
        .route("/api/admin/refresh-root-crt", post(hestia_refresh_root_route))

        .route("/api/status/services", get(read::indicator_legacy_read_route))
        .route("/api/status", get(read::internet_status_route))
        .route("/api/uptime", get(read::uptime_route))
        .route("/api/status/tailscale", get(read::indicator_legacy_read_route))
        .route("/api/status/tailscale/connect", post(read::tailscale_mutation_route))
        .route("/api/status/tailscale/authkey", post(read::tailscale_mutation_route))
        .route("/api/status/tailscale/disconnect", post(read::tailscale_mutation_route))
        .route("/api/status/tailscale/enable", post(read::tailscale_mutation_route))
        .route("/api/status/tailscale/disable", post(read::tailscale_mutation_route))
        .route("/api/status/tailscale/config", get(read::tailscale_config_route).post(read::tailscale_mutation_route))
        .route("/api/status/tailscale/update-tailnet", post(read::tailscale_mutation_route))
        .route("/api/status/vpn/pia", get(read::indicator_legacy_read_route))
        .route("/api/status/vpn/transmission", get(read::indicator_legacy_read_route))
        .route("/api/status/vpn/look", post(transmission::transmission_vpn_look_route))
        .route("/api/transmission/keys", get(transmission::transmission_keys_route))
        .route("/api/transmission/keys/replace", post(transmission::transmission_keys_replace_route))
        .route("/api/transmission/keys/rotate", post(transmission::transmission_keys_rotate_route))
        .route("/api/v1/transmission/vpn/settings", get(transmission::transmission_vpn_settings_get_route).post(transmission::transmission_vpn_settings_post_route))
        .route("/api/files/browse-hierarchical", get(upload::upload_browse_hierarchical_route))
        .route("/api/files/upload", post(upload::upload_file_route).layer(axum::extract::DefaultBodyLimit::disable()))
        .route("/api/files/upload/start", post(upload_start_route))
        .route(
            "/api/files/upload/{upload_id}/chunk/{index}",
            post(upload_chunk_route)
                .layer(tower_http::limit::RequestBodyLimitLayer::new(UPLOAD_CHUNK_BODY_LIMIT)),
        )
        .route("/api/files/upload/{upload_id}/complete", post(upload_complete_route))
        .route("/api/files/upload/{upload_id}", delete(upload_delete_route))
        .route("/api/upload/history", get(upload::upload_history_admin_route))
        .route("/api/upload/history/clear", post(upload::upload_admin_mutation_route))
        .route("/api/upload/default-directory", get(upload::upload_default_directory_route).post(upload::upload_default_directory_update_route))
        .route("/api/upload/blacklist/list", get(upload::upload_blacklist_admin_route))
        .route("/api/upload/blacklist/update", put(upload::upload_admin_mutation_route))
        .route("/api/upload/pin-required-status", get(upload::upload_pin_required_route).post(upload::upload_admin_mutation_route))
        .route("/api/upload/clobber-status", get(upload::upload_clobber_route).post(upload::upload_admin_mutation_route))
        .route("/api/portals", get(portals::portals_config_route).post(portal_add_mutation_route))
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
        .route("/api/portals/factory", get(portals::portals_factory_route))
        .route("/api/service/control", post(portals::portal_service_control_route))
        .route("/api/portals/images/{filename}", get(portals::portal_image_route))
        .route("/api/status/internet/speedtest", post(network_health::internet_speedtest_route))
        .route("/api/status/power/usage", get(power::power_usage_route))
        .route("/status/power/usage", get(power::power_usage_route))
        .route("/api/status/power/calibration", get(power::power_calibration_get_route).post(power::power_calibration_post_route))
        .route("/api/status/power/calibration/reset", post(power::power_calibration_reset_route))
        .route("/api/status/attendance/limit", get(attendance::attendance_limit_get_route))
        .route("/api/network/notes", get(network_notes::network_notes_read_route).put(network_notes::network_notes_write_route))
        .route("/api/network/health", get(network_health::network_health_route))
        .route("/api/wakeonlan/wake", post(wake_on_lan::wake_on_lan_wake_route))
        .route("/api/network/device", get(device_identity::device_roster_route))
        .route("/api/network/device/claim", post(device_identity::device_claim_route))
        .route("/api/network/dhcp/boundary", get(device_identity::device_boundary_route))
        .route("/api/network/dhcp/leases", get(device_identity::device_leases_route))
        .route("/api/network/dhcp/reservations", get(device_identity::device_reservations_route))
        .route("/api/network/dns/read", get(device_identity::device_dns_read_route))
        .route("/api/dhcp/status", get(dhcp::dhcp_read_route))
        .route("/api/dhcp/leases", get(dhcp::dhcp_read_route))
        .route("/api/dhcp/reservations", get(dhcp::dhcp_read_route).post(dhcp::dhcp_reservation_create_route))
        .route("/api/dhcp/reservations/{reservation_id}", put(dhcp::dhcp_reservation_update_route).delete(dhcp::dhcp_reservation_delete_route))
        .route("/api/dhcp/config", get(dhcp::dhcp_read_route))
        .route("/api/dhcp/health", get(dhcp::dhcp_read_route))
        .route("/api/dhcp/statistics", get(dhcp::dhcp_read_route))
        .route("/api/dhcp/pool-boundary", get(dhcp::dhcp_read_route).post(dhcp::dhcp_pool_boundary_route))
        .route("/api/dns/records", get(unbound::dns_records_get_route).post(unbound::dns_records_post_route))
        .route("/api/dns/records/status", post(unbound::dns_records_status_post_route))
        .route("/api/dns/records/{name}", delete(unbound::dns_records_delete_route))
        .route("/api/v1/network/dns/read", get(unbound::dns_caduceus_read_route))
        .route("/api/v1/network/dns/resolver/status", get(unbound::dns_caduceus_read_route))
        .route("/api/v1/network/dns/device-name/create", post(unbound::dns_caduceus_mutation_route))
        .route("/api/v1/network/identity/device/add", post(unbound::dns_caduceus_mutation_route))
        .route("/api/v1/network/identity/device/plan", post(unbound::dns_caduceus_mutation_route))
        .route("/api/v1/network/dns/device-name/remove", post(unbound::dns_caduceus_mutation_route))
        .route("/api/v1/network/dns/blocklist/update", post(unbound::dns_caduceus_mutation_route))
        .route("/api/v1/network/dns/blocklist/source/add", post(unbound::dns_caduceus_mutation_route))
        .route("/api/v1/network/dns/blocklist/source/remove", post(unbound::dns_caduceus_mutation_route))
        .route("/api/v1/network/dns/adblock", post(unbound::dns_caduceus_mutation_route))
        .route("/api/v1/network/dns/upstream", post(unbound::dns_caduceus_mutation_route))
        .route("/api/firewall/observed", get(firewall::firewall_observed_route))
        .route("/api/firewall/children", get(firewall::firewall_children_route).post(firewall::firewall_register_route))
        .route("/api/firewall/way", post(firewall::firewall_way_route))
        .route("/api/firewall/children/{mac}", delete(firewall::firewall_unregister_route))
        .route("/api/firewall/children/{mac}/whitelist", get(firewall::firewall_whitelist_get_route).put(firewall::firewall_whitelist_set_route))
        .route("/api/backups/ledger", post(backblaze::backups_ledger_route))
        .route("/api/backups/drives", post(backblaze::backups_drives_route))
        .route("/api/backups/pairs", post(backblaze::backups_pairs_route))
        .route("/api/backups/pairs/ask", post(backblaze::backups_pair_ask_route))
        .route("/api/backups/pairs/accept", post(backblaze::backups_pair_accept_route))
        .route("/api/backups/pairs/revoke", post(backblaze::backups_pair_revoke_route))
        .route("/api/backups/pairs/copy-now", post(backblaze::backups_pair_copy_route))
        .route("/api/backups/box-drives", post(backblaze::backups_box_drives_route))
        .route("/api/backups/box-drives-verify", post(backblaze::backups_box_drives_verify_route))
        .route("/api/backups/box-drives/eject", post(backblaze::backups_box_drives_eject_route))
        .route("/api/backups/folders", post(backblaze::backups_folders_route))
        .route("/api/backups/skip-check", post(backblaze::backups_skip_check_route))
        .route("/api/backblaze/status", get(backblaze::backblaze_status_route))
        .route("/api/backblaze/snapshots", get(backblaze::backblaze_snapshots_route))
        .route("/api/backblaze/run", post(backblaze::backblaze_run_route))
        .route("/api/backblaze/config", get(backblaze::backblaze_config_get_route).post(backblaze::backblaze_config_post_route))
        .route("/api/backblaze/buckets", get(backblaze::backblaze_buckets_get_route).post(backblaze::backblaze_bucket_post_route))
        .route("/api/backblaze/buckets/{bucket}", delete(backblaze::backblaze_bucket_delete_route))
        .route("/api/backblaze/buckets/{bucket}/verify", post(backblaze::backblaze_bucket_verify_route))
        .route("/api/backblaze/buckets/{bucket}/items", get(backblaze::backblaze_items_get_route).post(backblaze::backblaze_item_post_route).delete(backblaze::backblaze_item_delete_route))
        .route("/api/backblaze/buckets/{bucket}/run", post(backblaze::backblaze_run_bucket_route))
}
