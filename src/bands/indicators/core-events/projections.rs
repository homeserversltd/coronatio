use crate::bands::contracts::{PortalConfigResponse, PortalEntry};
use std::time::{SystemTime, UNIX_EPOCH};
use super::super::stats_cache::{
    caduceus_indicator_portals,
    caduceus_stats_history,
    CaduceusStatsReadback,
    completed_indicator_portals_peek,
    completed_stats_history_peek,
};
use super::collector::stats_signal;
use super::IndicatorTopicSample;

fn finite_nonnegative(value: &serde_json::Value) -> Option<f64> {
    value
        .as_f64()
        .filter(|watts| watts.is_finite() && *watts >= 0.0)
}

pub(super) fn null_power_averages() -> serde_json::Value {
    serde_json::json!({"5s":null,"30s":null,"60s":null})
}

fn stats_timestamp_seconds(value: &serde_json::Value) -> Option<i64> {
    value.as_i64().or_else(|| value.as_u64().and_then(|seconds| i64::try_from(seconds).ok()))
}

fn power_history_projection(
    current: Option<f64>,
    current_ts: Option<i64>,
    history: Option<CaduceusStatsReadback>,
) -> (Vec<f64>, Option<String>) {
    let (Some(current), Some(current_ts)) = (current, current_ts) else {
        return (Vec::new(), Some("caduceus-stats-power-timestamp-unavailable".to_owned()));
    };
    let Some(history) = history else {
        return (vec![current], Some("caduceus-stats-history-not-observed".to_owned()));
    };
    let mut samples = std::collections::BTreeMap::new();
    if !history.ok {
        samples.insert(current_ts, current);
        return (
            samples.values().copied().collect(),
            Some(if history.first_missing_signal.is_empty() { "caduceus-stats-history-unavailable".to_owned() } else { history.first_missing_signal }),
        );
    }
    let Some(raw) = history.body.pointer("/tiers/raw").and_then(serde_json::Value::as_array) else {
        samples.insert(current_ts, current);
        return (
            samples.values().copied().collect(),
            Some("caduceus-stats-history-raw-unavailable".to_owned()),
        );
    };
    let mut history_signal = None;
    for sample in raw {
        let Some(ts) = sample.get("ts").and_then(stats_timestamp_seconds) else {
            history_signal.get_or_insert_with(|| "caduceus-stats-history-timestamp-missing".to_owned());
            continue;
        };
        if ts > current_ts { continue; }
        let Some(watts) = sample.pointer("/power/watts").and_then(finite_nonnegative) else {
            history_signal.get_or_insert_with(|| "caduceus-stats-history-power-watts-unavailable".to_owned());
            continue;
        };
        samples.insert(ts, watts);
    }
    samples.insert(current_ts, current);
    let historical = samples.values().copied().collect::<Vec<_>>();
    (historical, history_signal)
}

pub(super) async fn project_power_guest(block: &serde_json::Map<String, serde_json::Value>) -> IndicatorTopicSample {
    project_power_guest_with_inputs(block, Some(caduceus_stats_history().await))
}

pub(super) fn project_power_guest_completed(block: &serde_json::Map<String, serde_json::Value>) -> IndicatorTopicSample {
    project_power_guest_with_inputs(block, completed_stats_history_peek())
}

fn project_power_guest_with_inputs(
    block: &serde_json::Map<String, serde_json::Value>,
    history_readback: Option<CaduceusStatsReadback>,
) -> IndicatorTopicSample {
    let current = block.get("watts").and_then(finite_nonnegative);
    let signal = stats_signal_from_object(block, "caduceus-stats-power-watts-unavailable");
    let timestamp = block.get("ts").cloned().unwrap_or(serde_json::Value::Null);
    let current_ts = block.get("ts").and_then(stats_timestamp_seconds);
    let sources = block.get("sources").cloned().unwrap_or_else(|| serde_json::json!([]));
    let (historical, history_signal) = if current.is_some() {
        power_history_projection(current, current_ts, history_readback)
    } else {
        (Vec::new(), None)
    };
    let mut first_missing = block.get("firstMissingSignal").cloned().unwrap_or(serde_json::Value::Null);
    if first_missing.as_str().is_none_or(|value| value.is_empty() || value == "none") {
        if let Some(signal) = history_signal.as_ref() { first_missing = serde_json::Value::String(signal.clone()); }
    }
    let averages = block.get("averages").filter(|value| value.is_object()).cloned().unwrap_or_else(null_power_averages);
    let calibrated_averages = block.get("calibratedAverages").filter(|value| value.is_object()).cloned().unwrap_or_else(null_power_averages);
    let calibration = block.get("calibration");
    IndicatorTopicSample {
        snapshot: serde_json::json!({
            "ok":current.is_some(),"success":current.is_some(),
            "status":current.map(|watts| format!("{watts:.2}")).unwrap_or_else(|| "unavailable".to_owned()),
            "current":current,"historical":historical,"averages":averages,
            "calibration":calibration.and_then(|value| value.get("factor")).cloned().unwrap_or(serde_json::Value::Null),
            "calibrationMinimum":calibration.and_then(|value| value.get("minimum")).cloned().unwrap_or(serde_json::Value::Null),
            "calibrationMaximum":calibration.and_then(|value| value.get("maximum")).cloned().unwrap_or(serde_json::Value::Null),
            "calibratedWatts":block.get("calibratedWatts").cloned().unwrap_or(serde_json::Value::Null),
            "calibratedAverages":calibrated_averages,
            "unit":"W","timestamp":timestamp,"watts":current,"sources":sources,"ts":timestamp,
            "firstMissingSignal":first_missing,
            "historyFirstMissingSignal":history_signal.map(serde_json::Value::String).unwrap_or(serde_json::Value::Null)
        }),
        indicator_state: None,
        unavailable_signal: current.is_none().then_some(signal),
    }
}

pub(super) fn project_tailscale_guest(block: &serde_json::Map<String, serde_json::Value>) -> IndicatorTopicSample {
    let raw_status = block.get("status").and_then(serde_json::Value::as_str);
    let interface = block.get("interface").and_then(serde_json::Value::as_bool);
    let valid = raw_status.is_some_and(|value| matches!(value, "connected" | "disconnected" | "needs-login" | "absent"))
        && interface.is_some();
    let signal = stats_signal_from_object(block, "caduceus-stats-tailscale-state-unavailable");
    let timestamp = block.get("ts").cloned().unwrap_or(serde_json::Value::Null);
    IndicatorTopicSample {
        snapshot: serde_json::json!({
            "ok":valid,"success":valid,
            "status":if valid { raw_status.unwrap_or("unavailable") } else { "unavailable" },
            "interface":if valid { interface.map(serde_json::Value::Bool).unwrap_or(serde_json::Value::Null) } else { serde_json::Value::Null },
            "timestamp":timestamp,"ts":timestamp,
            "firstMissingSignal":block.get("firstMissingSignal").cloned().unwrap_or(serde_json::Value::Null)
        }),
        indicator_state: None,
        unavailable_signal: (!valid).then_some(signal),
    }
}

pub(super) fn project_internet_guest(block: &serde_json::Map<String, serde_json::Value>) -> IndicatorTopicSample {
    let raw_status = block.get("status").and_then(serde_json::Value::as_str);
    let valid = raw_status.is_some_and(|value| matches!(value, "connected" | "disconnected"));
    let signal = stats_signal_from_object(block, "caduceus-stats-internet-state-unavailable");
    let timestamp = block.get("ts").cloned().unwrap_or(serde_json::Value::Null);
    IndicatorTopicSample {
        snapshot: serde_json::json!({
            "ok":valid,"success":valid,
            "status":if valid { raw_status.unwrap_or("unavailable") } else { "unavailable" },
            "timestamp":timestamp,"ts":timestamp,
            "firstMissingSignal":block.get("firstMissingSignal").cloned().unwrap_or(serde_json::Value::Null)
        }),
        indicator_state: None,
        unavailable_signal: (!valid).then_some(signal),
    }
}

pub(super) async fn project_services(
    block: &serde_json::Map<String, serde_json::Value>,
    guest: bool,
    admin_units: Option<&serde_json::Value>,
) -> IndicatorTopicSample {
    project_services_with_metadata(block, guest, admin_units, Some(caduceus_indicator_portals().await))
}

pub(super) fn project_services_completed(block: &serde_json::Map<String, serde_json::Value>) -> IndicatorTopicSample {
    project_services_with_metadata(block, true, None, completed_indicator_portals_peek())
}

fn project_services_with_metadata(
    block: &serde_json::Map<String, serde_json::Value>,
    guest: bool,
    admin_units: Option<&serde_json::Value>,
    metadata: Option<Result<PortalConfigResponse, String>>,
) -> IndicatorTopicSample {
    let rows = block.get("rows").and_then(serde_json::Value::as_array);
    let metadata_signal = match metadata.as_ref() {
        Some(Err(signal)) => Some(signal.clone()),
        None => Some("caduceus-indicator-portals-not-observed".to_owned()),
        Some(Ok(_)) => None,
    };
    let portals = metadata.as_ref().and_then(|result| result.as_ref().ok()).map(|config| config.portals.as_slice()).unwrap_or(&[]);
    let projected = project_service_rows(rows, portals, guest, admin_units);
    let raw_count = rows.map(Vec::len).unwrap_or(0);
    let hidden_count = if guest { raw_count.saturating_sub(projected.len()) } else { 0 };
    let all_hidden = guest && raw_count > 0 && projected.is_empty();
    let up = projected.iter().filter(|row| row.get("status").and_then(serde_json::Value::as_str) == Some("up")).count();
    let total = projected.len();
    let all_up = total > 0 && up == total;
    let all_down = total > 0 && projected.iter().all(|row| row.get("status").and_then(serde_json::Value::as_str) == Some("down"));
    let all_unknown = total == 0 || projected.iter().all(|row| row.get("status").and_then(serde_json::Value::as_str) == Some("unknown"));
    let status = if rows.is_none() || (guest && metadata_signal.is_some()) {
        "unavailable"
    } else if all_up { "up" } else if all_down { "down" } else if all_unknown { "unknown" } else { "partial" };
    let timestamp = block.get("ts").cloned().unwrap_or(serde_json::Value::Null);
    let mut first_missing = block.get("firstMissingSignal").and_then(serde_json::Value::as_str)
        .filter(|signal| !signal.is_empty() && *signal != "none").map(str::to_owned);
    if first_missing.is_none() { first_missing = metadata_signal.clone(); }
    let unavailable_signal = if rows.is_none() {
        Some(stats_signal_from_object(block, "caduceus-stats-services-rows-unavailable"))
    } else {
        metadata_signal
    };
    let counts = if guest && unavailable_signal.is_some() {
        serde_json::json!({"up":null,"total":null})
    } else {
        serde_json::json!({"up":up,"total":total})
    };
    IndicatorTopicSample {
        snapshot: serde_json::json!({
            "ok":unavailable_signal.is_none(),"success":unavailable_signal.is_none(),
            "status":status,"services":projected,"rows":projected,
            "counts":counts,"hiddenCount":hidden_count,"allHidden":all_hidden,"timestamp":timestamp,"ts":timestamp,
            "firstMissingSignal":first_missing
        }),
        indicator_state: None,
        unavailable_signal,
    }
}


fn project_service_rows(
    rows: Option<&Vec<serde_json::Value>>,
    portals: &[PortalEntry],
    guest: bool,
    admin_units: Option<&serde_json::Value>,
) -> Vec<serde_json::Value> {
    rows.into_iter()
        .flatten()
        .filter_map(|row| {
            let name = row.get("name").and_then(serde_json::Value::as_str)?;
            let metadata = portals.iter().find(|portal| portal.name == name);
            if guest && metadata.is_none_or(|portal| !portal.visible) {
                return None;
            }
            let status = row
                .get("status")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("unknown");
            let description = metadata
                .map(|portal| serde_json::Value::String(portal.description.clone()))
                .unwrap_or(serde_json::Value::Null);
            let link_metadata = metadata.filter(|portal| !portal.local_url.trim().is_empty());
            let mut projected = serde_json::Map::new();
            projected.insert("name".to_owned(), serde_json::Value::String(name.to_owned()));
            projected.insert("description".to_owned(), description);
            projected.insert("localURL".to_owned(), link_metadata.map(|portal| serde_json::Value::String(portal.local_url.trim().to_owned())).unwrap_or(serde_json::Value::Null));
            projected.insert("port".to_owned(), link_metadata.and_then(|portal| portal.port).map(serde_json::Value::from).unwrap_or(serde_json::Value::Null));
            projected.insert("type".to_owned(), link_metadata.map(|portal| serde_json::Value::String(portal.r#type.clone())).unwrap_or(serde_json::Value::Null));
            projected.insert("status".to_owned(), serde_json::Value::String(status.to_owned()));
            projected.insert(
                "firstMissingSignal".to_owned(),
                row.get("firstMissingSignal")
                    .cloned()
                    .unwrap_or(serde_json::Value::Null),
            );
            if !guest {
                let unit_names = row
                    .get("units")
                    .and_then(serde_json::Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(serde_json::Value::as_str)
                    .map(str::to_owned)
                    .collect::<Vec<_>>();
                let (enabled, enabled_signal) = service_row_enabled(&unit_names, admin_units);
                projected.insert("enabled".to_owned(), enabled.clone());
                projected.insert("isEnabled".to_owned(), enabled);
                projected.insert(
                    "enabledFirstMissingSignal".to_owned(),
                    enabled_signal.map(serde_json::Value::String).unwrap_or(serde_json::Value::Null),
                );
            }
            Some(serde_json::Value::Object(projected))
        })
        .collect()
}

fn service_row_enabled(
    unit_names: &[String],
    admin_units: Option<&serde_json::Value>,
) -> (serde_json::Value, Option<String>) {
    let units = admin_units.and_then(serde_json::Value::as_array);
    let mut enabled_count = 0usize;
    let mut known_count = 0usize;
    let mut saw_disabled = false;
    let mut first_missing = None;
    for unit_name in unit_names {
        let unit = units.and_then(|units| {
            units.iter().find(|entry| {
                entry.get("unit").and_then(serde_json::Value::as_str) == Some(unit_name.as_str())
            })
        });
        let enabled = unit
            .and_then(|entry| entry.get("enabled"))
            .and_then(serde_json::Value::as_bool);
        match enabled {
            Some(true) => {
                known_count += 1;
                enabled_count += 1;
            }
            Some(false) => {
                known_count += 1;
                saw_disabled = true;
            }
            None => {
                let signal = stats_signal(unit, "caduceus-stats-services-unit-enabled-state-unobserved");
                if first_missing.is_none() {
                    first_missing = Some(signal);
                }
            }
        }
    }
    let value = if saw_disabled {
        serde_json::Value::Bool(false)
    } else if !unit_names.is_empty() && known_count == unit_names.len() && enabled_count == unit_names.len() {
        serde_json::Value::Bool(true)
    } else {
        serde_json::Value::Null
    };
    (value, first_missing)
}

pub(super) fn project_vpn_guest(block: &serde_json::Map<String, serde_json::Value>) -> IndicatorTopicSample {
    let vpn = block.get("vpnStatus").and_then(serde_json::Value::as_str);
    let transmission = block.get("transmissionStatus").and_then(serde_json::Value::as_str);
    let valid = vpn.is_some_and(|value| matches!(value, "running" | "stopped"))
        && transmission.is_some_and(|value| matches!(value, "running" | "stopped"));
    let signal = stats_signal_from_object(block, "caduceus-stats-vpn-state-unavailable");
    let running = usize::from(vpn == Some("running")) + usize::from(transmission == Some("running"));
    let indicator_state = match running {
        2 => "ok",
        1 => "warn",
        _ => "error",
    };
    let mut sample = IndicatorTopicSample {
        snapshot: serde_json::json!({
            "ok":valid,"success":valid,"status":if valid { "available" } else { "unavailable" },
            "vpnStatus":vpn,
            "transmissionStatus":transmission,
            "timestamp":block.get("ts").cloned().unwrap_or(serde_json::Value::Null),
            "ts":block.get("ts").cloned().unwrap_or(serde_json::Value::Null),
            "firstMissingSignal":block.get("firstMissingSignal").cloned().unwrap_or(serde_json::Value::Null)
        }),
        indicator_state: Some(if valid { indicator_state } else { "unavailable" }),
        unavailable_signal: (!valid).then_some(signal),
    };
    // The VPN block is event-fed: ts records the read, not its freshness horizon.
    if valid && block.get("on").and_then(serde_json::Value::as_bool) == Some(true) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let fresh_until = block.get("freshUntil").and_then(serde_json::Value::as_u64);
        if fresh_until.is_none_or(|deadline| deadline < now) {
            sample.snapshot["firstMissingSignal"] = serde_json::json!("caduceus-stats-vpn-past-fresh-until");
            sample.snapshot["stale"] = serde_json::Value::Bool(true);
            sample.indicator_state = Some("warn");
        }
    }
    sample
}

fn stats_signal_from_object(
    block: &serde_json::Map<String, serde_json::Value>,
    fallback: &str,
) -> String {
    block
        .get("firstMissingSignal")
        .and_then(serde_json::Value::as_str)
        .filter(|signal| !signal.is_empty() && *signal != "none")
        .unwrap_or(fallback)
        .to_owned()
}

pub(super) fn merge_admin_indicator_fields(
    topic_id: &str,
    snapshot: &mut serde_json::Value,
    admin: &serde_json::Map<String, serde_json::Value>,
) {
    match topic_id {
        "tailscale.status" => {
            for field in ["ip", "tailnet", "loginUrl", "isEnabled", "enabledFirstMissingSignal"] {
                if let Some(value) = admin.get(field) {
                    snapshot[field] = value.clone();
                }
            }
        }
        "internet.status" => {
            if let Some(value) = admin.get("publicIp") {
                snapshot["publicIp"] = value.clone();
            }
            if let Some(value) = admin.get("ts") {
                snapshot["publicIpTimestamp"] = value.clone();
            }
        }
        "services.status" => {
            if let Some(value) = admin.get("units") {
                snapshot["units"] = value.clone();
            }
        }
        "vpn.status" => {
            for field in ["transmissionUnit", "enabled"] {
                if let Some(value) = admin.get(field) {
                    snapshot[field] = value.clone();
                }
            }
        }
        _ => {}
    }
}
