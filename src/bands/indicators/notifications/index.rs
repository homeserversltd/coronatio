use std::sync::Arc;
use crate::bands::caduceus_access::AttendanceCacheService;
use axum::extract::State;
use axum::Router;
use axum::body::Bytes;
use axum::extract::Path;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use crate::bands::caduceus::{
    caduceus_http_json, caduceus_receipt_matches_path, CaduceusHttpReadback,
};
use crate::bands::contracts::AppState;
use crate::bands::iris::Session;
use crate::bands::mutation_authority::{
    caduceus_actuate_json, caduceus_actuate_json_with_timeout, mutation_authority,
};
use crate::bands::router_readback::session_projection_from_headers;
use crate::bands::surfaces::invalidate_backblaze_cache;
use xenia_kit::ux::{Toast, ToastKind};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use super::registry::{
    indicator_chip_seats, indicator_seat, IndicatorManifest, IndicatorModal, IndicatorRenderContext,
};

pub(super) const NOTIFICATIONS_TOPIC: &str = "notifications.status";
const NOTIFICATIONS_PATH: &str = "/api/v1/appliance/household-notification-ledger/list-the-pending-household-notifications-by-reading-the-ledger-or-asking-the-gateway";
const NOTIFICATIONS_TTL: Duration = Duration::from_secs(30);
const NOTIFICATIONS_ICON: &str = r#"<svg class="indicator-icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2a2 2 0 0 1 2 2v.3A7 7 0 0 1 19 11v5l2 2v1H3v-1l2-2v-5a7 7 0 0 1 5-6.7V4a2 2 0 0 1 2-2zm0 4a5 5 0 0 0-5 5v5.8L6.8 17h10.4l-.2-.2V11a5 5 0 0 0-5-5zm-2 14h4a2 2 0 0 1-4 0z"/></svg>"#;

#[derive(Clone, PartialEq, Eq)]
struct NotificationView {
    id: String,
    kind: String,
    title: String,
    hostname: String,
    names: Vec<String>,
    color: String,
    body: Option<String>,
    hidden: bool,
    act: Option<NotificationAction>,
}

#[derive(Clone, PartialEq, Eq)]
struct NotificationAction {
    label: String,
    fields: serde_json::Value,
    verb: String,
    target_mac: String,
    pin_required: Option<bool>,
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct NotificationsView {
    items: Vec<NotificationView>,
    available: bool,
}

#[derive(Default)]
struct NotificationsCache {
    observed: Option<(Instant, NotificationsView)>,
    revision: u64,
    invalidated: bool,
}

static NOTIFICATIONS_CACHE: OnceLock<tokio::sync::Mutex<NotificationsCache>> = OnceLock::new();

fn notifications_cache() -> &'static tokio::sync::Mutex<NotificationsCache> {
    NOTIFICATIONS_CACHE.get_or_init(Default::default)
}

pub(crate) async fn invalidate_notifications_cache() {
    // Keep the prior view for revision comparison, but never serve it as fresh.
    notifications_cache().lock().await.invalidated = true;
}

// One bounded, recomputable view, never the upstream body or a notification ledger.
// The lock coalesces simultaneous viewers; the Caduceus client bounds I/O and bytes.
pub(super) async fn notifications_snapshot(invalidate: bool) -> (NotificationsView, u64) {
    let mut cache = notifications_cache().lock().await;
    if !invalidate && !cache.invalidated {
        if let Some((at, view)) = &cache.observed {
            if at.elapsed() < NOTIFICATIONS_TTL {
                return (view.clone(), cache.revision);
            }
        }
    }
    let readback = caduceus_http_json("POST", NOTIFICATIONS_PATH, serde_json::json!({}), None).await;
    let view = notifications_view(&readback);
    if cache.observed.as_ref().is_none_or(|(_, prior)| prior != &view) {
        cache.revision = cache.revision.wrapping_add(1);
    }
    cache.observed = Some((Instant::now(), view.clone()));
    cache.invalidated = false;
    (view, cache.revision)
}

fn notifications_view(readback: &CaduceusHttpReadback) -> NotificationsView {
    let quiet = || NotificationsView { items: Vec::new(), available: true };
    let unavailable = || NotificationsView { items: Vec::new(), available: false };
    if matches!(readback.status, 404 | 405 | 501) {
        return quiet();
    }
    if !readback.ok { return unavailable(); }
    if !caduceus_receipt_matches_path(&readback.body, &readback.path) {
        return unavailable();
    }
    // Missing optional fields select the primitive empty view; unknown fields are ignored.
    let Some(rows) = readback.body.get("notifications").and_then(serde_json::Value::as_array) else {
        return quiet();
    };
    if rows.len() > 256 { return unavailable(); }
    let mut items = Vec::new();
    for row in rows.iter().filter(|row| row.is_object()) {
        let text = |key: &str| row.get(key).and_then(serde_json::Value::as_str).unwrap_or("").to_owned();
        let names = row.get("names").and_then(serde_json::Value::as_array);
        if names.is_some_and(|names| names.len() > 64) { return unavailable(); }
        items.push(NotificationView {
            id: text("id"), kind: text("kind"), title: text("title"),
            hostname: row.pointer("/from/hostname").and_then(serde_json::Value::as_str)
                .or_else(|| row.pointer("/act/target/hostname").and_then(serde_json::Value::as_str)).unwrap_or("").to_owned(),
            names: names.into_iter().flatten().filter_map(serde_json::Value::as_str).map(str::to_owned).collect(),
            color: text("color"),
            body: row.get("body").and_then(serde_json::Value::as_str).map(str::to_owned),
            hidden: row.get("hidden").and_then(serde_json::Value::as_bool).unwrap_or(false),
            act: row.get("act").and_then(|act| {
                let verb = act.get("verb")?.as_str()?;
                let label = act.get("label")?.as_str()?;
                let target = act.pointer("/target/mac")?.as_str()?.to_ascii_lowercase();
                let valid_mac = target.len() == 17 && target.split(':').count() == 6 && target.split(':').all(|part| part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_hexdigit()));
                let valid = match verb {
                    "update-now" => act.get("pin_required").and_then(serde_json::Value::as_bool).is_some() && row.pointer("/from/mac").and_then(serde_json::Value::as_str).is_some_and(|from| target == from.to_ascii_lowercase()),
                    "copy-now" => valid_mac,
                    _ => false,
                };
                (valid && !label.is_empty() && !target.is_empty()).then(|| NotificationAction {
                    label: label.to_owned(), fields: serde_json::Value::Null, verb: verb.to_owned(), target_mac: target, pin_required: act.get("pin_required").and_then(serde_json::Value::as_bool),
                })
            }).or_else(|| row.get("actions").and_then(serde_json::Value::as_array).and_then(|actions| {
                actions.iter().find_map(|action| {
                    let label = action.get("label").and_then(serde_json::Value::as_str)?;
                    (action.get("verb").and_then(serde_json::Value::as_str) == Some("accept") && !label.is_empty()).then(|| NotificationAction {
                        label: label.to_owned(), fields: action.get("fields").cloned().unwrap_or_default(), verb: "accept".into(), target_mac: String::new(), pin_required: None,
                    })
                })
            })),
        });
    }
    NotificationsView { items, available: true }
}

pub(crate) fn notifications_manifest() -> IndicatorManifest {
    IndicatorManifest {
        id: "notifications", topic_id: NOTIFICATIONS_TOPIC, order: 70,
        render_indicator: render_notifications_indicator, render_modal: render_notifications_modal,
    }
}

fn render_notifications_indicator(_ctx: IndicatorRenderContext) -> String {
    use maud::{PreEscaped, Render};
    use xenia_kit::fragment::DataSeat;
    use xenia_kit::ux::{Hx, IndicatorChip, Swap};

    let mut seats = indicator_chip_seats("notifications", "Notifications");
    let badge = notifications_cache().try_lock().ok().and_then(|cache| {
        let (at, view) = cache.observed.as_ref()?;
        (!cache.invalidated && at.elapsed() < NOTIFICATIONS_TTL).then(|| (notifications_badge(view), cache.revision))
    });
    let icon = if let Some((markup, revision)) = badge {
        seats.push(DataSeat::new("data-notifications-revision", Some(revision.to_string())).expect("static seat"));
        markup
    } else {
        NOTIFICATIONS_ICON.into()
    };
    IndicatorChip {
        kind_class: Some("notifications-indicator".into()),
        title: Some("Notifications".into()),
        aria_label: "Notifications".into(),
        icon: PreEscaped(icon),
        hx: Hx {
            get: Some("/api/indicators/notifications/badge".into()),
            trigger: Some("notifications.status from:body".into()),
            swap: Some(Swap::InnerHtml),
            ..Hx::default()
        },
        seats,
        ..IndicatorChip::default()
    }.render().into_string()
}

fn render_notifications_modal(_ctx: IndicatorRenderContext) -> IndicatorModal {
    IndicatorModal::Literal(r#"<div class="notifications-modal" data-modal-kind-body="notifications" data-indicator-fragment hx-get="/api/indicators/notifications" hx-trigger="load" hx-swap="outerHTML"><p>No notifications</p></div>"#.to_owned())
}

fn notifications_badge(view: &NotificationsView) -> String {
    let count = view.items.iter().filter(|item| !item.hidden).count();
    if count == 0 { return NOTIFICATIONS_ICON.to_owned(); }
    format!(r#"{NOTIFICATIONS_ICON}<span class="notifications-count" data-notifications-count aria-label="{count} notifications" aria-live="polite">{count}</span>"#)
}

fn notification_segment(id: &str) -> String {
    let mut encoded = String::new();
    for byte in id.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

fn notification_seat(name: &str, value: String) -> xenia_kit::fragment::DataSeat {
    xenia_kit::fragment::DataSeat::new(name, Some(value))
        .unwrap_or_else(|error| panic!("invalid {name} seat: {error}"))
}

const NOTIFICATION_TARGET: &str = "closest .notifications-modal";
const NOTIFICATION_SWAP: &str = "outerHTML";
const NOTIFICATION_SYNC: &str = "closest .notifications-modal:drop";
const NOTIFICATION_DISABLED: &str = ".notifications-modal button";

fn notification_post_path(item: &NotificationView, verb: &str, hidden: bool) -> String {
    let query = if hidden { "?view=hidden" } else { "" };
    format!("/api/indicators/notifications/{}/{verb}{query}", notification_segment(&item.id))
}

fn notification_post_seats(item: &NotificationView, verb: &str, hidden: bool, include: bool) -> Vec<xenia_kit::fragment::DataSeat> {
    let mut seats = vec![
        notification_seat("data-hx-post", notification_post_path(item, verb, hidden)),
        notification_seat("data-hx-target", NOTIFICATION_TARGET.into()),
        notification_seat("data-hx-swap", NOTIFICATION_SWAP.into()),
        notification_seat("data-hx-sync", NOTIFICATION_SYNC.into()),
        notification_seat("data-hx-disabled-elt", NOTIFICATION_DISABLED.into()),
    ];
    if include { seats.push(notification_seat("data-hx-include", "closest .ui-notification-tile".into())); }
    seats
}

fn notifications_modal_html(
    view: &NotificationsView,
    session: Session,
    notice: Option<(&str, bool)>,
    edited: Option<(&str, &[String])>,
    hidden: bool,
    pin_view: Option<&str>,
) -> String {
    use maud::Render as _;
    use xenia_kit::ux::{Button, ButtonTone, Input, Size};

    // Leave the form's native default submit available to Enter without displaying a second action.
    let implicit_submit = || maud::html! { span hidden { (Button::new("Submit")) } };
    let hidden = hidden && session == Session::Admin;
    if let Some(id) = pin_view {
        if let Some(item) = view.items.iter().find(|item| item.id == id) {
            let path = notification_post_path(item, "update-now", hidden);
            let fields = maud::html! {
                form method="post" action=(&path) data-hx-post=(&path)
                    data-hx-target=(NOTIFICATION_TARGET) data-hx-swap=(NOTIFICATION_SWAP)
                    data-hx-sync=(NOTIFICATION_SYNC) data-hx-disabled-elt=(NOTIFICATION_DISABLED)
                    style="display: contents" {
                    (Input {
                        label: Some(format!("{}'s PIN", item.hostname)),
                        kind: Some("password".into()),
                        name: Some("pin".into()),
                        autocomplete: Some("off".into()),
                        ..Input::default()
                    })
                    (implicit_submit())
                }
            };
            let mut seats = xenia_kit::composite::NotificationTileSeats::default();
            seats.tile.push(notification_seat("data-notification-id", item.id.clone()));
            seats.act = notification_post_seats(item, "update-now", hidden, true);
            seats.hide = notification_post_seats(item, if hidden { "unhide" } else { "hide" }, hidden, false);
            let tile = xenia_kit::composite::NotificationTile {
                tag: item.hostname.clone(), tone: xenia_kit::composite::NoticeTone::from_color(&item.color),
                title: if item.title.is_empty() { "Notification".into() } else { item.title.clone() },
                body: item.body.clone().or_else(|| (!item.names.is_empty()).then(|| item.names.join(", "))),
                fields: Some(fields), act: Some("Update now".into()), hidden, seats,
            };
            let list = xenia_kit::composite::NotificationTiles { label: "Notifications".into(), tiles: vec![tile] };
            let back_path = if hidden { "/api/indicators/notifications/hidden" } else { "/api/indicators/notifications" };
            return maud::html! {
                div class="notifications-modal modal-content" data-modal-kind-body="notifications" data-indicator-fragment {
                    div {
                        @if let Some((message, ok)) = notice { p class="notifications-result" data-notifications-result data-ok=(ok) role="status" { (message) } }
                        (Button {
                            tone: Some(ButtonTone::Secondary), size: Some(Size::Small), button_type: true,
                            seats: vec![
                                indicator_seat("data-hx-get", Some(back_path)),
                                indicator_seat("data-hx-target", Some(NOTIFICATION_TARGET)),
                                indicator_seat("data-hx-swap", Some(NOTIFICATION_SWAP)),
                            ],
                            ..Button::new("Back")
                        })
                        (list.render())
                    }
                }
            }.into_string();
        }
    }
    let tiles = view.items.iter().filter(|item| item.hidden == hidden).map(|item| {
        let visible_act = item.act.as_ref();
        let admin_act = visible_act.filter(|_| session == Session::Admin);
        let fields = if let Some(action) = admin_act {
            if action.fields.get("names").is_some() {
                let names = edited.filter(|(id, _)| *id == item.id).map(|(_, names)| names).unwrap_or(&item.names);
                Some(maud::html! {
                    form data-hx-post=(notification_post_path(item, "accept", hidden))
                        data-hx-target=(NOTIFICATION_TARGET) data-hx-swap=(NOTIFICATION_SWAP)
                        data-hx-sync=(NOTIFICATION_SYNC) data-hx-disabled-elt=(NOTIFICATION_DISABLED)
                        style="display: contents" {
                        @for (index, name) in names.iter().enumerate() {
                            (Input { label: Some(if index == 0 { "Portal name".into() } else { format!("Alias {index}") }), name: Some("names".into()), value: Some(name.clone()), ..Input::default() })
                        }
                        @if item.kind == "house-link-up" {
                            (Input {
                                label: Some(format!("{}'s PIN", item.hostname)),
                                kind: Some("password".into()),
                                name: Some("child_pin".into()),
                                autocomplete: Some("off".into()),
                                ..Input::default()
                            })
                        }
                        (implicit_submit())
                    }
                })
            } else { None }
        } else { None };
        let mut seats = xenia_kit::composite::NotificationTileSeats::default();
        seats.tile.push(notification_seat("data-notification-id", item.id.clone()));
        if let Some(action) = admin_act {
            if action.verb == "update-now" && action.pin_required == Some(true) {
                seats.act = vec![
                    notification_seat("data-hx-get", notification_post_path(item, "update-now", hidden)),
                    notification_seat("data-hx-target", NOTIFICATION_TARGET.into()),
                    notification_seat("data-hx-swap", NOTIFICATION_SWAP.into()),
                    notification_seat("data-hx-sync", NOTIFICATION_SYNC.into()),
                    notification_seat("data-hx-disabled-elt", NOTIFICATION_DISABLED.into()),
                ];
            } else {
                seats.act = notification_post_seats(item, &action.verb, hidden, action.verb == "accept");
            }
        }
        if session == Session::Admin {
            seats.hide = notification_post_seats(item, if hidden { "unhide" } else { "hide" }, hidden, false);
        }
        xenia_kit::composite::NotificationTile {
            tag: item.hostname.clone(), tone: xenia_kit::composite::NoticeTone::from_color(&item.color),
            title: if item.title.is_empty() { "Notification".into() } else { item.title.clone() },
            body: item.body.clone().or_else(|| (!item.names.is_empty()).then(|| item.names.join(", "))),
            fields, act: admin_act.map(|action| action.label.clone()), hidden, seats,
        }
    }).collect::<Vec<_>>();
    let empty = tiles.is_empty();
    let list = xenia_kit::composite::NotificationTiles { label: if hidden { "Hidden notifications" } else { "Notifications" }.into(), tiles };
    let button = xenia_kit::ux::Button {
        text: if hidden { "Back".into() } else { format!("Hidden ({})", view.items.iter().filter(|item| item.hidden).count()) },
        tone: Some(xenia_kit::ux::ButtonTone::Secondary), size: Some(xenia_kit::ux::Size::Small), button_type: true,
        hx: xenia_kit::ux::Hx { get: Some(if hidden { "/api/indicators/notifications" } else { "/api/indicators/notifications/hidden" }.into()),
            target: Some("closest .notifications-modal".into()), swap: Some(xenia_kit::ux::Swap::OuterHtml), ..Default::default() },
        ..Default::default()
    };
    maud::html! {
        div class="notifications-modal modal-content" data-modal-kind-body="notifications" data-indicator-fragment {
            div {
                @if let Some((message, ok)) = notice { p class="notifications-result" data-notifications-result data-ok=(ok) role="status" { (message) } }
                @if hidden { (button.render()) }
                @if empty {
                    @if !view.available { p { "Notifications are unavailable right now" } }
                    @else if hidden { p { "Nothing is hidden." } }
                    @else { p { "No notifications" } }
                } @else if session == Session::Admin { (list.render()) }
                @else { (list.render_display_only()) }
                @if !hidden && session == Session::Admin { (button.render()) }
            }
        }
    }.into_string()
}

fn notifications_message(signal: &str) -> &'static str {
    match signal {
        "notification-absent" => "That notification is already gone",
        "link-up-name-taken" => "That name is already used on your network",
        "link-up-name-invalid" => "Choose a valid name ending in .home.arpa, such as noesis.home.arpa",
        "link-up-admin-required" => "Enter Admin Mode to manage this request",
        "link-up-accept-on-homeserver" => "Accept this request on your HomeServer",
        "link-up-child-pin-required" => "Enter this device's PIN to connect it",
        "link-up-child-pin-wrong" => "That PIN was not accepted by this device",
        "link-up-child-sub-ca-prepare-failed" => "This device did not answer its certificate request. Try again.",
        "link-up-child-sub-ca-sign-failed" => "Your HomeServer could not sign this device's certificate.",
        "link-up-child-sub-ca-install-failed" => "This device could not install its HTTPS certificate. Try again.",
        signal if signal.starts_with("caduceus-attendance-") || signal == "caduceus-access-refused"
            || signal == "exousia-pin-required"
            || signal == "exousia-pin-wrong" => "Enter Admin Mode to manage this request",
        _ => "This request could not be completed. Please try again.",
    }
}

pub(crate) fn notifications_routes() -> Router<AppState> {
    Router::new()
        .route("/api/indicators/notifications", get(notifications_modal_route))
        .route("/api/indicators/notifications/hidden", get(notifications_hidden_route))
        .route("/api/indicators/notifications/badge", get(notifications_badge_route))
        .route("/api/indicators/notifications/{id}/{action}", get(notifications_ask_route).post(notifications_action_route))
}

async fn notifications_badge_route() -> Response {
    let (view, _) = notifications_snapshot(false).await;
    notification_html_response(notifications_badge(&view))
}

async fn notifications_modal_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    let session = session_projection_from_headers(&state.attendance_cache, &headers).await;
    let (view, _) = notifications_snapshot(false).await;
    notification_html_response(notifications_modal_html(&view, session, None, None, false, None))
}

async fn notifications_hidden_route(State(state): State<AppState>, headers: axum::http::HeaderMap) -> Response {
    let session = session_projection_from_headers(&state.attendance_cache, &headers).await;
    let (view, _) = notifications_snapshot(false).await;
    notification_html_response(notifications_modal_html(&view, session, None, None, true, None))
}

fn notification_html_response(html: String) -> Response {
    let mut response = Html(html).into_response();
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

fn notification_toast_response(fragment: String, kind: ToastKind, message: &str) -> Response {
    use maud::PreEscaped;
    notification_html_response(maud::html! { (PreEscaped(fragment)) (Toast::new(kind, message)) }.into_string())
}

const UPDATE_UNREACHABLE: &str = "This could not be reached. Please try again.";
const UPDATE_INVALID: &str = "This request could not be completed. Please try again.";
const UPDATE_ADMIN: &str = "Enter Admin Mode to manage this request";

fn notification_update_action<'a>(view: &'a NotificationsView, id: &str, ask: bool) -> Result<&'a NotificationAction, &'static str> {
    if !view.available { return Err(UPDATE_UNREACHABLE); }
    let item = view.items.iter().find(|item| item.id == id).ok_or("That notification is already gone")?;
    let act = item.act.as_ref().filter(|act| act.verb == "update-now").ok_or(UPDATE_INVALID)?;
    if ask && act.pin_required != Some(true) { return Err(UPDATE_INVALID); }
    Ok(act)
}

async fn notifications_ask_route(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Path((id, action)): Path<(String, String)>,
    axum::extract::Query(query): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Response {
    if action != "update-now" { return StatusCode::NOT_FOUND.into_response(); }
    let hidden = query.get("view").is_some_and(|value| value == "hidden");
    let session = session_projection_from_headers(&state.attendance_cache, &headers).await;
    let (view, _) = notifications_snapshot(false).await;
    let result = if session != Session::Admin { Err(UPDATE_ADMIN) } else { notification_update_action(&view, &id, true).map(|_| ()) };
    let notice = result.as_ref().err().map(|message| (*message, false));
    notification_html_response(notifications_modal_html(&view, session, notice, None, hidden, result.is_ok().then_some(id.as_str())))
}

fn notification_update_pin(headers: &axum::http::HeaderMap, body: &[u8]) -> Result<String, ()> {
    if headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).is_some_and(|v| v.starts_with("application/json")) {
        let value: serde_json::Value = serde_json::from_slice(body).map_err(|_| ())?;
        let object = value.as_object().ok_or(())?;
        match object.get("pin") { None => Ok(String::new()), Some(pin) => pin.as_str().map(str::to_owned).ok_or(()) }
    } else {
        let text = std::str::from_utf8(body).map_err(|_| ())?;
        let bytes = text.as_bytes();
        for (i, byte) in bytes.iter().enumerate() {
            if *byte == b'%' && (i + 2 >= bytes.len() || !bytes[i + 1].is_ascii_hexdigit() || !bytes[i + 2].is_ascii_hexdigit()) { return Err(()); }
        }
        Ok(url::form_urlencoded::parse(body).find(|(key, _)| key == "pin").map(|(_, value)| value.into_owned()).unwrap_or_default())
    }
}

async fn notifications_update_route(attendance_cache: &Arc<AttendanceCacheService>, headers: axum::http::HeaderMap, id: String, query: std::collections::HashMap<String, String>, body: Bytes) -> Response {
    let started = Instant::now();
    let hidden = query.get("view").is_some_and(|value| value == "hidden");
    let session = session_projection_from_headers(attendance_cache, &headers).await;
    let pin = if session == Session::Admin { notification_update_pin(&headers, &body).and_then(|pin| if pin.len() <= 512 { Ok(pin) } else { Err(()) }) } else { Err(()) };
    drop(body);
    let (mut view, _) = notifications_snapshot(false).await;
    let selection = if session != Session::Admin { Err(UPDATE_ADMIN) }
        else if pin.is_err() { Err(UPDATE_INVALID) }
        else { notification_update_action(&view, &id, false) };
    let (message, success, signal, show_pin) = match selection {
        Err(message) => (message.to_owned(), false, "none".to_owned(), false),
        Ok(act) => {
            let target = act.target_mac.clone();
            let pin = pin.unwrap_or_default();
            let request_headers = headers.clone();
            let path = "/api/v1/network/ruyi-road-relay/update-one-ruyi-seat-now-by-its-mac-with-its-own-administrative-pin";
            let readback = async {
                let mut payload = serde_json::json!({"target": target});
                if !pin.is_empty() { payload["flags"] = serde_json::json!({"exousia":{"pin":pin}}); }
                caduceus_actuate_json_with_timeout(&mutation_authority(attendance_cache), &request_headers, path, payload, Duration::from_secs(8)).await
            }.await;
            let signal = readback.body.get("signal").and_then(serde_json::Value::as_str)
                .unwrap_or(&readback.first_missing_signal).to_owned();
            let answer = if readback.status == 0 || readback.first_missing_signal == "caduceus-mutation-task-failed" {
                (UPDATE_UNREACHABLE.to_owned(), false, signal, false)
            } else if readback.first_missing_signal.starts_with("caduceus-attendance-") || readback.first_missing_signal == "caduceus-access-refused" {
                (UPDATE_ADMIN.to_owned(), false, signal, false)
            } else {
                (readback.body.get("line").and_then(serde_json::Value::as_str).unwrap_or(UPDATE_INVALID).to_owned(),
                 readback.body.get("success").and_then(serde_json::Value::as_bool).unwrap_or(false), signal,
                 readback.body.get("pinRequired").and_then(serde_json::Value::as_bool).unwrap_or(false))
            };
            if readback.status != 0 && readback.first_missing_signal != "caduceus-mutation-task-failed" {
                view = notifications_snapshot(true).await.0;
            }
            answer
        }
    };
    let event = serde_json::json!({"actor":"coronatio","verb":"update-now","target":"notification",
        "id":id.chars().take(128).collect::<String>(), "outcome":if success {"ok"} else {"refused"},
        "durationMs":started.elapsed().as_millis(), "signal":signal});
    if success {
        tracing::info!("{event}");
    } else {
        tracing::warn!("{event}");
    }
    notification_toast_response(
        notifications_modal_html(&view, session, Some((&message, success)), None, hidden, show_pin.then_some(id.as_str())),
        if success { ToastKind::Info } else { ToastKind::Error },
        if success { "The update was requested." } else { "Could not complete the update. Check the request details below." },
    )
}

async fn notifications_copy_route(attendance_cache: &Arc<AttendanceCacheService>, headers: axum::http::HeaderMap, id: String, query: std::collections::HashMap<String, String>) -> Response {
    let hidden = query.get("view").is_some_and(|value| value == "hidden");
    let session = session_projection_from_headers(attendance_cache, &headers).await;
    let (mut view, _) = notifications_snapshot(false).await;
    let item = view.items.iter().filter(|item| item.id == id).find_map(|item| {
        let act = item.act.as_ref().filter(|act| act.verb == "copy-now")?;
        Some((item, act))
    });
    let (message, ok) = if session != Session::Admin { (UPDATE_ADMIN.to_owned(), false) }
    else if !view.available { (UPDATE_UNREACHABLE.to_owned(), false) }
    else if let Some((item, act)) = item {
        let tag = item.hostname.clone();
        let mac = act.target_mac.clone();
        const PATH: &str = "/api/v1/storage/backup/pair/copy-now";
        let reply = caduceus_actuate_json_with_timeout(
            &mutation_authority(attendance_cache), &headers, PATH, serde_json::json!({"mac":mac}), Duration::from_secs(45)
        ).await;
        let signal = reply.body.get("signal").and_then(serde_json::Value::as_str)
            .or_else(|| crate::bands::caduceus::caduceus_body_signal(&reply.body)).unwrap_or(&reply.first_missing_signal);
        let ok = reply.ok && reply.body.get("ok").and_then(serde_json::Value::as_bool) == Some(true) && reply.body.get("state").and_then(serde_json::Value::as_str) == Some("Queued");
        let message = if ok { format!("Copy started on {tag}.") } else { match signal {
            "backup-copy-night-running" => "Tonight's backup is running. Try again when it's done.".into(),
            "pid2-schedule-fire-running" => format!("{tag} is already copying."),
            "backup-pair-box-unreachable" => format!("{tag} didn't answer."),
            "pin-inlet-missing" => format!("This HomeServer no longer holds {tag}'s PIN. Remove it and pair again."),
            _ => signal.to_owned(),
        }};
        if ok {
            invalidate_backblaze_cache().await;
            view = notifications_snapshot(true).await.0;
            tracing::info!("coronatio {PATH} ok");
        } else {
            tracing::warn!("coronatio {PATH} refused");
        }
        (message, ok)
    } else { ("That notification is already gone".to_owned(), false) };
    notification_toast_response(
        notifications_modal_html(&view, session, Some((&message, ok)), None, hidden, None),
        if ok { ToastKind::Info } else { ToastKind::Error },
        if ok { "Backup copy started." } else { "Could not start the backup copy. Check the request details below." },
    )
}

async fn notifications_action_route(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Path((id, action)): Path<(String, String)>,
    axum::extract::Query(query): axum::extract::Query<std::collections::HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if !matches!(action.as_str(), "accept" | "dismiss" | "hide" | "unhide" | "update-now" | "copy-now") { return StatusCode::NOT_FOUND.into_response(); }
    if action == "copy-now" { return notifications_copy_route(&state.attendance_cache, headers, id, query).await; }
    if action == "update-now" { return notifications_update_route(&state.attendance_cache, headers, id, query, body).await; }
    let started = Instant::now();
    let (names, child_pin) = if action != "accept" {
        (Vec::new(), None)
    } else if headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).is_some_and(|v| v.starts_with("application/json")) {
        let value: serde_json::Value = serde_json::from_slice(&body).unwrap_or_default();
        let names = value.get("names").and_then(serde_json::Value::as_array).into_iter().flatten()
            .filter_map(serde_json::Value::as_str).map(str::to_owned).collect::<Vec<_>>();
        let child_pin = value.get("child_pin").and_then(serde_json::Value::as_str).map(str::to_owned);
        (names, child_pin)
    } else {
        let mut names = Vec::new();
        let mut child_pin = None;
        for (key, value) in url::form_urlencoded::parse(&body) {
            match key.as_ref() {
                "names" => names.push(value.into_owned()),
                "child_pin" if child_pin.is_none() => child_pin = Some(value.into_owned()),
                _ => {}
            }
        }
        (names, child_pin)
    };
    drop(body);
    let forwarded_names: Vec<&str> = names.iter().map(|name| name.trim()).filter(|name| !name.is_empty()).collect();
    let path = match action.as_str() {
        "hide" => "/api/v1/appliance/household-notification-ledger/set-one-household-notification-hidden-on-by-its-id".to_owned(),
        "unhide" => "/api/v1/appliance/household-notification-ledger/set-one-household-notification-hidden-off-by-its-id".to_owned(),
        "accept" => "/api/v1/appliance/household-notification-ledger/admit-one-house-link-up-notification-by-its-id".to_owned(),
        _ => "/api/v1/appliance/household-notification-ledger/retire-one-household-notification-from-view-by-its-id".to_owned(),
    };
    let request_body = match action.as_str() {
        "accept" => {
            let mut payload = serde_json::json!({"id":id});
            if !forwarded_names.is_empty() {
                payload["names"] = serde_json::json!(forwarded_names);
            }
            if let Some(pin) = child_pin.filter(|pin| !pin.is_empty()) {
                payload["child_pin"] = serde_json::Value::String(pin);
            }
            payload
        }
        _ => serde_json::json!({"id":id}),
    };
    let request_headers = headers.clone();
    let request_path = path.clone();
    let unattended = matches!(action.as_str(), "hide" | "unhide");
    let readback = async {
        if unattended { caduceus_http_json("POST", &request_path, request_body, None).await }
        else { caduceus_actuate_json(&mutation_authority(&state.attendance_cache), &request_headers, &request_path, request_body).await }
    }.await;
    let ok = readback.ok && readback.body.get("ok").and_then(serde_json::Value::as_bool) == Some(true)
        && (!unattended || caduceus_receipt_matches_path(&readback.body, &readback.path));
    let signal = readback.body.get("signal").and_then(serde_json::Value::as_str)
        .or_else(|| crate::bands::caduceus::caduceus_body_signal(&readback.body)).unwrap_or(&readback.first_missing_signal);
    let message = if ok {
        match action.as_str() { "accept" => "Request accepted", "dismiss" => "Request dismissed", "hide" => "Hidden", _ => "Back on your bell" }
    } else { notifications_message(signal) };
    let deed_signal = if ok { "none" } else {
        match signal {
            "link-up-name-invalid" | "link-up-name-taken" | "link-up-admin-required" | "link-up-accept-on-homeserver"
            | "link-up-child-pin-required" | "link-up-child-pin-wrong" | "link-up-child-sub-ca-prepare-failed"
            | "link-up-child-sub-ca-sign-failed" | "link-up-child-sub-ca-install-failed" => signal,
            _ => "notification-action-refused",
        }
    };
    // A change is one short deed; neither the names, PIN nor request/receipt body is logged.
    let event = serde_json::json!({"actor":"coronatio","verb":action,"target":"notification",
        "id":id.chars().take(128).collect::<String>(),"outcome":if ok {"ok"} else {"refused"},
        "durationMs":started.elapsed().as_millis(),"signal":deed_signal,
        "first_missing_field":if matches!(signal, "link-up-name-invalid" | "link-up-name-taken") { Some("names") } else { None }});
    if ok {
        tracing::info!("{event}");
    } else {
        tracing::warn!("{event}");
    }
    let (view, _) = notifications_snapshot(ok || unattended).await;
    let session = session_projection_from_headers(&state.attendance_cache, &headers).await;
    let mut response = notification_toast_response(
        notifications_modal_html(
            &view, session, Some((message, ok)), (!ok && action == "accept").then_some((id.as_str(), names.as_slice())),
            query.get("view").is_some_and(|value| value == "hidden"), None,
        ),
        if ok { ToastKind::Success } else { ToastKind::Error },
        if ok {
            match action.as_str() {
                "accept" => "Request accepted.",
                "dismiss" => "Request dismissed.",
                "hide" => "Notification hidden.",
                "unhide" => "Notification restored.",
                _ => "Notification updated.",
            }
        } else {
            "Could not complete this notification action. Check the request details below."
        },
    );
    if ok {
        response.headers_mut().insert("hx-trigger", HeaderValue::from_static("notifications.status"));
    }
    response
}
