use std::sync::Arc;
use crate::bands::caduceus_access::AttendanceCacheService;
use axum::http::StatusCode;
use crate::bands::caduceus::{caduceus_http_with_attendance_and_document, CaduceusHttpReadback};
use crate::bands::iris::Session;
use crate::bands::router_readback::session_projection_from_headers;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use super::super::stats_cache::{
    CADUCEUS_STATS_ADMIN_PATH,
    caduceus_stats_sample,
    CaduceusStatsReadback,
    scoped_caduceus_admin_stats_sample,
    ScopedAdminStatsCache,
};
use super::projections::{
    merge_admin_indicator_fields, null_power_averages, project_internet_guest, project_power_guest,
    project_power_guest_completed, project_services, project_services_completed, project_tailscale_guest,
    project_vpn_guest,
};

#[derive(Clone)]
pub(super) struct CoreAdminContext {
    pub(super) attendance: crate::bands::caduceus_access::AttendanceProof,
    pub(super) document: String,
    pub(super) stats_cache: std::sync::Arc<ScopedAdminStatsCache>,
    pub(super) generation: u64,
}

#[derive(Clone)]
pub(super) struct CoreLiveProjection {
    pub(super) session: Session,
    pub(super) generation: u64,
    pub(super) admin: Option<CoreAdminContext>,
    pub(super) fallback_signal: Option<String>,
}

#[derive(Clone)]
pub(super) struct CorePulseBatch {
    pub(super) generation: u64,
    pub(super) current: CaduceusStatsReadback,
    pub(super) admin: Option<CaduceusStatsReadback>,
    pub(super) admin_signal: Option<String>,
    pub(super) fallback_signal: Option<String>,
}

#[derive(Clone)]
pub(crate) struct IndicatorTopicSample {
    pub(crate) snapshot: serde_json::Value,
    pub(crate) indicator_state: Option<&'static str>,
    pub(crate) unavailable_signal: Option<String>,
}

pub(super) async fn read_core_pulse_batch(live: &CoreLiveProjection) -> CorePulseBatch {
    let current = caduceus_stats_sample().await;
    let (admin, admin_signal) = if live.session == Session::Admin {
        match live.admin.as_ref() {
            Some(context) if context.generation == live.generation => {
                let readback = scoped_caduceus_admin_stats_sample(
                    &context.stats_cache,
                    caduceus_http_with_attendance_and_document(
                        "POST",
                        CADUCEUS_STATS_ADMIN_PATH,
                        Some(&context.attendance),
                        Some(&context.document),
                    ),
                ).await;
                let signal = (!readback.ok).then(|| readback.first_missing_signal.clone());
                (Some(readback), signal)
            }
            _ => (
                None,
                Some("caduceus-attendance-admin-scope-required".to_owned()),
            ),
        }
    } else {
        (None, None)
    };
    CorePulseBatch {
        generation: live.generation,
        current,
        admin,
        admin_signal,
        fallback_signal: live.fallback_signal.clone(),
    }
}

pub(super) async fn project_core_stats_topic(
    topic_id: &str,
    session: Session,
    batch: CorePulseBatch,
) -> IndicatorTopicSample {
    collect_stats_indicator_topic_from_readbacks(
        topic_id,
        session,
        batch.current,
        batch.admin,
        batch.admin_signal,
        batch.fallback_signal,
    ).await
}

pub(crate) async fn collect_indicator_topic_for_request(
    attendance_cache: &Arc<AttendanceCacheService>,
    topic_id: &str,
    headers: &axum::http::HeaderMap,
) -> (Session, IndicatorTopicSample) {
    let session = session_projection_from_headers(attendance_cache, headers).await;
    if session != Session::Admin {
        let sample = collect_stats_indicator_topic_from_readbacks(
            topic_id, Session::Guest, caduceus_stats_sample().await, None, None, None,
        ).await;
        return (Session::Guest, sample);
    }

    let Some(parent_document) = crate::bands::caduceus_access::document_incarnation_from_headers(headers)
    else {
        return (
            Session::Guest,
            unavailable_topic_sample(topic_id, "caduceus-attendance-document-required".to_owned()),
        );
    };
    let Some(parent) = crate::bands::caduceus_access::attendance_from_headers(headers) else {
        return (
            Session::Guest,
            unavailable_topic_sample(topic_id, "caduceus-attendance-required".to_owned()),
        );
    };
    let readback = read_scoped_admin_stats_once(&parent_document, parent).await;
    let current = caduceus_stats_sample().await;
    let admin_signal = (!readback.ok).then(|| readback.first_missing_signal.clone());
    let sample = collect_stats_indicator_topic_from_readbacks(
        topic_id, Session::Admin, current, Some(readback.into()), admin_signal, None,
    ).await;
    (Session::Admin, sample)
}

async fn read_scoped_admin_stats_once(
    parent_document: &str,
    parent: crate::bands::caduceus_access::AttendanceProof,
) -> CaduceusHttpReadback {
    let client = crate::bands::caduceus_access::CaduceusAccessClient::default();
    let call = client.attendance_validate(&parent, parent_document).await;
    if !call.receipt.ok {
        return failed_stats_readback(&call.receipt.code);
    }
    caduceus_http_with_attendance_and_document(
        "POST",
        CADUCEUS_STATS_ADMIN_PATH,
        Some(&parent),
        Some(parent_document),
    ).await
}

pub(crate) async fn read_scoped_admin_stats_sample(
    parent_document: &str,
    parent: crate::bands::caduceus_access::AttendanceProof,
) -> CaduceusStatsReadback {
    read_scoped_admin_stats_once(parent_document, parent).await.into()
}

fn failed_stats_readback(signal: &str) -> CaduceusHttpReadback {
    CaduceusHttpReadback {
        ok: false,
        status: StatusCode::SERVICE_UNAVAILABLE.as_u16(),
        path: CADUCEUS_STATS_ADMIN_PATH.to_owned(),
        body: serde_json::json!({"ok":false,"firstMissingSignal":signal}),
        first_missing_signal: signal.to_owned(),
    }
}

pub(super) async fn collect_stats_indicator_topic_from_readbacks(
    topic_id: &str,
    session: Session,
    current: CaduceusStatsReadback,
    admin_readback: Option<CaduceusStatsReadback>,
    admin_signal: Option<String>,
    fallback_signal: Option<String>,
) -> IndicatorTopicSample {
    let Some(block_name) = topic_block_name(topic_id) else {
        return unavailable_topic_sample(topic_id, format!("unknown topic: {topic_id}"));
    };
    if !current.ok {
        let mut sample = unavailable_topic_sample(topic_id, current.first_missing_signal);
        if let Some(signal) = admin_signal.or(fallback_signal) {
            sample.unavailable_signal = Some(signal);
        }
        return sample;
    }
    let Some(block) = current.body.get(block_name).and_then(serde_json::Value::as_object)
    else {
        let signal = stats_signal(current.body.get(block_name), "caduceus-stats-block-missing");
        return unavailable_topic_sample(topic_id, signal);
    };
    // VPN and gateway internet are kernel-event-fed; ts is not a freshness horizon.
    if !matches!(block_name, "vpn" | "internet") {
        if let Some(signal) = stale_block_signal(block, stats_block_stale_after(block_name), block_name) {
            return unavailable_topic_sample(topic_id, signal);
        }
    }
    let mut sample = match topic_id {
        "power.status" => project_power_guest(block).await,
        "tailscale.status" => project_tailscale_guest(block),
        "internet.status" => project_internet_guest(block),
        "services.status" => project_services(block, true, None).await,
        "vpn.status" => project_vpn_guest(block),
        _ => unavailable_topic_sample(topic_id, format!("unknown topic: {topic_id}")),
    };
    if session != Session::Admin {
        if let Some(signal) = fallback_signal {
            sample = mark_admin_degraded(sample, signal);
        }
        return sample;
    }
    if topic_id == "power.status" {
        // Power carries no admin fields; it never waits on the admin read.
        return sample;
    }

    let Some(admin_readback) = admin_readback.filter(|readback| readback.ok) else {
        let signal = admin_signal
            .or(fallback_signal)
            .unwrap_or_else(|| "caduceus-attendance-admin-read-unavailable".to_owned());
        return mark_admin_degraded(sample, signal);
    };
    let Some(admin_block) = admin_readback
        .body
        .get(block_name)
        .and_then(serde_json::Value::as_object)
    else {
        let signal = admin_signal.unwrap_or_else(|| {
            stats_signal(
                admin_readback.body.get(block_name),
                "caduceus-stats-admin-block-missing",
            )
        });
        return mark_admin_degraded(sample, signal);
    };
    if let Some(signal) = stale_block_signal(
        admin_block,
        stats_admin_block_stale_after(block_name),
        block_name,
    ) {
        return mark_admin_degraded(sample, signal);
    }
    if topic_id == "services.status" {
        sample = project_services(block, false, admin_block.get("units")).await;
    }
    merge_admin_indicator_fields(topic_id, &mut sample.snapshot, admin_block);
    sample
}

/// A refused or missing admin read keeps the guest snapshot live and names why admin fields are absent.
fn mark_admin_degraded(mut sample: IndicatorTopicSample, signal: String) -> IndicatorTopicSample {
    if let Some(snapshot) = sample.snapshot.as_object_mut() {
        snapshot.insert("adminFirstMissingSignal".to_owned(), serde_json::Value::String(signal));
    }
    sample
}

fn topic_block_name(topic_id: &str) -> Option<&'static str> {
    match topic_id {
        "power.status" => Some("power"),
        "tailscale.status" => Some("tailscale"),
        "internet.status" => Some("internet"),
        "services.status" => Some("services"),
        "vpn.status" => Some("vpn"),
        _ => None,
    }
}

pub(crate) fn completed_current_indicator_projections(current: CaduceusStatsReadback) -> serde_json::Value {
    let source_stale = current.stale || !current.ok;
    let source_signal = if current.first_missing_signal.is_empty() { "caduceus-stats-current-not-fresh".to_owned() } else { current.first_missing_signal.clone() };
    let has_body = current.body.as_object().is_some_and(|object| !object.is_empty());
    let mut topics = serde_json::Map::new();
    for topic_id in ["power.status", "tailscale.status", "internet.status", "services.status", "vpn.status"] {
        let Some(block_name) = topic_block_name(topic_id) else { continue; };
        let sample = if !has_body {
            unavailable_topic_sample(topic_id, source_signal.clone())
        } else if let Some(block) = current.body.get(block_name).and_then(serde_json::Value::as_object) {
            if block_name == "vpn" {
                project_vpn_guest(block)
            } else if block_name == "internet" {
                project_internet_guest(block)
            } else if let Some(signal) = stale_block_signal(block, stats_block_stale_after(block_name), block_name) {
                unavailable_topic_sample(topic_id, signal)
            } else {
                match topic_id {
                    "power.status" => project_power_guest_completed(block),
                    "tailscale.status" => project_tailscale_guest(block),
                    "internet.status" => project_internet_guest(block),
                    "services.status" => project_services_completed(block),
                    _ => unavailable_topic_sample(topic_id, "unknown topic".to_owned()),
                }
            }
        } else {
            unavailable_topic_sample(topic_id, stats_signal(current.body.get(block_name), "caduceus-stats-block-missing"))
        };
        let mut snapshot = sample.snapshot;
        if let Some(object) = snapshot.as_object_mut() {
            object.insert("sampleAgeMs".to_owned(), current.age.map(|age| serde_json::json!(age.as_millis().min(u64::MAX as u128) as u64)).unwrap_or(serde_json::Value::Null));
            if topic_id != "vpn.status" || !object.contains_key("stale") {
                object.insert("stale".to_owned(), serde_json::Value::Bool(source_stale || sample.unavailable_signal.is_some()));
            }
            if topic_id == "vpn.status" {
                if let Some(state) = sample.indicator_state {
                    object.insert("indicatorState".to_owned(), serde_json::Value::String(state.to_owned()));
                }
            }
            if source_stale && object.get("firstMissingSignal").and_then(serde_json::Value::as_str).is_none_or(|signal| signal.is_empty() || signal == "none") {
                object.insert("firstMissingSignal".to_owned(), serde_json::Value::String(source_signal.clone()));
            }
        }
        topics.insert(topic_id.to_owned(), snapshot);
    }
    serde_json::json!({
        "sampleId":current.sample_id,
        "generation":current.generation,
        "sampledAt":current.sampled_at_unix_ms,
        "sampleAgeMs":current.age.map(|age| age.as_millis().min(u64::MAX as u128) as u64),
        "stale":source_stale,
        "firstMissingSignal":if source_stale { Some(source_signal) } else { None },
        "topics":topics
    })
}

fn stats_block_stale_after(block: &str) -> Duration {
    match block {
        "tailscale" | "services" => Duration::from_secs(15),
        "internet" => Duration::from_secs(21),
        "power" => Duration::from_secs(10),
        _ => Duration::from_secs(15),
    }
}

fn stats_admin_block_stale_after(block: &str) -> Duration {
    match block {
        "internet" => Duration::from_secs(24 * 60 * 60 + 300),
        "power" => Duration::from_secs(10),
        _ => Duration::from_secs(15),
    }
}

pub(super) fn stats_signal(block: Option<&serde_json::Value>, fallback: &str) -> String {
    block
        .and_then(|value| value.get("firstMissingSignal"))
        .and_then(serde_json::Value::as_str)
        .filter(|signal| !signal.is_empty() && *signal != "none")
        .unwrap_or(fallback)
        .to_owned()
}

fn stale_block_signal(
    block: &serde_json::Map<String, serde_json::Value>,
    stale_after: Duration,
    name: &str,
) -> Option<String> {
    let ts = block
        .get("ts")
        .and_then(|value| value.as_i64().or_else(|| value.as_u64().and_then(|v| i64::try_from(v).ok())));
    let Some(ts) = ts else {
        return Some(stats_signal(
            Some(&serde_json::Value::Object(block.clone())),
            "caduceus-stats-block-timestamp-missing",
        ));
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    let block_value = serde_json::Value::Object(block.clone());
    if ts <= 0 {
        Some(stats_signal(
            Some(&block_value),
            "caduceus-stats-block-timestamp-missing",
        ))
    } else if ts > now.saturating_add(1) {
        Some(stats_signal(
            Some(&block_value),
            "caduceus-stats-block-timestamp-invalid",
        ))
    } else if now.saturating_sub(ts) > stale_after.as_secs() as i64 {
        Some(stats_signal(
            Some(&block_value),
            &format!("caduceus-stats-{name}-stale"),
        ))
    } else {
        None
    }
}

pub(super) fn unavailable_topic_sample(topic_id: &str, signal: String) -> IndicatorTopicSample {
    let snapshot = match topic_id {
        "power.status" => {
            serde_json::json!({
                "ok":false,"success":false,"status":"unavailable",
                "current":null,"historical":[],"averages":{"5s":null,"30s":null,"60s":null},
                "calibration":null,"calibrationMinimum":null,"calibrationMaximum":null,
                "calibratedWatts":null,"calibratedAverages":null_power_averages(),
                "unit":"W","timestamp":null,"watts":null,"sources":[],"ts":null,
                "firstMissingSignal":signal
            })
        }
        "tailscale.status" => serde_json::json!({
            "ok":false,"success":false,"status":"unavailable","interface":null,
            "timestamp":null,"ts":null,"firstMissingSignal":signal
        }),
        "internet.status" => serde_json::json!({
            "ok":false,"success":false,"status":"unavailable",
            "timestamp":null,"ts":null,"firstMissingSignal":signal
        }),
        "services.status" => serde_json::json!({
            "ok":false,"success":false,"status":"unavailable","services":[],"rows":[],
            "counts":{"up":0,"total":0},"timestamp":null,"ts":null,
            "firstMissingSignal":signal
        }),
        "vpn.status" => serde_json::json!({
            "ok":false,"success":false,"status":"unavailable",
            "vpnStatus":null,"transmissionStatus":null,"timestamp":null,"ts":null,
            "firstMissingSignal":signal
        }),
        _ => serde_json::json!({"firstMissingSignal":signal}),
    };
    IndicatorTopicSample {
        snapshot,
        indicator_state: (topic_id == "vpn.status").then_some("unavailable"),
        unavailable_signal: Some(signal),
    }
}
