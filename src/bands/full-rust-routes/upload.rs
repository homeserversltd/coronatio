use axum::Json;
use axum::extract::Query;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use crate::bands::caduceus::{
    caduceus_config_set, caduceus_http_json, caduceus_http_json_with_attendance_and_document,
};
use crate::bands::iris::Session;
use crate::bands::mutation_authority::mutation_response_status;
use crate::bands::router_readback::session_projection_from_headers;
use crate::bands::routes::load_homeserver_json_sync;
use crate::bands::shell::CROWN_CONTENT_SECURITY_POLICY;
use serde::{Deserialize, Serialize};
use std::env;
use std::collections::BTreeSet;
use std::path::{Path as FsPath, PathBuf};
use super::upload_admin_read_refusal_response;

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
pub(crate) async fn upload_tree_fragment_route(headers: axum::http::HeaderMap, Query(query): Query<UploadTreeQuery>) -> impl IntoResponse {
    let is_admin = session_projection_from_headers(&headers).await == Session::Admin;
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

pub(super) async fn upload_browse_hierarchical_route(headers: axum::http::HeaderMap, Query(query): Query<UploadBrowseQuery>) -> Response {
    let is_admin = session_projection_from_headers(&headers).await == Session::Admin;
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

pub(super) async fn upload_default_directory_update_route(headers: axum::http::HeaderMap, Json(body): Json<serde_json::Value>) -> Response {
    let Some(path) = body.get("directory").or_else(|| body.get("path")).or_else(|| body.get("defaultPath")).and_then(serde_json::Value::as_str) else { return (StatusCode::BAD_REQUEST, "default-directory-missing").into_response(); };
    let caduceus = caduceus_config_set(&headers, "tabs.upload.data.default-directory", serde_json::json!(path)).await;
    (if caduceus.ok { StatusCode::OK } else { mutation_response_status(&caduceus) }, Json(serde_json::json!({"success":caduceus.ok,"directory":path,"ok":caduceus.ok,"defaultPath":path,"firstMissingSignal":if caduceus.ok { "none".to_string() } else { caduceus.first_missing_signal }}))).into_response()
}

pub(super) async fn upload_blacklist_admin_route(headers: axum::http::HeaderMap) -> Response {
    if session_projection_from_headers(&headers).await != Session::Admin { return upload_admin_read_refusal_response("/api/upload/blacklist/list"); }
    Json(serde_json::json!({"schema":"coronatio.upload.blacklist.v1","ok":true,"blacklist":upload_blacklist().await,"firstMissingSignal":"none"})).into_response()
}

pub(super) async fn upload_blacklist_update(headers: &axum::http::HeaderMap, body: serde_json::Value) -> Response {
    let Some(list) = body.get("blacklist").or_else(|| body.get("paths")).and_then(serde_json::Value::as_array) else { return (StatusCode::BAD_REQUEST, "upload-blacklist-missing").into_response(); };
    if list.iter().any(|value| value.as_str().is_none()) { return (StatusCode::BAD_REQUEST, "upload-blacklist-invalid").into_response(); }
    let caduceus = caduceus_config_set(headers, "tabs.upload.data.blacklist", serde_json::Value::Array(list.clone())).await;
    (if caduceus.ok { StatusCode::OK } else { mutation_response_status(&caduceus) }, Json(serde_json::json!({"ok":caduceus.ok,"blacklist":list,"firstMissingSignal":if caduceus.ok { "none".to_string() } else { caduceus.first_missing_signal }}))).into_response()
}

pub(super) async fn upload_pin_required_route() -> impl IntoResponse {
    let required = upload_pin_required().await;
    Json(serde_json::json!({"schema":"coronatio.upload.pin_required.v1","ok":true,"isPinRequired":required,"firstMissingSignal":"none"}))
}

pub(super) async fn upload_pin_required_update(headers: &axum::http::HeaderMap, body: serde_json::Value) -> Response {
    let Some(required) = body.get("isPinRequired").or_else(|| body.get("required")).and_then(serde_json::Value::as_bool) else { return (StatusCode::BAD_REQUEST, "upload-pin-required-missing").into_response(); };
    let caduceus = caduceus_config_set(headers, "tabs.upload.data.isPinRequired", serde_json::json!(required)).await;
    (if caduceus.ok { StatusCode::OK } else { mutation_response_status(&caduceus) }, Json(serde_json::json!({"ok":caduceus.ok,"isPinRequired":required,"firstMissingSignal":if caduceus.ok { "none".to_string() } else { caduceus.first_missing_signal }}))).into_response()
}

pub(super) async fn upload_clobber_route() -> impl IntoResponse {
    let value = upload_config_value().await;
    let clobber = upload_data(&value).and_then(|data| data.get("clobber"))
        .and_then(serde_json::Value::as_bool).unwrap_or(false);
    Json(serde_json::json!({"schema":"coronatio.upload.clobber.v1","ok":true,"clobber":clobber,"firstMissingSignal":"none"}))
}

pub(super) async fn upload_clobber_update(headers: &axum::http::HeaderMap, body: serde_json::Value) -> Response {
    let Some(clobber) = body.get("clobber").and_then(serde_json::Value::as_bool) else { return (StatusCode::BAD_REQUEST, "upload-clobber-missing").into_response(); };
    let caduceus = caduceus_config_set(headers, "tabs.upload.data.clobber", serde_json::json!(clobber)).await;
    (if caduceus.ok { StatusCode::OK } else { mutation_response_status(&caduceus) }, Json(serde_json::json!({"ok":caduceus.ok,"clobber":clobber,"firstMissingSignal":if caduceus.ok { "none".to_string() } else { caduceus.first_missing_signal }}))).into_response()
}
