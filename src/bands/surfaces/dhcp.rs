use std::sync::Arc;
use crate::bands::caduceus_access::AttendanceCacheService;
use axum::extract::State;
use crate::bands::contracts::AppState;
use std::net::Ipv4Addr;

use axum::{Form as UrlForm, Json};
use axum::extract::{Path, rejection::FormRejection};
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use maud::{Markup, Render, html};
use serde::Deserialize;
use serde_json::{Value, json};
use xenia_kit::composite::{ScaleBand, ScaleBandSeats, ScaleMark, ScaleStrip, ScaleTone, UtilityRow, UtilityRowSeats, UtilityRows};
use xenia_kit::fragment::DataSeat;
use xenia_kit::ux::{Button, ButtonTone, Form, Hx, Input, Size, Slider, Swap, Toast, ToastKind};
use crate::bands::caduceus::{
    caduceus_http_json, caduceus_http_json_with_attendance_and_document, caduceus_receipt_matches_path,
    CADUCEUS_STAFF_RECEIPT_SCHEMA, CaduceusHttpReadback,
};
use crate::bands::caduceus_access::{attendance_from_headers, document_incarnation_from_headers};
use crate::bands::iris::Session;
use crate::bands::mutation_authority::{
    admin_fragment_caduceus_json_request, mutation_response_status, translation_debt_readback,
};
use crate::bands::router_readback::{expired_attendance_fragment_response, no_store, session_from_headers, session_projection_from_headers};
use super::OptionalJson;
use super::device_identity::device_identity_payload;

pub(crate) const DEVICES_NUMBERS: &str = "/admit/devices/numbers";
pub(crate) const DEVICES_NUMBERS_SAVE: &str = "/admit/devices/numbers/save";
const SET_POOL_BOUNDARY: &str = "/api/v1/network/kea-dhcp/set-the-max-reservations-of-the-kea-dhcp4-pool-boundary";
const LIST_RESERVATIONS: &str = "/api/v1/network/kea-dhcp/list-the-dhcp-reservations-from-the-kea-configuration";
const LAST_HOST: i64 = 254;

fn dhcp_guest_refusal(path: &str) -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(serde_json::json!({
            "schema": "coronatio.dhcp.read.refusal.v1",
            "ok": false,
            "success": false,
            "path": path,
            "error": "admin-session-required",
            "firstMissingSignal": "admin-session-required"
        })),
    )
        .into_response()
}

async fn dhcp_readback(_headers: &axum::http::HeaderMap, path: &str) -> CaduceusHttpReadback {
    let Some(target) = (match path {
        "/api/dhcp/status" => Some("/api/v1/network/kea-dhcp/status-the-kea-dhcp4-server-unit-and-its-configuration-validity"),
        "/api/dhcp/leases" => Some("/api/v1/network/kea-dhcp/list-the-dhcp-leases-from-the-kea-lease-file"),
        "/api/dhcp/health" => Some("/api/v1/network/kea-dhcp/verify-the-health-of-the-kea-dhcp4-service-and-its-configuration"),
        "/api/dhcp/statistics" => Some("/api/v1/network/kea-dhcp/read-the-pool-usage-statistics-of-kea-dhcp4"),
        "/api/dhcp/pool-boundary" => Some("/api/v1/network/kea-dhcp/read-the-pool-boundary-of-the-kea-dhcp4-subnet"),
        _ => None,
    }) else {
        let historical_target = match path {
            "/api/dhcp/reservations" => Some("/api/v1/network/dhcp/reservations"),
            "/api/dhcp/config" => Some("/api/v1/network/dhcp"),
            _ => None,
        };
        return translation_debt_readback("GET", path, historical_target, None);
    };
    caduceus_http_json("POST", target, serde_json::json!({}), None).await
}

fn strip_dhcp_identity(value: &serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(fields) => serde_json::Value::Object(
            fields
                .iter()
                .filter(|(key, _)| {
                    !matches!(
                        key.as_str(),
                        "hostname"
                            | "hostName"
                            | "mac"
                            | "macAddress"
                            | "hw-address"
                            | "hwAddress"
                            | "ip"
                            | "ipAddress"
                            | "clientId"
                            | "reservationId"
                            | "leases"
                            | "reservations"
                    )
                })
                .map(|(key, value)| (key.clone(), strip_dhcp_identity(value)))
                .collect(),
        ),
        serde_json::Value::Array(values) => {
            serde_json::Value::Array(values.iter().map(strip_dhcp_identity).collect())
        }
        other => other.clone(),
    }
}

fn dhcp_read_payload(path: &str, readback: CaduceusHttpReadback) -> serde_json::Value {
    // Keep a foreign-stop receipt intact so the pool reader can reject it;
    // unwrapping its legacy payload here would hide the stop before that check.
    if path == "/api/dhcp/pool-boundary"
        && readback.body.get("schema").and_then(serde_json::Value::as_str) == Some(CADUCEUS_STAFF_RECEIPT_SCHEMA)
        && !caduceus_receipt_matches_path(&readback.body, &readback.path)
    {
        return readback.body;
    }
    if path == "/api/dhcp/leases" {
        device_identity_payload(readback.body)
    } else {
        readback.body.get("result").cloned().unwrap_or(readback.body)
    }
}

pub(super) async fn dhcp_read_route(State(state): State<AppState>, headers: axum::http::HeaderMap, uri: Uri) -> Response {
    let path = uri.path();
    let session = session_projection_from_headers(&state.attendance_cache, &headers).await;
    if session == Session::Guest
        && matches!(
            path,
            "/api/dhcp/leases"
                | "/api/dhcp/reservations"
                | "/api/dhcp/config"
                | "/api/dhcp/pool-boundary"
        )
    {
        return dhcp_guest_refusal(path);
    }

    let readback = dhcp_readback(&headers, path).await;
    if !readback.ok {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({
                "schema": "coronatio.dhcp.read.error.v1",
                "ok": false,
                "success": false,
                "path": path,
                "authority": "Caduceus network dhcp",
                "caduceusStatus": readback.status,
                "firstMissingSignal": readback.first_missing_signal
            })),
        )
            .into_response();
    }

    let body = dhcp_read_payload(path, readback);
    let body = match session {
        Session::Admin => body,
        Session::Guest => strip_dhcp_identity(&body),
    };
    (StatusCode::OK, Json(body)).into_response()
}

async fn dhcp_mutation_response(
    attendance_cache: &Arc<AttendanceCacheService>,
    headers: &axum::http::HeaderMap,
    method: &str,
    path: &str,
    target: &str,
    metadata: serde_json::Value,
) -> Response {
    if session_from_headers(attendance_cache, headers).await != Session::Admin {
        return dhcp_guest_refusal(path);
    }
    let readback = admin_fragment_caduceus_json_request(attendance_cache, headers, "POST", target, metadata).await;
    dhcp_mutation_result_response(method, path, readback)
}

fn dhcp_mutation_result_response(
    method: &str,
    path: &str,
    readback: CaduceusHttpReadback,
) -> Response {
    if readback.ok {
        return (StatusCode::OK, Json(device_identity_payload(readback.body))).into_response();
    }
    if readback.status > 0 && readback.body != serde_json::json!({"error": "caduceus-mutation-refused"}) {
        let status = StatusCode::from_u16(readback.status)
            .ok()
            .filter(|status| status.is_client_error() || status.is_server_error())
            .unwrap_or(StatusCode::BAD_GATEWAY);
        return (status, Json(readback.body)).into_response();
    }
    (
        mutation_response_status(&readback),
        Json(serde_json::json!({
            "schema": "coronatio.dhcp.mutation.error.v1",
            "ok": false,
            "success": false,
            "accepted": false,
            "method": method,
            "path": path,
            "authority": "Caduceus DHCP staff execution",
            "caduceusStatus": readback.status,
            "firstMissingSignal": readback.first_missing_signal
        })),
    )
        .into_response()
}

pub(super) async fn dhcp_reservation_create_route(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    OptionalJson(payload): OptionalJson<serde_json::Value>,
) -> Response {
    let input = payload.map(|Json(value)| value).unwrap_or_else(|| serde_json::json!({}));
    let mut body = serde_json::json!({});
    for (source, target) in [("mac", "hw_address"), ("ip", "ip_address"), ("hostname", "hostname")] {
        if let Some(value) = input.get(source) {
            body[target] = value.clone();
        }
    }
    dhcp_mutation_response(
        &state.attendance_cache,
        &headers,
        "POST",
        "/api/dhcp/reservations",
        "/api/v1/network/kea-dhcp/add-one-reservation-by-its-mac-with-its-ip-and-hostname",
        body,
    ).await
}

pub(super) async fn dhcp_reservation_update_route(
    State(state): State<AppState>,
    Path(reservation_id): Path<String>,
    headers: axum::http::HeaderMap,
    OptionalJson(payload): OptionalJson<serde_json::Value>,
) -> Response {
    let path = format!("/api/dhcp/reservations/{reservation_id}");
    let input = payload
        .map(|Json(value)| value)
        .unwrap_or_else(|| serde_json::json!({}));
    let mut body = serde_json::json!({"identifier": reservation_id});
    if let Some(ip) = input.get("ip") {
        body["new_ip"] = ip.clone();
    }
    dhcp_mutation_response(&state.attendance_cache, &headers, "PUT", &path, "/api/v1/network/kea-dhcp/set-the-ip-of-one-reservation-by-its-identifier", body).await
}

pub(super) async fn dhcp_reservation_delete_route(
    State(state): State<AppState>,
    Path(reservation_id): Path<String>,
    headers: axum::http::HeaderMap,
) -> Response {
    let path = format!("/api/dhcp/reservations/{reservation_id}");
    dhcp_mutation_response(&state.attendance_cache, &headers, "DELETE", &path, "/api/v1/network/kea-dhcp/remove-one-reservation-by-its-identifier", serde_json::json!({"identifier": reservation_id})).await
}

pub(super) async fn dhcp_pool_boundary_route(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    OptionalJson(payload): OptionalJson<serde_json::Value>,
) -> Response {
    let input = payload.map(|Json(value)| value).unwrap_or_else(|| serde_json::json!({}));
    let mut body = serde_json::json!({});
    if let Some(value) = input.get("max_reservations") {
        body["max_reservations"] = value.clone();
    }
    dhcp_mutation_response(
        &state.attendance_cache,
        &headers,
        "POST",
        "/api/dhcp/pool-boundary",
        SET_POOL_BOUNDARY,
        body,
    ).await
}

pub(crate) async fn devices_numbers_get(headers: HeaderMap) -> Response {
    devices_numbers_fragment(&headers, "", None).await
}

#[derive(Deserialize)]
pub(crate) struct NumbersForm {
    max_reservations: i64,
}

pub(crate) async fn devices_numbers_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    form: Result<UrlForm<NumbersForm>, FormRejection>,
) -> Response {
    let (feedback, kind) = match form {
        Ok(UrlForm(form)) if (0..LAST_HOST).contains(&form.max_reservations) => {
            let reply = admin_fragment_caduceus_json_request(
                &state.attendance_cache,
                &headers, "POST", SET_POOL_BOUNDARY, json!({"max_reservations": form.max_reservations}),
            ).await;
            if reply.status == 401 {
                return expired_attendance_fragment_response();
            }
            if numbers_payload(&reply).is_some() && reply.body["ok"] == true {
                ("Reserved-address boundary saved.", ToastKind::Success)
            } else {
                ("Could not save the reserved-address boundary. Check the current numbers below before trying again.", ToastKind::Error)
            }
        }
        _ => ("Choose a valid number of reserved addresses and try again.", ToastKind::Error),
    };
    devices_numbers_fragment(&headers, feedback, Some((kind, feedback))).await
}

fn numbers_payload(reply: &CaduceusHttpReadback) -> Option<&Value> {
    let body = &reply.body;
    if !reply.ok || !(200..300).contains(&reply.status) || (body["schema"] == CADUCEUS_STAFF_RECEIPT_SCHEMA
        && !caduceus_receipt_matches_path(body, &reply.path)) {
        return None;
    }
    // The named DHCP stops can return either a result or a native payload.result.
    let payload = body.get("payload").unwrap_or(body);
    let result = body.get("result").or_else(|| payload.get("result")).unwrap_or(payload);
    [body, payload, result].into_iter().all(|part| {
        !["ok", "success", "accepted", "converged"].iter().any(|key| part[key] == false)
            && !matches!(part["outcome"].as_str(), Some("failed" | "refused"))
            && !part["firstMissingSignal"].as_str().is_some_and(|signal| signal != "none" && !signal.is_empty())
    }).then_some(result)
}

#[derive(Deserialize)]
struct NumbersStatistics {
    homeserver_ip: Option<Ipv4Addr>,
    reservations_count: u32,
    reservations_total: u32,
    leases_count: u32,
    leases_total: Option<u32>,
}

impl NumbersStatistics {
    fn limits(&self) -> Option<(i64, i64, i64)> {
        let min = i64::from(self.reservations_count);
        let value = min.max(i64::from(self.reservations_total));
        let max = value.max(LAST_HOST - 1 - i64::from(self.leases_count));
        (max < LAST_HOST).then_some((min, value, max))
    }
}

#[derive(Deserialize)]
struct NumbersBoundary {
    subnet: String,
    start: Ipv4Addr,
    end: Ipv4Addr,
}

#[derive(Deserialize)]
struct NumbersReservation {
    #[serde(rename = "ip-address", alias = "ip", alias = "ipAddress")]
    ip: Ipv4Addr,
    hostname: Option<String>,
}

async fn devices_numbers_fragment(headers: &HeaderMap, feedback: &str, toast: Option<(ToastKind, &str)>) -> Response {
    let proof = attendance_from_headers(headers);
    let document = document_incarnation_from_headers(headers);
    let (statistics, boundary, reservations) = tokio::join!(
        dhcp_readback(headers, "/api/dhcp/statistics"),
        dhcp_readback(headers, "/api/dhcp/pool-boundary"),
        caduceus_http_json_with_attendance_and_document(
            "POST", LIST_RESERVATIONS, json!({}), proof.as_ref(), document.as_deref(),
        ),
    );
    if reservations.status == 401 {
        return expired_attendance_fragment_response();
    }
    let statistics = numbers_payload(&statistics).and_then(|v| NumbersStatistics::deserialize(v).ok());
    let boundary = numbers_payload(&boundary).and_then(|v| v.as_array()?.first())
        .and_then(|v| NumbersBoundary::deserialize(v).ok());
    let reservations = numbers_payload(&reservations).and_then(|v| Vec::<NumbersReservation>::deserialize(v).ok());
    let content = html! {
        p data-devices-fragment-status role="status" aria-live="polite" hidden[feedback.is_empty()] { (feedback) }
        @if let Some((stats, pool)) = statistics.as_ref().zip(boundary.as_ref()) {
            @if let Some(strip) = numbers_strip(stats, pool, reservations.as_deref().unwrap_or_default()) {
                (strip)
            } @else {
                p { "The network strip is unavailable for this address range." }
            }
            (numbers_range_row(stats, pool, reservations.as_deref()))
        } @else {
            p { "DHCP numbers are unavailable. Reopen Numbers to check again." }
        }
    };
    let content = match toast {
        Some((kind, message)) => html! { (content) (Toast::new(kind, message)) },
        None => content,
    };
    no_store(Html(content.into_string()).into_response())
}

fn numbers_strip(stats: &NumbersStatistics, pool: &NumbersBoundary, reservations: &[NumbersReservation]) -> Option<Markup> {
    let network: Ipv4Addr = pool.subnet.strip_suffix("/24")?.parse().ok()?;
    let home = stats.homeserver_ip?;
    let unit = |ip: Ipv4Addr| {
        let octets = ip.octets();
        (octets[..3] == network.octets()[..3]).then_some(i64::from(octets[3]))
    };
    let (first, last) = (unit(pool.start)?, unit(pool.end)?);
    let lease_end = last + i64::from(stats.leases_total?);
    if network.octets()[3] != 0 || unit(home)? != 1 || first < 2 || last < first - 1 || lease_end > LAST_HOST {
        return None;
    }
    let bands = [
        ("home", "HomeServer", 1, 1, ScaleTone::Primary),
        ("reserved", "Reserved", first, last, ScaleTone::Accent),
        ("lease", "Lease pool", last + 1, lease_end, ScaleTone::Success),
        ("spare", "Spare", lease_end + 1, LAST_HOST, ScaleTone::Muted),
    ].into_iter().filter(|(_, _, first, last, _)| first <= last).map(|(id, name, first, last, tone)| {
        let count = last - first + 1;
        let measured = matches!(id, "reserved" | "lease");
        let keyed = |key| vec![numbers_seat(key, Some(id))];
        ScaleBand {
            id: id.into(), name: name.into(), first, last, tone: Some(tone),
            inside: measured.then(|| format!("{}%", (count * 100 + LAST_HOST / 2) / LAST_HOST)),
            caption: Some(format!("{count} {}", if count == 1 { "number" } else { "numbers" })),
            seats: ScaleBandSeats {
                band: if measured { vec![numbers_seat("data-explain-part", Some(id))] } else { vec![] },
                inside: vec![], range: keyed("data-network-range"), caption: keyed("data-network-caption"),
            },
        }
    }).collect();
    let marks = reservations.iter().filter_map(|row| {
        let unit = unit(row.ip)?;
        (1..=LAST_HOST).contains(&unit).then(|| ScaleMark {
            unit, label: format!("{}, {}", row.hostname.as_deref().filter(|name| !name.is_empty()).unwrap_or("Unknown device"), row.ip),
        })
    }).collect();
    Some(html! {
        div data-network-overview data-reserved-start=(first) data-reserved-end=(last) data-lease-end=(lease_end) {
            p data-network-summary { "Your home network: " (pool.subnet) ", " (LAST_HOST) " numbers to hand out." }
            (ScaleStrip {
                label: "Network numbers".into(), first: 1, last: LAST_HOST, bands, marks,
                seats: vec![numbers_seat("data-network-strip", None), numbers_seat("data-explain-part", Some("network-strip"))],
                marks_seats: vec![numbers_seat("data-network-marks", None)],
            })
            p data-network-home { (home) " is your HomeServer. Every device asks it for a number and for names, and goes through it to reach the internet." }
        }
    })
}

fn numbers_seat(name: &str, value: Option<&str>) -> DataSeat {
    DataSeat::new(name, value.map(str::to_owned)).expect("valid Numbers seat")
}

fn numbers_range_row(stats: &NumbersStatistics, pool: &NumbersBoundary, reservations: Option<&[NumbersReservation]>) -> Markup {
    let Some((min, value, max)) = stats.limits() else {
        return html! { p { "The reserved-address limit is unavailable." } };
    };
    let note = match reservations.map(|rows| rows.iter().filter(|row| row.ip < pool.start || row.ip > pool.end).count()) {
        None => Some("Pinned-device marks are unavailable. Reopen Numbers to check again.".into()),
        Some(0) => None,
        Some(1) => Some("1 pinned device uses a number outside the reserved block. That's fine: it still keeps its number.".into()),
        Some(count) => Some(format!("{count} pinned devices use numbers outside the reserved block. That's fine: they still keep their numbers.")),
    };
    let row = UtilityRow {
        label: "Reserved addresses".into(),
        state_markup: Some(html! {
            span data-dhcp-boundary-value { (value) } " (" span data-dhcp-boundary-min { (min) } "–" span data-dhcp-boundary-max { (max) } ")"
        }),
        sub: Some("The first numbers are kept for pinned devices. The rest go to whoever walks in, first come first served. Slide to keep more or fewer, then press Apply.".into()),
        note_hidden: note.is_none(), note,
        actions: Some(Button {
            tone: Some(ButtonTone::Primary), size: Some(Size::Small), disabled: true,
            seats: vec![numbers_seat("data-dhcp-boundary-save", None), numbers_seat("data-numbers-control", None)],
            ..Button::new("Apply")
        }.render()),
        body: Some(html! {
            (Slider {
                min, max, value, disabled: min == max, id: Some("devices-reservation-boundary".into()),
                aria_label: Some("Reserved addresses".into()), input_seats: vec![numbers_seat("data-dhcp-boundary", None), numbers_seat("data-numbers-control", None)],
                ..Slider::default()
            })
            (Input { kind: Some("hidden".into()), name: Some("max_reservations".into()), value: Some(value.to_string()), ..Input::default() })
        }),
        seats: UtilityRowSeats {
            row: vec![numbers_seat("data-dhcp-boundary-control", None), numbers_seat("data-explain-part", Some("range-row"))],
            note: vec![numbers_seat("data-dhcp-range-warning", None)], ..Default::default()
        },
        ..Default::default()
    };
    Form {
        method_post: true,
        hx: Hx {
            post: Some(DEVICES_NUMBERS_SAVE.into()), target: Some("#devices-numbers".into()), swap: Some(Swap::InnerHtml),
            disabled_elt: Some("[data-tab-scope=devices-views] [data-dns-control]:enabled, #devices-numbers [data-numbers-control]:enabled".into()),
            ..Hx::default()
        },
        seats: vec![numbers_seat("data-hx-sync", Some("closest [data-tab-scope=devices-views]:drop"))],
        body: UtilityRows { label: "Reserved addresses".into(), rows: vec![row] }.render(),
        ..Form::default()
    }.render()
}
