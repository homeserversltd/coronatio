#[path = "admin-fragments.rs"]
mod admin_fragments;
#[path = "hyalos.rs"]
mod hyalos;
#[path = "keyman.rs"]
mod keyman;
#[path = "redaction.rs"]
mod redaction;
#[path = "transport.rs"]
mod transport;
#[path = "update-manager.rs"]
mod update_manager;

pub(crate) use admin_fragments::{
    admin_action_fragment_gate, admin_action_fragment_route, admin_logs_clear_fragment_route,
    admin_logs_fragment_route, admin_logs_level_fragment_route, admin_restart_list_fragment_route,
    admin_restart_service_fragment_route, admin_service_card_fragment_route,
    admin_toggle_fragment_route, admin_user_keys_attendance_gate,
    admin_credential_posture_route, admin_pin_required_route, admin_vault_auto_unlock_route, admin_user_keys_delete_route,
    admin_user_keys_fragment_route, admin_user_keys_put_route, admin_user_keys_service_route,
    AdminMutationResult, AdminServiceCredentials, AdminUserKeyDelete, AdminUserKeyPut,
    AdminPinRequired, AdminVaultAutoUnlock,
};
pub(crate) use hyalos::{
    caduceus_hyalos_reflect_best_effort, hyalos_clear_upload_history, hyalos_tail_readback,
    hyalos_upload_history_readback,
};
pub(crate) use keyman::{
    caduceus_keyman_admin_password_route, caduceus_keyman_create_key_route,
    caduceus_keyman_key_status_route, caduceus_keyman_update_key_route, redact_keyman_receipt,
    KeymanDoorRequest,
};
pub(crate) use redaction::{redact_receipt, ReceiptRedaction, REDACTED};
pub(crate) use transport::{
    caduceus_body_signal, caduceus_signal_field,
    caduceus_attendance_exchange, caduceus_config_set, caduceus_http, caduceus_http_json,
    caduceus_http_json_with_attendance_and_document,
    caduceus_http_json_with_attendance_and_document_timeout, caduceus_http_timeout,
    caduceus_http_with_attendance_and_document, caduceus_http_with_attendance_and_document_timeout,
    caduceus_receipt_matches_path, caduceus_socket_path, caduceus_status_route,
    caduceus_tab_visibility_lkg_clear, caduceus_tab_visibility_lkg_read,
    caduceus_tab_visibility_lkg_set, wire_receipt_signal, CaduceusHttpReadback, CADUCEUS_STAFF_RECEIPT_SCHEMA,
};
pub(crate) use update_manager::{
    caduceus_update_check_route, caduceus_update_now_route,
    caduceus_update_service_status_route, caduceus_update_service_toggle_route,
    update_manager_history, update_manager_interactable, update_manager_interactables,
    update_manager_module, update_manager_module_mode_read, update_manager_module_mode_set, update_manager_modules,
    update_manager_named_read, update_manager_schedule, update_manager_status,
};
