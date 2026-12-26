use std::sync::Arc;
use crate::bands::caduceus_access::AttendanceCacheService;
use axum::extract::State;
use crate::bands::contracts::AppState;
use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::{Multipart, Path, Query};
use axum::http::{header, HeaderValue, Method, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use crate::bands::caduceus::{
    hyalos_clear_upload_history, hyalos_upload_history_readback,
    caduceus_config_set, caduceus_http_json, caduceus_http_json_with_attendance_and_document,
};
use crate::bands::iris::Session;
use crate::bands::mutation_authority::{
    mutation_context_refusal, mutation_refusal_readback, mutation_response_status,
};
use crate::bands::router_readback::session_projection_from_headers;
use crate::bands::routes::load_homeserver_json_sync;
use crate::bands::shell::CROWN_CONTENT_SECURITY_POLICY;
use crate::bands::upload_relay::{
    capture_upload_response, set_upload_projection_expected_sha256, upload_chunk_route,
    upload_complete_route, upload_delete_route, upload_refusal_signal, upload_response_ok,
    upload_start_route,
};
use serde::{Deserialize, Serialize};
use std::env;
use std::collections::BTreeSet;
use std::path::{Path as FsPath, PathBuf};
use super::read::homeserver_route_family;

#[derive(Debug, Deserialize)]
pub(super) struct UploadBrowseQuery {
    path: Option<String>,
    expand: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct UploadTreeQuery {
    path: Option<String>,
    depth: Option<usize>,
    selected: Option<String>,
    expanded: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct UploadDirectoryEntry {
    name: String,
    path: String,
    #[serde(rename = "type")]
    entry_type: String,
    has_children: bool,
    is_expanded: bool,
    children: Option<Vec<UploadDirectoryEntry>>,
}

pub(crate) fn upload_root_path() -> PathBuf {
    env::var("CORONATIO_UPLOAD_ROOT")
        .ok()
        .filter(|path| !path.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/mnt/nas"))
}

pub(crate) fn upload_display_root(root: &FsPath) -> String {
    if env::var("CORONATIO_UPLOAD_ROOT").is_ok() {
        root.display().to_string()
    } else {
        "/mnt/nas".to_string()
    }
}

pub(crate) fn upload_resolve_path(root: &FsPath, display_root: &str, requested: &str) -> Option<PathBuf> {
    if requested == display_root || requested == "/mnt/nas" {
        return Some(root.to_path_buf());
    }
    let suffix = requested
        .strip_prefix(&(display_root.to_string() + "/"))
        .or_else(|| requested.strip_prefix("/mnt/nas/"))?;
    if suffix.split('/').any(|part| part.is_empty() || part == "." || part == "..") {
        return None;
    }
    Some(root.join(suffix))
}

fn upload_display_path(root: &FsPath, display_root: &str, real_path: &FsPath) -> String {
    match real_path.strip_prefix(root) {
        Ok(relative) if relative.as_os_str().is_empty() => display_root.to_string(),
        Ok(relative) => format!("{}/{}", display_root.trim_end_matches('/'), relative.display()),
        Err(_) => display_root.to_string(),
    }
}

async fn upload_public_folders(root: &FsPath, display_root: &str, path: &FsPath) -> Result<Vec<UploadDirectoryEntry>, String> {
    let relative = path.strip_prefix(root).map_err(|_| "agathodaimon-nas-list-path-invalid".to_string())?;
    let readback = caduceus_http_json(
        "POST",
        "/api/v1/storage/nas/list-the-public-nas-folders-under-one-path-with-whether-each-holds-more-and-without-the-blacklisted",
        serde_json::json!({"path": relative.to_string_lossy()}),
        None,
    ).await;
    if !readback.ok { return Err(readback.first_missing_signal); }
    let mut entries = readback.body.get("folders").and_then(serde_json::Value::as_array)
        .into_iter().flatten().filter_map(|folder| {
            let name = folder.get("name")?.as_str()?.to_string();
            let has_children = folder.get("hasChildren")?.as_bool()?;
            Some(UploadDirectoryEntry {
                path: upload_display_path(root, display_root, &path.join(&name)),
                name, entry_type: "directory".to_string(), has_children,
                is_expanded: false, children: None,
            })
        }).collect::<Vec<_>>();
    entries.sort_by_key(|entry| entry.name.to_lowercase());
    Ok(entries)
}

async fn upload_admin_folders(
    root: &FsPath,
    display_root: &str,
    path: &FsPath,
    headers: &axum::http::HeaderMap,
) -> Result<Vec<UploadDirectoryEntry>, String> {
    let relative = path.strip_prefix(root).map_err(|_| "agathodaimon-nas-list-path-invalid".to_string())?;
    // The caller has resolved the session; forward only these two headers to the attended door.
    let (Some(attendance), Some(document)) = (
        crate::bands::caduceus_access::attendance_from_headers(headers),
        crate::bands::caduceus_access::document_incarnation_from_headers(headers),
    ) else { return Err("caduceus-attendance-required".to_string()); };
    let readback = caduceus_http_json_with_attendance_and_document(
        "POST",
        "/api/v1/storage/nas/list",
        serde_json::json!({"path": relative.to_string_lossy()}),
        Some(&attendance),
        Some(&document),
    ).await;
    if !readback.ok { return Err(readback.first_missing_signal); }
    let mut entries = readback.body.get("folders").and_then(serde_json::Value::as_array)
        .into_iter().flatten().filter_map(|folder| {
            let name = folder.as_str()?.to_string();
            Some(UploadDirectoryEntry {
                path: upload_display_path(root, display_root, &path.join(&name)),
                name, entry_type: "directory".to_string(), has_children: true,
                is_expanded: false, children: None,
            })
        }).collect::<Vec<_>>();
    entries.sort_by_key(|entry| entry.name.to_lowercase());
    Ok(entries)
}

async fn upload_folders(
    root: &FsPath,
    display_root: &str,
    path: &FsPath,
    admin_headers: Option<&axum::http::HeaderMap>,
) -> Result<Vec<UploadDirectoryEntry>, String> {
    match admin_headers {
        Some(headers) => upload_admin_folders(root, display_root, path, headers).await,
        None => upload_public_folders(root, display_root, path).await,
    }
}

fn upload_html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn upload_query_escape(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

fn upload_expanded_set(raw: Option<&str>) -> BTreeSet<String> {
    raw.unwrap_or("")
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .collect()
}

fn upload_expanded_csv(expanded: &BTreeSet<String>) -> String {
    expanded.iter().cloned().collect::<Vec<_>>().join(",")
}

fn upload_tree_url(path: &str, depth: usize) -> String {
    format!("/admit/upload/tree?path={}&depth={}", upload_query_escape(path), depth)
}

fn upload_tree_state_inputs(selected: &str, expanded: &BTreeSet<String>, root: &str) -> String {
    format!(
        r#"<input type="hidden" name="selected" data-upload-current-path value="{}"><input type="hidden" name="expanded" data-upload-expanded-paths value="{}"><input type="hidden" data-upload-root-path value="{}">"#,
        upload_html_escape(selected),
        upload_html_escape(&upload_expanded_csv(expanded)),
        upload_html_escape(root)
    )
}

fn upload_tree_subtree_id(path: &str) -> String {
    let mut id = String::from("upload-subtree-");
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() { id.push(byte as char); }
        else { id.push_str(&format!("-{byte:02x}")); }
    }
    id
}

async fn upload_tree_row_html(entry: &UploadDirectoryEntry, depth: usize, selected: &str, expanded: &BTreeSet<String>, admin_headers: Option<&axum::http::HeaderMap>) -> String {
    let is_selected = entry.path == selected;
    let is_expanded = expanded.contains(&entry.path);
    let subtree_id = upload_tree_subtree_id(&entry.path);
    let expand_url = upload_tree_url(&entry.path, depth + 1);
    let selection_url = upload_tree_url(&entry.path, 0);
    let indent = 24 * depth + 12;
    let caret = if entry.has_children {
        format!(
            r##"<button type="button" class="expand-control" aria-label="{}" aria-expanded="{}" hx-get="{}" hx-include="closest [data-upload-tree]" hx-target="[data-upload-tree]" hx-swap="innerHTML" hx-trigger="click consume">{}</button>"##,
            if is_expanded { "Collapse" } else { "Expand" },
            is_expanded,
            upload_html_escape(&expand_url),
            if is_expanded { "▼" } else { "▶" }
        )
    } else {
        r#"<span class="expand-control" aria-label="No child folders"></span>"#.to_string()
    };
    format!(
        r#"<div class="directory-entry{}" data-directory-path="{}" role="treeitem" aria-selected="{}" aria-expanded="{}" style="padding-left: {}px" hx-get="{}" hx-include="closest [data-upload-tree]" hx-target="[data-upload-tree]" hx-swap="innerHTML">{}<span class="entry-icon">📁</span><span class="entry-name">{}</span><span class="entry-selected" aria-hidden="true"{}>✓</span></div><div id="{}" class="directory-subtree" data-upload-subtree="{}">{}</div>"#,
        if is_selected { " selected" } else { "" },
        upload_html_escape(&entry.path),
        is_selected,
        if entry.has_children { is_expanded.to_string() } else { "false".to_string() },
        indent,
        upload_html_escape(&selection_url),
        caret,
        upload_html_escape(&entry.name),
        if is_selected { "" } else { " hidden" },
        upload_html_escape(&subtree_id),
        upload_html_escape(&entry.path),
        if is_expanded { Box::pin(render_upload_tree_rows_for_path(&entry.path, depth + 1, selected, expanded, admin_headers)).await } else { String::new() }
    )
}

async fn render_upload_tree_rows_for_path(path: &str, depth: usize, selected: &str, expanded: &BTreeSet<String>, admin_headers: Option<&axum::http::HeaderMap>) -> String {
    let root = upload_root_path();
    let display_root = upload_display_root(&root);
    let Some(real_path) = upload_resolve_path(&root, &display_root, path) else {
        return r#"<div class="directory-error" data-upload-tree-error="invalid-path">Invalid directory</div>"#.to_string();
    };
    let entries = match upload_folders(&root, &display_root, &real_path, admin_headers).await {
        Ok(entries) => entries,
        Err(signal) if signal == "agathodaimon-nas-list-path-invalid" => return r#"<div class="directory-error" data-upload-tree-error="invalid-path">Invalid directory</div>"#.to_string(),
        Err(_) => return String::new(),
    };
    upload_tree_rows(&entries, depth, selected, expanded, admin_headers).await
}

async fn upload_tree_rows(entries: &[UploadDirectoryEntry], depth: usize, selected: &str, expanded: &BTreeSet<String>, admin_headers: Option<&axum::http::HeaderMap>) -> String {
    let mut html = String::new();
    for entry in entries {
        html.push_str(&upload_tree_row_html(entry, depth, selected, expanded, admin_headers).await);
    }
    html
}

async fn render_upload_tree_fragment(selected: Option<&str>, expanded: Option<&str>, admin_headers: Option<&axum::http::HeaderMap>) -> String {
    let root = upload_root_path();
    let display_root = upload_display_root(&root);
    let configured = upload_config_value().await;
    let configured_default = upload_data(&configured)
        .and_then(|data| data.get("default-directory").or_else(|| data.get("defaultDirectory")))
        .and_then(serde_json::Value::as_str)
        .unwrap_or(&display_root);
    let selected = selected.unwrap_or(configured_default);
    let Ok(entries) = upload_folders(&root, &display_root, &root, admin_headers).await else {
        return format!(
            r#"{}<div class="directory-error nas-unavailable" data-nas-unavailable="true" data-upload-directory-error>⚠️ NAS Storage Unavailable</div>"#,
            upload_tree_state_inputs(selected, &BTreeSet::new(), &display_root)
        );
    };
    let mut expanded = upload_expanded_set(expanded);
    expanded.insert(display_root.clone());
    format!(
        r#"{}<input type="hidden" data-upload-default-path value="{}"><div class="directory-error nas-unavailable" data-nas-unavailable="true" data-upload-directory-error hidden>⚠️ NAS Storage Unavailable</div>{}"#,
        upload_tree_state_inputs(selected, &expanded, &display_root),
        upload_html_escape(configured_default),
        upload_tree_rows(&entries, 0, selected, &expanded, admin_headers).await
    )
}

/// Canonical hypermedia exemplar: the DOM is the index, hx-* attributes are child pointers, and the server is the resolver.
pub(crate) async fn upload_tree_fragment_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Query(query): Query<UploadTreeQuery>) -> impl IntoResponse {
    let is_admin = session_projection_from_headers(&state.attendance_cache, &headers).await == Session::Admin;
    let is_hx_request = headers.get("hx-request").and_then(|value| value.to_str().ok()).map(|value| value.eq_ignore_ascii_case("true")).unwrap_or(false);
    upload_tree_fragment_response(query, is_hx_request, is_admin.then_some(&headers)).await
}

async fn upload_tree_fragment_response(query: UploadTreeQuery, is_hx_request: bool, admin_headers: Option<&axum::http::HeaderMap>) -> Response {
    let root = upload_root_path();
    let display_root = upload_display_root(&root);
    let path = query.path.as_deref().unwrap_or(&display_root);
    let depth = query.depth.unwrap_or(0);
    let body = if depth == 0 {
        let selected = if path == display_root { query.selected.as_deref().unwrap_or(path) } else { path };
        let mut expanded = upload_expanded_set(query.expanded.as_deref());
        if path != display_root { expanded.insert(path.to_string()); }
        render_upload_tree_fragment(Some(selected), Some(&upload_expanded_csv(&expanded)), admin_headers).await
    } else if is_hx_request {
        let selected = query.selected.as_deref().unwrap_or(&display_root);
        let mut expanded = upload_expanded_set(query.expanded.as_deref());
        expanded.insert(display_root.clone());
        if path != display_root && !expanded.remove(path) { expanded.insert(path.to_string()); }
        let expanded_csv = upload_expanded_csv(&expanded);
        render_upload_tree_fragment(Some(selected), Some(&expanded_csv), admin_headers).await
    } else {
        let selected = query.selected.as_deref().unwrap_or(&display_root);
        let expanded = upload_expanded_set(query.expanded.as_deref());
        render_upload_tree_rows_for_path(path, depth, selected, &expanded, admin_headers).await
    };
    let mut response = Html(body).into_response();
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(CROWN_CONTENT_SECURITY_POLICY));
    response
}

pub(super) async fn upload_browse_hierarchical_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Query(query): Query<UploadBrowseQuery>) -> Response {
    let is_admin = session_projection_from_headers(&state.attendance_cache, &headers).await == Session::Admin;
    let mut response = upload_browse_hierarchical_response(query, is_admin.then_some(&headers)).await;
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

async fn upload_browse_hierarchical_response(query: UploadBrowseQuery, admin_headers: Option<&axum::http::HeaderMap>) -> Response {
    let root = upload_root_path();
    let display_root = upload_display_root(&root);
    let requested = query.path.as_deref().unwrap_or(&display_root);
    let expand = query.expand.unwrap_or(false);
    let invalid = || {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "schema": "coronatio.upload.browse_hierarchical.v1",
                "ok": false,
                "success": false,
                "path": requested,
                "entries": [],
                "parent": null,
                "hasChildren": false,
                "error": "Invalid directory",
                "firstMissingSignal": "invalid-upload-path"
            })),
        )
            .into_response();
    };
    let Some(real_path) = upload_resolve_path(&root, &display_root, requested) else { return invalid(); };
    let entries = match upload_folders(&root, &display_root, &real_path, admin_headers).await {
        Ok(entries) => entries,
        Err(signal) if signal == "upload-path-blacklisted" => return (StatusCode::FORBIDDEN, Json(serde_json::json!({
            "schema":"coronatio.upload.browse_hierarchical.v1","ok":false,"success":false,
            "entries":[],"firstMissingSignal":"upload-path-blacklisted"
        }))).into_response(),
        Err(signal) if signal == "agathodaimon-nas-list-path-invalid" => return invalid(),
        Err(signal) => return Json(serde_json::json!({
            "schema": "coronatio.upload.browse_hierarchical.v1",
            "ok": true,
            "success": true,
            "nasUnavailable": signal.starts_with("agathodaimon-nas-list-mount-"),
            "path": requested,
            "root": display_root,
            "entries": [],
            "parent": null,
            "hasChildren": false,
            "firstMissingSignal": "upload-path-absent"
        })).into_response(),
    };
    Json(serde_json::json!({
        "schema": "coronatio.upload.browse_hierarchical.v1",
        "ok": true,
        "success": true,
        "path": upload_display_path(&root, &display_root, &real_path),
        "root": display_root,
        "entries": entries,
        "parent": if real_path == root { serde_json::Value::Null } else { serde_json::Value::String(upload_display_path(&root, &display_root, real_path.parent().unwrap_or(&root))) },
        "hasChildren": !entries.is_empty(),
        "expanded": expand,
        "firstMissingSignal": "none"
    }))
    .into_response()
}



async fn upload_config_value() -> serde_json::Value {
    load_homeserver_json_sync().await.map(|(_, value)| value).unwrap_or_else(|_| serde_json::json!({}))
}

fn upload_data(value: &serde_json::Value) -> Option<&serde_json::Value> {
    value.pointer("/tabs/upload/data")
}

async fn upload_pin_required() -> bool {
    let value = upload_config_value().await;
    upload_data(&value)
        .and_then(|data| data.get("isPinRequired").or_else(|| data.get("pinRequired")))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false)
}

async fn upload_blacklist() -> Vec<String> {
    let value = upload_config_value().await;
    upload_data(&value).and_then(|data| data.get("blacklist")).and_then(serde_json::Value::as_array)
        .map(|items| items.iter().filter_map(serde_json::Value::as_str).map(str::to_string).collect()).unwrap_or_default()
}

pub(super) async fn upload_default_directory_route() -> impl IntoResponse {
    let value = upload_config_value().await;
    let path = upload_data(&value).and_then(|data| data.get("default-directory").or_else(|| data.get("defaultDirectory"))).and_then(serde_json::Value::as_str).unwrap_or("/mnt/nas");
    Json(serde_json::json!({"schema":"coronatio.upload.default_directory.v1","ok":true,"defaultPath":path,"firstMissingSignal":"none"}))
}

pub(super) async fn upload_default_directory_update_route(State(state): State<AppState>, headers: axum::http::HeaderMap, Json(body): Json<serde_json::Value>) -> Response {
    let Some(path) = body.get("directory").or_else(|| body.get("path")).or_else(|| body.get("defaultPath")).and_then(serde_json::Value::as_str) else { return (StatusCode::BAD_REQUEST, "default-directory-missing").into_response(); };
    let caduceus = caduceus_config_set(&state.attendance_cache, &headers, "tabs.upload.data.default-directory", serde_json::json!(path)).await;
    (if caduceus.ok { StatusCode::OK } else { mutation_response_status(&caduceus) }, Json(serde_json::json!({"success":caduceus.ok,"directory":path,"ok":caduceus.ok,"defaultPath":path,"firstMissingSignal":if caduceus.ok { "none".to_string() } else { caduceus.first_missing_signal }}))).into_response()
}

pub(super) async fn upload_blacklist_admin_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    if session_projection_from_headers(&state.attendance_cache, &headers).await != Session::Admin { return upload_admin_read_refusal_response("/api/upload/blacklist/list"); }
    Json(serde_json::json!({"schema":"coronatio.upload.blacklist.v1","ok":true,"blacklist":upload_blacklist().await,"firstMissingSignal":"none"})).into_response()
}

pub(super) async fn upload_blacklist_update(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap, body: serde_json::Value) -> Response {
    let Some(list) = body.get("blacklist").or_else(|| body.get("paths")).and_then(serde_json::Value::as_array) else { return (StatusCode::BAD_REQUEST, "upload-blacklist-missing").into_response(); };
    if list.iter().any(|value| value.as_str().is_none()) { return (StatusCode::BAD_REQUEST, "upload-blacklist-invalid").into_response(); }
    let caduceus = caduceus_config_set(attendance_cache, headers, "tabs.upload.data.blacklist", serde_json::Value::Array(list.clone())).await;
    (if caduceus.ok { StatusCode::OK } else { mutation_response_status(&caduceus) }, Json(serde_json::json!({"ok":caduceus.ok,"blacklist":list,"firstMissingSignal":if caduceus.ok { "none".to_string() } else { caduceus.first_missing_signal }}))).into_response()
}

pub(super) async fn upload_pin_required_route() -> impl IntoResponse {
    let required = upload_pin_required().await;
    Json(serde_json::json!({"schema":"coronatio.upload.pin_required.v1","ok":true,"isPinRequired":required,"firstMissingSignal":"none"}))
}

pub(super) async fn upload_pin_required_update(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap, body: serde_json::Value) -> Response {
    let Some(required) = body.get("isPinRequired").or_else(|| body.get("required")).and_then(serde_json::Value::as_bool) else { return (StatusCode::BAD_REQUEST, "upload-pin-required-missing").into_response(); };
    let caduceus = caduceus_config_set(attendance_cache, headers, "tabs.upload.data.isPinRequired", serde_json::json!(required)).await;
    (if caduceus.ok { StatusCode::OK } else { mutation_response_status(&caduceus) }, Json(serde_json::json!({"ok":caduceus.ok,"isPinRequired":required,"firstMissingSignal":if caduceus.ok { "none".to_string() } else { caduceus.first_missing_signal }}))).into_response()
}

pub(super) async fn upload_clobber_route() -> impl IntoResponse {
    let value = upload_config_value().await;
    let clobber = upload_data(&value).and_then(|data| data.get("clobber"))
        .and_then(serde_json::Value::as_bool).unwrap_or(false);
    Json(serde_json::json!({"schema":"coronatio.upload.clobber.v1","ok":true,"clobber":clobber,"firstMissingSignal":"none"}))
}

pub(super) async fn upload_clobber_update(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap, body: serde_json::Value) -> Response {
    let Some(clobber) = body.get("clobber").and_then(serde_json::Value::as_bool) else { return (StatusCode::BAD_REQUEST, "upload-clobber-missing").into_response(); };
    let caduceus = caduceus_config_set(attendance_cache, headers, "tabs.upload.data.clobber", serde_json::json!(clobber)).await;
    (if caduceus.ok { StatusCode::OK } else { mutation_response_status(&caduceus) }, Json(serde_json::json!({"ok":caduceus.ok,"clobber":clobber,"firstMissingSignal":if caduceus.ok { "none".to_string() } else { caduceus.first_missing_signal }}))).into_response()
}

const MULTIPART_UPLOAD_CHUNK_SIZE: u64 = 4 * 1024 * 1024;
const MULTIPART_UPLOAD_FRAME_SIZE: usize = 64 * 1024;

struct TransientUploadSpool {
    path: PathBuf,
}

impl Drop for TransientUploadSpool {
    fn drop(&mut self) {
        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            let path = self.path.clone();
            handle.spawn_blocking(move || {
                let _ = std::fs::remove_file(path);
            });
        } else {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

async fn create_transient_upload_spool() -> Result<(TransientUploadSpool, tokio::fs::File), String> {
    // Keep creation and guard ownership in one task: cancellation of the request
    // must not leave a successfully opened path without a cleanup guard.
    tokio::spawn(async {
        let path = env::temp_dir().join(format!(
            "coronatio-upload-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4()
        ));
        let file = tokio::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .await?;
        Ok::<_, std::io::Error>((TransientUploadSpool { path }, file))
    })
    .await
    .map_err(|_| "upload-spool-create-failed".to_owned())?
    .map_err(|_| "upload-spool-create-failed".to_owned())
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

pub(super) async fn upload_file_route(headers: axum::http::HeaderMap, mut multipart: Multipart) -> Response {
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
            let (next_spool, mut output) = match create_transient_upload_spool().await {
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

fn upload_admin_read_refusal_response(path: &str) -> Response {
    (StatusCode::UNAUTHORIZED, Json(serde_json::json!({"schema": "coronatio.upload.admin.read.refusal.v1", "success": false, "accepted": false, "family": "file-ingress", "error": "admin-session-required", "firstMissingSignal": "admin-session-required", "path": path}))).into_response()
}

pub(super) async fn upload_history_admin_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    if session_projection_from_headers(&state.attendance_cache, &headers).await != Session::Admin { return upload_admin_read_refusal_response("/api/upload/history"); }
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

async fn clear_upload_history_route(attendance_cache: &Arc<AttendanceCacheService>, headers: axum::http::HeaderMap) -> Response {
    let readback = hyalos_clear_upload_history(attendance_cache, &headers).await;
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

pub(super) async fn upload_admin_mutation_route(State(state): State<AppState>, headers: axum::http::HeaderMap, method: Method, uri: Uri, body: Bytes) -> Response {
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
        return clear_upload_history_route(&state.attendance_cache, headers).await;
    }
    let payload = serde_json::from_slice(&body).unwrap_or_else(|_| serde_json::json!({}));
    match path {
        "/api/upload/blacklist/update" => upload_blacklist_update(&state.attendance_cache, &headers, payload).await,
        "/api/upload/pin-required-status" => upload_pin_required_update(&state.attendance_cache, &headers, payload).await,
        "/api/upload/clobber-status" => upload_clobber_update(&state.attendance_cache, &headers, payload).await,
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}
