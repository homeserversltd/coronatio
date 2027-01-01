use crate::bands::xenia_discovery::XeniaStatusService;
use crate::bands::iris;
use crate::bands::caduceus::{
    AdminMutationResult, caduceus_http_json,
    caduceus_http_json_with_attendance_and_document_timeout, caduceus_http_timeout,
    caduceus_receipt_matches_path, CADUCEUS_STAFF_RECEIPT_SCHEMA, CaduceusHttpReadback,
};
use crate::bands::contracts::{
    AdminServiceStateReadback, CoronatioTabContract, StatsDrive, StatsKeaLease, StatsKeaLeases, StatsService,
    ThemeCatalogResponse,
};
use crate::bands::surfaces::{canonical_network_note_mac, device_identity_payload};
use crate::bands::iris::{IrisFacts, RenderState, Session, TabGrant};
use crate::bands::routes::{
    build_tab_contracts, build_tab_contracts_from_inputs, iris_facts_from_homeserver_value,
    load_homeserver_json_sync, read_appliance_cartridges, registry_config_value, registry_starred,
    theme_catalog_response, ApplianceCartridge,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use super::registry_startup::normalize_tab_id;

pub(crate) fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub(crate) fn caduceus_admin_service_state(id: &str, readback: &CaduceusHttpReadback) -> AdminServiceStateReadback {
    let label = match id {
        "ssh-password-authentication" => "SSH Password Authentication",
        "ssh-service" => "SSH Service",
        "samba-file-sharing" => "Samba File Sharing",
        "passwordless-sudo" => "Skip password for admin commands",
        _ => "Service",
    };
    if !readback.ok {
        return AdminServiceStateReadback {
            id: id.to_string(),
            label: label.to_string(),
            enabled: false,
            state: "Unavailable".to_string(),
            source: format!("Caduceus {} unavailable: {}", readback.path, readback.first_missing_signal),
        };
    }
    let (enabled, state, source) = match id {
        "ssh-password-authentication" => {
            let readback_body = readback.body.get("readback");
            let directives_value = readback_body
                .and_then(|readback| readback.get("directives"))
                .and_then(|directives| directives.get("PasswordAuthentication"));
            let (source_field, selected_value) = match directives_value {
                Some(value) => ("readback.directives.PasswordAuthentication", Some(value)),
                None => (
                    "readback.effective.PasswordAuthentication",
                    readback_body
                        .and_then(|readback| readback.get("effective"))
                        .and_then(|effective| effective.get("PasswordAuthentication")),
                ),
            };
            let value = selected_value.and_then(serde_json::Value::as_str);
            match value {
                Some(value) if value.eq_ignore_ascii_case("yes") => (
                    true,
                    "Enabled".to_string(),
                    format!("Caduceus {} {}", readback.path, source_field),
                ),
                Some(value) if value.eq_ignore_ascii_case("no") => (
                    false,
                    "Disabled".to_string(),
                    format!("Caduceus {} {}", readback.path, source_field),
                ),
                _ => (
                    false,
                    "Unavailable".to_string(),
                    format!("Caduceus {} unavailable: ssh-password-authentication-readback-unknown", readback.path),
                ),
            }
        }
        "ssh-service" => {
            let service = readback.body.get("readback").and_then(|readback| readback.get("service"));
            let unit = service
                .and_then(|service| service.get("unit"))
                .and_then(serde_json::Value::as_str)
                .filter(|unit| !unit.trim().is_empty());
            let active = service
                .and_then(|service| service.get("active"))
                .and_then(serde_json::Value::as_bool);
            match (unit, active) {
                (Some(unit), Some(active)) => (
                    active,
                    if active { "Running" } else { "Stopped" }.to_string(),
                    format!("Caduceus {} readback.service.active ({})", readback.path, unit),
                ),
                _ => (
                    false,
                    "Unavailable".to_string(),
                    format!("Caduceus {} unavailable: ssh-service-readback-unknown", readback.path),
                ),
            }
        }
        "samba-file-sharing" => {
            let running = readback
                .body
                .get("readback")
                .and_then(|readback| readback.get("running"))
                .and_then(serde_json::Value::as_bool);
            match running {
                Some(true) => (
                    true,
                    "Running".to_string(),
                    format!("Caduceus {} readback.running", readback.path),
                ),
                Some(false) => (
                    false,
                    "Stopped".to_string(),
                    format!("Caduceus {} readback.running", readback.path),
                ),
                None => (
                    false,
                    "Unavailable".to_string(),
                    format!("Caduceus {} unavailable: samba-service-readback-unknown", readback.path),
                ),
            }
        }
        "passwordless-sudo" => match readback.body.get("passwordless_sudo").and_then(serde_json::Value::as_bool) {
            Some(enabled) => (
                enabled,
                if enabled { "Enabled" } else { "Disabled" }.to_string(),
                format!("Caduceus {} passwordless_sudo", readback.path),
            ),
            None => (
                false,
                "Unavailable".to_string(),
                format!("Caduceus {} unavailable: passwordless-sudo-readback-unknown", readback.path),
            ),
        },
        _ => (
            false,
            "Unavailable".to_string(),
            format!("Caduceus {} unavailable: unknown-admin-service", readback.path),
        ),
    };
    AdminServiceStateReadback { id: id.to_string(), label: label.to_string(), enabled, state, source }
}

fn render_admin_service_card_html(id: &str, readback: Option<&CaduceusHttpReadback>) -> String {
    use maud::{html, Render};
    use xenia_kit::{
        composite::{InformedBoolean, ScaleTone},
        fragment::DataSeat,
        ux::{Button, Hx, Size, Swap},
    };

    let mut pill = match id {
        "ssh-password-authentication" => InformedBoolean {
            icon: Some("🔒".into()), active_tone: ScaleTone::Warning,
            ..InformedBoolean::new("SSH Password Auth", xenia_kit::explain_dot!("SSH Password Auth", "Lets you sign in over SSH with a password instead of a key.", Does, "Turn off when SSH keys are set up."))
        },
        "ssh-service" => InformedBoolean {
            active_tone: ScaleTone::Success,
            ..InformedBoolean::new("SSH Service", xenia_kit::explain_dot!("SSH Service", "Turns remote terminal access (SSH) on or off for this HomeServer.", Does, "Existing settings are kept when stopped."))
        },
        "samba-file-sharing" => InformedBoolean {
            active_tone: ScaleTone::Success,
            ..InformedBoolean::new("Samba File Sharing", xenia_kit::explain_dot!("Samba File Sharing", "Shares your NAS folders over your local network (SMB).", Does, "Devices on the LAN will lose share access when off."))
        },
        "passwordless-sudo" => InformedBoolean {
            active_tone: ScaleTone::Warning,
            ..InformedBoolean::new("Skip password for admin commands", xenia_kit::explain_dot!("Skip password for admin commands", "Lets the owner use sudo without entering their account password.", Does, "Turn off to require the owner password."))
        },
        _ => {
            let fault = readback.filter(|value| !value.ok).map(|value| value.first_missing_signal.as_str())
                .unwrap_or("admin-service-state-unavailable");
            let pill = Button {
                disabled: true, button_type: true, size: Some(Size::Small),
                seats: vec![
                    DataSeat::new("data-admin-toggle-card", Some(id.into())).expect("valid seat"),
                    DataSeat::new("data-service-card-fault-kind", Some(fault.into())).expect("valid seat"),
                    DataSeat::new("data-real-state", Some("Unavailable".into())).expect("valid seat"),
                ],
                ..Button::new("Service")
            };
            return html! { (pill) span class="admin-service-unavailable" { "Unavailable" } }.into_string();
        },
    };
    let service = readback.map(|readback| caduceus_admin_service_state(id, readback));
    let state_known = service.as_ref().is_some_and(|service| !matches!(service.state.as_str(), "Unavailable" | "Unknown")
        && !service.state.starts_with("Unavailable ("));
    let fault_kind = readback
        .filter(|readback| !readback.ok)
        .map(|readback| readback.first_missing_signal.clone())
        .or_else(|| (!state_known).then(|| "admin-service-state-unavailable".to_string()));
    pill.seats.push(DataSeat::new("data-admin-toggle-card", Some(id.into())).expect("valid seat"));
    if let Some(fault_kind) = fault_kind {
        pill.disabled = true;
        pill.aria_label = Some(format!("{} — state unavailable", pill.label));
        pill.seats.push(DataSeat::new("data-service-card-fault-kind", Some(fault_kind)).expect("valid seat"));
        pill.seats.push(DataSeat::new("data-real-state", Some("Unavailable".into())).expect("valid seat"));
        if let Some(service) = &service {
            pill.seats.push(DataSeat::new("data-real-state-source", Some(service.source.clone())).expect("valid seat"));
        }
        return html! { (pill) span class="admin-service-unavailable" { "Unavailable" } }.into_string();
    }
    let service = service.expect("known state has readback");
    pill.checked = service.enabled;
    pill.seats.push(DataSeat::new("data-real-state", Some(service.state.clone())).expect("valid seat"));
    pill.seats.push(DataSeat::new("data-real-state-source", Some(service.source.clone())).expect("valid seat"));
    pill.input_seats = vec![DataSeat::new("data-state-source", Some(service.source.clone())).expect("valid seat")];
    pill.hx = Hx {
            post: Some(format!("/admit/admin/toggle/{id}")),
            target: Some("closest [data-service-card]".into()),
            swap: Some(Swap::InnerHtml),
            disabled_elt: Some("this".into()),
            ..Hx::default()
    };
    pill.render().into_string()
}

pub(crate) fn render_admin_service_card_result_html(id: &str, readback: Option<&CaduceusHttpReadback>, result: Option<&AdminMutationResult>) -> String {
    let mut card = render_admin_service_card_html(id, readback);
    if let Some(result) = result {
        let class = if result.ok { "success" } else { "error" };
        card.push_str(&format!(
            "<div class=\"update-status-container {class}\" data-admin-mutation-result=\"{}\"{} data-og-affordance=\"toast-mapped-to-result-strip\"><strong>{}</strong><span>{}</span><code>{}</code></div>",
            html_escape(&result.action),
            if result.ok { String::new() } else { format!(" data-service-card-fault-kind=\"{}\"", html_escape(&result.first_missing_signal)) },
            html_escape(&result.title),
            html_escape(&result.message),
            html_escape(&result.first_missing_signal),
        ));
    }
    card
}

















const STATS_KEA_LEASES_TTL: std::time::Duration = std::time::Duration::from_secs(30);
const STATS_KEA_LEASES_FAILED_TTL: std::time::Duration = std::time::Duration::from_secs(5);
#[derive(Default)]
struct StatsLeasesCache {
    last_good: Option<(std::time::Instant, Vec<StatsKeaLease>)>,
    observation: Option<(std::time::Instant, bool, String, Option<u64>)>,
    generation: u64,
    sample_generation: u64,
}
static STATS_KEA_LEASES_CACHE: OnceLock<(Mutex<StatsLeasesCache>, tokio::sync::Mutex<()>)> = OnceLock::new();

#[derive(Clone)]
pub(crate) struct StatsKeaLeasesReadback {
    pub(crate) entries: Vec<StatsKeaLease>,
    pub(crate) sampled_at: Option<std::time::Instant>,
    pub(crate) stale: bool,
    pub(crate) first_missing_signal: String,
    pub(crate) last_missed_at: Option<u64>,
    pub(crate) sample_id: Option<String>,
    pub(crate) generation: u64,
}

pub(crate) async fn stats_kea_leases_cached() -> StatsKeaLeasesReadback {
    let (lock, gate) = STATS_KEA_LEASES_CACHE.get_or_init(|| (Mutex::new(StatsLeasesCache::default()), tokio::sync::Mutex::new(())));
    let waiting = gate.try_lock().is_err().then(|| crate::bands::load_trace::current().and_then(|scope| scope.stage_start())).flatten();
    let Ok(_fetch) = tokio::time::timeout(Duration::from_secs(4), gate.lock()).await else {
        let cache = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let (sampled_at, entries) = cache.last_good.as_ref().map(|(at, rows)| (Some(*at), rows.clone())).unwrap_or((None, Vec::new()));
        let result = StatsKeaLeasesReadback {
            entries, sampled_at, stale: true, first_missing_signal: "stats-kea-cache-wait-timeout".to_owned(),
            last_missed_at: Some(stats_tabbar_unix_millis_now()), sample_id: cache.last_good.as_ref().map(|_| format!("stats.raw-leases-{}", cache.sample_generation)), generation: cache.generation,
        };
        let sample_id = result.sample_id.clone();
        let age = result.sampled_at.map(|at| at.elapsed());
        drop(cache);
        if let Some(started) = waiting { crate::bands::load_trace::record_cache_wait(started, "timeout", Some("stats-kea-cache-wait-timeout")); }
        crate::bands::load_trace::record_cache_state("stats.raw-leases", "timeout", sample_id, age);
        return result;
    };
    if let Some(started) = waiting { crate::bands::load_trace::record_cache_wait(started, "completed", None); }
    loop {
        let generation = {
            let cache = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some((observed_at, available, signal, missed_at)) = cache.observation.as_ref() {
                let ttl = if *available { STATS_KEA_LEASES_TTL } else { STATS_KEA_LEASES_FAILED_TTL };
                if observed_at.elapsed() < ttl {
                    let (sampled_at, entries) = cache.last_good.as_ref().map(|(at, rows)| (Some(*at), rows.clone())).unwrap_or((None, Vec::new()));
                    let stale = !*available;
                    let result = StatsKeaLeasesReadback {
                        entries, sampled_at, stale,
                        first_missing_signal: if stale { signal.clone() } else { String::new() },
                        last_missed_at: *missed_at, sample_id: cache.last_good.as_ref().map(|_| format!("stats.raw-leases-{}", cache.sample_generation)), generation: cache.generation,
                    };
                    let sample_id = result.sample_id.clone();
                    let age = result.sampled_at.map(|at| at.elapsed());
                    drop(cache);
                    crate::bands::load_trace::record_cache_state("stats.raw-leases", if stale { "stale" } else { "hit" }, sample_id, age);
                    return result;
                }
            }
            cache.generation
        };
        let fetched = fetch_stats_kea_leases().await;
        let now = std::time::Instant::now();
        let mut cache = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if cache.generation == generation {
            cache.generation = generation.wrapping_add(1);
            match fetched {
                Ok(entries) => {
                    cache.sample_generation = cache.generation;
                    cache.last_good = Some((now, entries));
                    cache.observation = Some((now, true, String::new(), None));
                }
                Err(signal) => {
                    let missed_at = stats_tabbar_unix_millis_now();
                    cache.observation = Some((now, false, signal, Some(missed_at)));
                }
            }
        }
    }
}

async fn fetch_stats_kea_leases() -> Result<Vec<StatsKeaLease>, String> {
    let readback = caduceus_http_json("POST", "/api/v1/network/kea-dhcp/list-the-dhcp-leases-from-the-kea-lease-file", serde_json::json!({}), None).await;
    if !readback.ok { return Err(if readback.first_missing_signal.trim().is_empty() { "caduceus-lease-door-unavailable".to_owned() } else { readback.first_missing_signal }); }
    let rows = readback.body.get("payload").and_then(|payload| payload.get("result")).and_then(serde_json::Value::as_array)
        .ok_or_else(|| "caduceus-lease-result-malformed".to_owned())?;
    rows.iter().take(20).map(|row| {
        let object = row.as_object().ok_or_else(|| "caduceus-lease-row-malformed".to_owned())?;
        Ok(StatsKeaLease {
            hostname: object.get("hostname").and_then(serde_json::Value::as_str).ok_or_else(|| "caduceus-lease-row-malformed".to_owned())?.to_owned(),
            ip: object.get("ip").and_then(serde_json::Value::as_str).ok_or_else(|| "caduceus-lease-row-malformed".to_owned())?.to_owned(),
            mac: object.get("mac").and_then(serde_json::Value::as_str).ok_or_else(|| "caduceus-lease-row-malformed".to_owned())?.to_owned(),
            note: String::new(),
        })
    }).collect()
}

fn stats_tabbar_unix_millis_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis().min(u64::MAX as u128) as u64
}

const STATS_IDENTITY_ROSTER_TTL: std::time::Duration = std::time::Duration::from_secs(30);
const STATS_IDENTITY_ROSTER_FAILED_TTL: std::time::Duration = std::time::Duration::from_secs(5);
#[derive(Default)]
struct StatsIdentityRosterCache {
    last_good: Option<(std::time::Instant, StatsKeaLeases)>,
    observation: Option<(std::time::Instant, bool, String)>,
    generation: u64,
    sample_generation: u64,
}
static STATS_IDENTITY_ROSTER_CACHE: OnceLock<(Mutex<StatsIdentityRosterCache>, tokio::sync::Mutex<()>)> = OnceLock::new();

pub(crate) fn invalidate_stats_identity_roster_cache() {
    if let Some((lock, _)) = STATS_IDENTITY_ROSTER_CACHE.get() {
        let mut cache = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        cache.observation = None;
        cache.generation = cache.generation.wrapping_add(1);
    }
}

fn stats_identity_roster_failure(signal: &str) -> (StatsKeaLeases, String) {
    let signal = signal.trim();
    let signal = if signal.is_empty() || signal.eq_ignore_ascii_case("none") { "caduceus-lease-door-unavailable" } else { signal };
    (StatsKeaLeases { status: "unavailable".to_string(), entries: Vec::new() }, signal.to_string())
}

pub(crate) async fn stats_identity_roster_cached() -> (std::time::Instant, StatsKeaLeases, String) {
    let (lock, gate) = STATS_IDENTITY_ROSTER_CACHE.get_or_init(|| (Mutex::new(StatsIdentityRosterCache::default()), tokio::sync::Mutex::new(())));
    let waiting = gate.try_lock().is_err().then(|| crate::bands::load_trace::current().and_then(|scope| scope.stage_start())).flatten();
    let Ok(_fetch) = tokio::time::timeout(Duration::from_secs(4), gate.lock()).await else {
        let cache = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let (sampled_at, roster) = cache.last_good.as_ref().map(|(at, value)| (*at, value.clone()))
            .unwrap_or_else(|| (std::time::Instant::now(), stats_identity_roster_failure("stats-roster-cache-wait-timeout").0));
        let sample_id = cache.last_good.as_ref().map(|_| format!("stats.identity-roster-{}", cache.sample_generation));
        let age = cache.last_good.as_ref().map(|(at, _)| at.elapsed());
        drop(cache);
        if let Some(started) = waiting { crate::bands::load_trace::record_cache_wait(started, "timeout", Some("stats-roster-cache-wait-timeout")); }
        crate::bands::load_trace::record_cache_state("stats.identity-roster", "timeout", sample_id, age);
        return (sampled_at, roster, "stats-roster-cache-wait-timeout".to_owned());
    };
    if let Some(started) = waiting { crate::bands::load_trace::record_cache_wait(started, "completed", None); }
    loop {
        let generation = {
            let cache = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some((observed_at, available, signal)) = cache.observation.as_ref() {
                let ttl = if *available { STATS_IDENTITY_ROSTER_TTL } else { STATS_IDENTITY_ROSTER_FAILED_TTL };
                if observed_at.elapsed() < ttl {
                    let (sampled_at, roster) = cache.last_good.as_ref().map(|(at, value)| (*at, value.clone()))
                        .unwrap_or_else(|| (std::time::Instant::now(), stats_identity_roster_failure(signal).0));
                    let result_signal = if *available { String::new() } else { signal.clone() };
                    let sample_id = cache.last_good.as_ref().map(|_| format!("stats.identity-roster-{}", cache.sample_generation));
                    let age = cache.last_good.as_ref().map(|(at, _)| at.elapsed());
                    let state = if *available { "hit" } else { "stale" };
                    drop(cache);
                    crate::bands::load_trace::record_cache_state("stats.identity-roster", state, sample_id, age);
                    return (sampled_at, roster, result_signal);
                }
            }
            cache.generation
        };
        let fetched = fetch_stats_identity_roster().await;
        let now = std::time::Instant::now();
        let mut cache = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if cache.generation == generation {
            cache.generation = generation.wrapping_add(1);
            match fetched {
                Ok(roster) => {
                    cache.sample_generation = cache.generation;
                    cache.last_good = Some((now, roster));
                    cache.observation = Some((now, true, String::new()));
                }
                Err(signal) => cache.observation = Some((now, false, signal)),
            }
        }
    }
}

async fn fetch_stats_identity_roster() -> Result<StatsKeaLeases, String> {
    let deadline = std::time::Instant::now() + Duration::from_secs(4);
    let Some(remaining) = deadline.checked_duration_since(std::time::Instant::now()) else { return Err("stats-roster-source-deadline-exhausted".to_owned()); };
    let roster = caduceus_http_json_with_attendance_and_document_timeout(
        "POST", "/api/v1/network/identity/device/list", serde_json::json!({}), None, None, remaining,
    ).await;
    if !roster.ok || roster.status == 0 { return Err(if roster.first_missing_signal.trim().is_empty() { "caduceus-lease-door-unavailable".to_owned() } else { roster.first_missing_signal }); }
    let Some(remaining) = deadline.checked_duration_since(std::time::Instant::now()) else { return Err("stats-roster-source-deadline-exhausted".to_owned()); };
    let notes = caduceus_http_timeout("POST", "/api/v1/network/lan-device-notes/read-the-free-text-notes-of-network-devices-from-the-state-file", remaining).await;
    if !notes.ok || notes.status == 0 { return Err(if notes.first_missing_signal.trim().is_empty() { "caduceus-network-notes-unavailable".to_owned() } else { notes.first_missing_signal }); }
    let Some(notes) = notes.body.get("notes").and_then(serde_json::Value::as_object) else { return Err("caduceus-network-notes-malformed".to_owned()); };
    let mut body = roster.body;
    if body.get("schema").and_then(serde_json::Value::as_str) == Some(CADUCEUS_STAFF_RECEIPT_SCHEMA) {
        if !caduceus_receipt_matches_path(&body, &roster.path) {
            return Err("caduceus-device-roster-malformed".to_owned());
        }
        if body.get("result").is_some_and(serde_json::Value::is_array) {
            body = body["result"].take();
        }
    }
    let payload = device_identity_payload(body);
    let rows = payload.as_array().cloned().or_else(|| payload.get("devices").or_else(|| payload.get("roster")).or_else(|| payload.get("data").and_then(|data| data.get("devices"))).and_then(serde_json::Value::as_array).cloned());
    let Some(rows) = rows else { return Err("caduceus-device-roster-malformed".to_owned()); };
    if rows.iter().any(|row| !row.is_object()) { return Err("caduceus-device-roster-malformed".to_owned()); }
    let entries = rows.into_iter().map(|mut row| {
        let note = row.get("mac").and_then(serde_json::Value::as_str).and_then(canonical_network_note_mac).and_then(|mac| notes.get(&mac)).cloned().unwrap_or(serde_json::Value::String(String::new()));
        if let Some(object) = row.as_object_mut() { object.insert("note".to_owned(), note); }
        row
    }).collect();
    Ok(StatsKeaLeases { status: "available".to_owned(), entries })
}



pub(super) fn stats_services() -> Vec<StatsService> {
    [
        ("Coronatio", "/health"),
        ("Caduceus", "/api/caduceus/status"),
        ("Harmonia", "/api/caduceus/update/status"),
        ("HomeServer", "/api/status/services"),
    ]
    .into_iter()
    .map(|(name, route)| StatsService {
        name: name.to_string(),
        status: if name == "Coronatio" { "running" } else { "readback" }.to_string(),
        details: if name == "Coronatio" {
            "same-process Rust crown health route is registered".to_string()
        } else {
            "status resolves through the named Coronatio/Caduceus route; privileged systemctl polling is a later Caduceus collector".to_string()
        },
        route: route.to_string(),
    })
    .collect()
}



pub(super) fn service_health_summary(services: &[StatsService]) -> String {
    let running = services.iter().filter(|service| service.status == "running").count();
    format!("{running}/{} same-process services running; remaining services use route readback", services.len())
}

pub(super) fn storage_posture_summary(storage: &[StatsDrive]) -> String {
    let max_percent = storage.iter().filter_map(|drive| drive.usage_percent).max();
    match max_percent {
        Some(percent) if percent >= 90 => format!("attention: storage peak {percent}%"),
        Some(percent) => format!("ok: storage peak {percent}%"),
        None => "storage usage unknown".to_string(),
    }
}



pub(crate) struct ShellPresentation {
    pub(crate) facts: IrisFacts,
    pub(crate) cartridges: Vec<ApplianceCartridge>,
    pub(crate) theme_catalog: Option<ThemeCatalogResponse>,
    tabs: Vec<CoronatioTabContract>,
}

impl ShellPresentation {
    async fn read(xenia_status: &XeniaStatusService) -> (Self, bool) {
        let (config, cartridges, status) = tokio::join!(
            load_homeserver_json_sync(),
            read_appliance_cartridges(),
            xenia_status.status(true),
        );
        let complete = config.is_ok() && cartridges.is_some() && status.is_object();
        // Reuse the presentation's public config read, without another upstream crossing.
        let theme_catalog = config.as_ref().ok()
            .and_then(|(source, value)| theme_catalog_response(source, value).ok());
        let config = config.map(|(_, value)| value).unwrap_or_default();
        let cartridges = cartridges.unwrap_or_default();
        let tabs = build_tab_contracts_from_inputs(&config, &status, &cartridges);
        let facts = iris::from_coronatio_contracts(&tabs, registry_starred(&config));
        (Self { facts, cartridges, theme_catalog, tabs }, complete)
    }

    pub(crate) fn render_tabbar(&self, session: Session, active: Option<&str>) -> String {
        render_plan_tabbar_from_inputs(&self.facts, &self.tabs, session, active)
    }
}

// Event invalidation for local changes; bound staleness for upstream/external changes.
const SHELL_PRESENTATION_TTL: Duration = Duration::from_secs(5);

#[derive(Default)]
struct ShellPresentationCache {
    generation: u64,
    held: Option<(Instant, Arc<ShellPresentation>)>,
}

fn shell_presentation_cache() -> &'static Mutex<ShellPresentationCache> {
    static CACHE: OnceLock<Mutex<ShellPresentationCache>> = OnceLock::new();
    CACHE.get_or_init(Mutex::default)
}

pub(crate) fn invalidate_shell_presentation() {
    let mut cache = shell_presentation_cache().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    cache.generation = cache.generation.wrapping_add(1);
    cache.held = None;
}

pub(crate) async fn shell_presentation(xenia_status: &XeniaStatusService) -> Arc<ShellPresentation> {
    loop {
        let generation = {
            let cache = shell_presentation_cache().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some((at, snapshot)) = &cache.held {
                if at.elapsed() < SHELL_PRESENTATION_TTL {
                    return Arc::clone(snapshot);
                }
            }
            cache.generation
        };
        let started = Instant::now();
        let (snapshot, complete) = ShellPresentation::read(xenia_status).await;
        let mut cache = shell_presentation_cache().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if cache.generation != generation {
            continue; // Never republish an in-flight read from before TabsChanged.
        }
        let snapshot = Arc::new(snapshot);
        if complete && cache.held.as_ref().is_none_or(|(at, _)| *at <= started) {
            cache.held = Some((started, Arc::clone(&snapshot)));
        }
        return snapshot;
    }
}

pub(crate) async fn render_plan_tabbar(xenia_status: &XeniaStatusService, session: Session) -> String {
    ShellPresentation::read(xenia_status).await.0.render_tabbar(session, None)
}

pub(crate) async fn render_plan_tabbar_fragment_with_active(xenia_status: &XeniaStatusService, session: Session, active: Option<&str>) -> String {
    ShellPresentation::read(xenia_status).await.0.render_tabbar(session, active)
}

pub(crate) async fn render_plan_tabbar_projection_from_facts(xenia_status: &XeniaStatusService, facts: &IrisFacts, session: Session, active: Option<&str>) -> String {
    let tabs = build_tab_contracts(&registry_config_value().await, &xenia_status.status(false).await).await;
    render_plan_tabbar_from_inputs(facts, &tabs, session, active)
}

fn render_plan_tabbar_from_inputs(facts: &IrisFacts, tabs: &[CoronatioTabContract], session: Session, active: Option<&str>) -> String {
    let plan = iris::plan(facts, session);
    let active_tab = active
        .map(normalize_tab_id)
        .filter(|tab| !tab.is_empty())
        .map(|tab| iris::landing_after_session_change(&plan, &plan, &tab))
        .unwrap_or_else(|| iris::initial_tab(&plan));
    let by_id: BTreeMap<_, _> = tabs.iter().map(|tab| (tab.id.as_str(), tab)).collect();
    plan.tabs
        .into_iter()
        .filter(|grant| grant.tab_id != "fallback")
        .map(|grant| {
            let tab = by_id.get(grant.tab_id.as_str()).copied();
            render_plan_tab_grant_with_admission_budget(&grant, tab, &active_tab)
        })
        .chain((session == Session::Admin).then(|| r#"<button type="button" class="tab add-tab-button" data-admin-only="true" data-add-tab-button title="Add tab" aria-label="Add tab"><span class="tab-name">+</span></button>"#.to_string()))
        .collect::<Vec<_>>()
        .join("")
}

pub(crate) async fn load_iris_facts_sync(xenia_status: &XeniaStatusService) -> IrisFacts {
    iris_facts_from_homeserver_value(xenia_status, &registry_config_value().await).await
}

pub(crate) async fn load_iris_facts_cached_status_sync(xenia_status: &XeniaStatusService) -> IrisFacts {
    // Preserve local presentation reads, but never refresh status on a stats pull.
    let value = registry_config_value().await;
    iris::from_coronatio_contracts(&build_tab_contracts(&value, &xenia_status.status(false).await).await, registry_starred(&value))
}

fn render_plan_tab_grant_with_admission_budget(
    grant: &TabGrant,
    tab: Option<&CoronatioTabContract>,
    active_tab: &str,
) -> String {
    let id = &grant.tab_id;
    let raw_title = tab.map(|tab| tab.display_name.as_str()).unwrap_or(id);
    let admission_timeout_ms = tab.and_then(|tab| tab.xenia_entry.as_ref()).map(|entry| {
        entry.get("fault_recovery")
            .and_then(|recovery| recovery.get("timeout_ms"))
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(5000)
            .max(100)
    });
    let title = html_escape(raw_title);
    let admission_attribute = admission_timeout_ms
        .map(|timeout_ms| format!(" data-admission-timeout-ms=\"{timeout_ms}\""))
        .unwrap_or_default();
    let visibility = match grant.state { RenderState::DimmedHidden => "hidden", _ => "visible" };
    let visible_bool = grant.state != RenderState::DimmedHidden;
    let verb = if visible_bool { "Hide" } else { "Show" };
    let visibility_button = if grant.eye {
        use maud::Render;
        use xenia_kit::{fragment::DataSeat, ux::VisibilityToggle};
        let label = format!("{verb} {raw_title} tab");
        let toggle = VisibilityToggle {
            visible: visible_bool,
            size: None,
            label: label.clone(),
            title: Some(label),
            tab_column: true,
            seats: vec![
                DataSeat::new("data-admin-only", Some("true".into())).expect("valid admin seat"),
                DataSeat::new("data-tab-visibility-toggle", Some(id.clone())).expect("valid tab visibility seat"),
            ],
            ..VisibilityToggle::default()
        }.render().into_string();
        format!(r##"<div class="tab-visibility-column">{toggle}</div>"##)
    } else {
        r##"<div class="tab-visibility-column" aria-hidden="true"></div>"##.to_string()
    };
    let star_button = if grant.star_eligible {
        let star_class = if grant.star { "fas" } else { "far" };
        let label = if grant.star { format!("{} tab is starred", title) } else { format!("Star {} tab", title) };
        format!(r##"<div class="tab-star-column"><button type="button" class="star-button {star_class} fa-star" data-tab-star="{id}" aria-pressed="{pressed}" aria-label="{label}" title="{label}"></button></div>"##, pressed = grant.star)
    } else {
        r##"<div class="tab-star-column" aria-hidden="true"></div>"##.to_string()
    };
    let active = grant.tab_id == active_tab;
    let active_class = if active { "active" } else { "" };
    format!(
        r##"<div class="tab {active_class}" role="tab" tabindex="0" aria-controls="pane-{id}" aria-selected="{selected}" data-pane="{id}" data-tab-id="{id}"{admission_attribute} data-visibility="{visibility}" hx-get="/admit/{id}" hx-target="[data-view-panel='{id}']" hx-swap="innerHTML" hx-trigger="{hx_trigger}">{visibility_button}<span class="tab-name">{title}</span>{star_button}</div>"##,
        selected = active,
        hx_trigger = "immortal-floor-admit",
    )
}
