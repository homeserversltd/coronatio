#[path = "document-1.rs"]
mod document_1;
#[path = "document-2.rs"]
mod document_2;
#[path = "admin-document.rs"]
mod admin_document;
#[path = "document-4-tail.rs"]
mod document_4_tail;
#[path = "render.rs"]
mod render;
#[path = "stage-gate.rs"]
mod stage_gate;
#[path = "runtime.rs"]
mod runtime;

pub(crate) use document_2::{
    backblaze_pane_body, linker_pane_body, portals_pane_body, stats_pane_body,
    upload_pane_body,
};
pub(crate) use render::{
    admin_pane_body, crown_admin_js, crown_chrome_js, crown_theme_js, CROWN_CHROME_SCRIPT_PATH, CROWN_CONTENT_SECURITY_POLICY,
    CROWN_CSS_PATH, CROWN_HTMX_SCRIPT_PATH, CROWN_THEME_SCRIPT_PATH, devices_pane_body,
    portal_kind_dot, render_admin_document_patch, render_crown_shell, shell_ux_css,
};
pub(crate) use runtime::{is_safe_tab_id, shutdown_signal};
pub(crate) use stage_gate::{
    crown_stage_route, CROWN_STAGE_SCRIPT_PATH, crown_stage_script_route, face_stage,
    face_stage_async, face_stage_fallback, face_stage_html_response, face_stage_route_gate,
    FaceStage, render_stage_document,
};
