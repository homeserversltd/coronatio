#[path = "panes-and-tabs.rs"]
mod panes_and_tabs;
#[path = "xenia-admission.rs"]
mod xenia_admission;
#[path = "attendance.rs"]
mod attendance;
#[path = "exousia.rs"]
mod exousia;

pub(crate) use panes_and_tabs::{
    boundary_route, frontend_storage_route, monitor_pulse_route, pane_route,
    tab_manifest_route, tabs_route, topics_route,
};
pub(crate) use xenia_admission::{
    admin_admission_refusal, admit_tab_route, expired_attendance_fragment_response,
    faults_route, no_store, record_cartridge_fault_signal, render_cartridge_pane_hosts,
    xenia_proxy_default_route, xenia_proxy_path_route, xenia_proxy_root_route,
    CartridgeFaultKind, CartridgeFaultReceipt,
};
pub(crate) use attendance::{
    caduceus_attendance_change_pin_route, caduceus_attendance_invalidate_route,
    caduceus_attendance_open_route, caduceus_attendance_touch_route,
    caduceus_attendance_validate_route, session_from_headers, session_projection_from_headers,
};
pub(crate) use exousia::{caduceus_agent_posture_route, caduceus_agent_service_route};
