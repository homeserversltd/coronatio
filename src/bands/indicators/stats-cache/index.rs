use crate::bands::caduceus::{caduceus_http, caduceus_http_json, CaduceusHttpReadback};
use crate::bands::contracts::PortalConfigResponse;
use crate::bands::full_rust_routes::read_portals_config;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use std::future::Future;
const CADUCEUS_STATS_PATH: &str = "/api/v1/appliance/appliance-stats-sampler/read-the-latest-appliance-stats-sample-with-model-lanes-and-last-update-check";
pub(super) const CADUCEUS_STATS_ADMIN_PATH: &str = "/api/v1/appliance/appliance-stats-sampler/read-the-attended-appliance-stats-admin-sample";
const CADUCEUS_STATS_HISTORY_PATH: &str = "/api/v1/appliance/appliance-stats-sampler/list-the-appliance-stats-history-samples-by-tier-and-time-window";
const STATS_SAMPLE_TTL: Duration = Duration::from_secs(1);
const STATS_HISTORY_TTL: Duration = Duration::from_secs(5);
const HOUSEHOLD_METADATA_TTL: Duration = Duration::from_secs(30);

#[derive(Clone)]
pub(crate) struct CaduceusStatsReadback {
    pub(crate) ok: bool,
    pub(crate) status: u16,
    pub(crate) body: serde_json::Value,
    pub(crate) first_missing_signal: String,
    pub(crate) sampled_at: Option<Instant>,
    pub(crate) sampled_at_unix_ms: Option<u64>,
    pub(crate) sample_id: Option<String>,
    pub(crate) generation: u64,
    pub(crate) stale: bool,
    pub(crate) age: Option<Duration>,
}

impl From<CaduceusHttpReadback> for CaduceusStatsReadback {
    fn from(readback: CaduceusHttpReadback) -> Self {
        Self {
            ok: readback.ok,
            status: readback.status,
            body: readback.body,
            first_missing_signal: readback.first_missing_signal,
            sampled_at: None,
            sampled_at_unix_ms: None,
            sample_id: None,
            generation: 0,
            stale: false,
            age: None,
        }
    }
}

#[derive(Default)]
struct StatsReadCacheCell {
    value: Option<(Instant, CaduceusStatsReadback)>,
    last_good: Option<CaduceusStatsReadback>,
    generation: u64,
}

#[derive(Default)]
struct StatsReadCache {
    current: StatsReadCacheCell,
    history: StatsReadCacheCell,
}

#[derive(Clone, Copy)]
enum StatsReadCacheKind {
    Current,
    History,
}

fn stats_read_cache() -> &'static Mutex<StatsReadCache> {
    static CACHE: OnceLock<Mutex<StatsReadCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(StatsReadCache::default()))
}

fn stats_cache_cell(cache: &mut StatsReadCache, kind: StatsReadCacheKind) -> &mut StatsReadCacheCell {
    match kind {
        StatsReadCacheKind::Current => &mut cache.current,
        StatsReadCacheKind::History => &mut cache.history,
    }
}

fn stats_cache_cell_ref(cache: &StatsReadCache, kind: StatsReadCacheKind) -> &StatsReadCacheCell {
    match kind {
        StatsReadCacheKind::Current => &cache.current,
        StatsReadCacheKind::History => &cache.history,
    }
}

fn stats_cache_source(kind: StatsReadCacheKind) -> &'static str {
    match kind {
        StatsReadCacheKind::Current => "stats.current",
        StatsReadCacheKind::History => "stats.history",
    }
}

fn stats_cache_unix_millis() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis().min(u64::MAX as u128) as u64
}

fn failed_stats_observation(_kind: StatsReadCacheKind, signal: &str, _generation: u64, last_good: Option<&CaduceusStatsReadback>) -> CaduceusStatsReadback {
    if let Some(last_good) = last_good {
        let mut stale = last_good.clone();
        stale.ok = false;
        stale.stale = true;
        stale.first_missing_signal = signal.to_owned();
        stale.age = stale.sampled_at.map(|at| at.elapsed());
        stale
    } else {
        CaduceusStatsReadback {
            ok: false,
            status: 503,
            body: serde_json::json!({"ok":false,"firstMissingSignal":signal}),
            first_missing_signal: signal.to_owned(),
            sampled_at: None,
            sampled_at_unix_ms: None,
            sample_id: None,
            generation: 0,
            stale: true,
            age: None,
        }
    }
}

async fn cached_caduceus_readback(
    kind: StatsReadCacheKind,
    ttl: Duration,
    fetch: impl Future<Output = CaduceusHttpReadback>,
) -> CaduceusStatsReadback {
    static CURRENT: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    static HISTORY: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let gate = match kind { StatsReadCacheKind::Current => &CURRENT, StatsReadCacheKind::History => &HISTORY };
    let lock = stats_read_cache();
    let Ok(_fetch) = tokio::time::timeout(Duration::from_secs(4), gate.lock()).await else {
        let cache = lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let cell = stats_cache_cell_ref(&cache, kind);
        let result = failed_stats_observation(kind, "stats-cache-wait-timeout", cell.generation, cell.last_good.as_ref());
        drop(cache);
        crate::bands::load_trace::record_cache_state(stats_cache_source(kind), "timeout", result.sample_id.clone(), result.age);
        return result;
    };
    let generation = {
        let mut cache = lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let cell = stats_cache_cell(&mut cache, kind);
        if let Some((observed_at, value)) = cell.value.as_ref() {
            if observed_at.elapsed() < ttl {
                let mut result = value.clone();
                result.age = result.sampled_at.map(|at| at.elapsed());
                let state = if result.stale { "stale" } else { "hit" };
                let sample_id = result.sample_id.clone();
                let age = result.age;
                drop(cache);
                crate::bands::load_trace::record_cache_state(stats_cache_source(kind), state, sample_id, age);
                return result;
            }
        }
        cell.generation
    };
    let fetched = CaduceusStatsReadback::from(fetch.await);
    let observed_at = Instant::now();
    let mut cache = lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let cell = stats_cache_cell(&mut cache, kind);
    let mut result = fetched;
    if cell.generation == generation {
        let completed_generation = generation.wrapping_add(1);
        if result.ok {
            result.generation = completed_generation;
            result.sampled_at = Some(observed_at);
            result.sampled_at_unix_ms = Some(stats_cache_unix_millis());
            result.sample_id = Some(format!("{}-{completed_generation}", stats_cache_source(kind)));
            result.age = Some(Duration::ZERO);
            result.stale = false;
            cell.last_good = Some(result.clone());
        } else {
            result.stale = true;
            result.sample_id = None;
            result.sampled_at = None;
            result.sampled_at_unix_ms = None;
            result.age = None;
            result.generation = 0;
            if let Some(last_good) = cell.last_good.as_ref() {
                let mut stale = last_good.clone();
                stale.ok = false;
                stale.status = result.status;
                stale.first_missing_signal = result.first_missing_signal.clone();
                stale.stale = true;
                stale.age = stale.sampled_at.map(|at| at.elapsed());
                result = stale;
            }
        }
        cell.value = Some((observed_at, result.clone()));
        cell.generation = completed_generation;
    }
    drop(cache);
    let state = if result.stale { "stale" } else { "miss" };
    crate::bands::load_trace::record_cache_state(stats_cache_source(kind), state, result.sample_id.clone(), result.age);
    result
}

pub(crate) fn peek_caduceus_stats_sample() -> Option<CaduceusStatsReadback> {
    peek_stats_readback(StatsReadCacheKind::Current)
}

pub(crate) fn peek_caduceus_stats_history() -> Option<CaduceusStatsReadback> {
    peek_stats_readback(StatsReadCacheKind::History)
}

fn peek_stats_readback(kind: StatsReadCacheKind) -> Option<CaduceusStatsReadback> {
    let lock = stats_read_cache();
    let cache = lock.try_lock().ok()?;
    let mut value = stats_cache_cell_ref(&cache, kind).value.as_ref()?.1.clone();
    value.age = value.sampled_at.map(|at| at.elapsed());
    Some(value)
}

fn invalidate_stats_cache_cell(kind: StatsReadCacheKind) {
    let lock = stats_read_cache();
    let mut cache = lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let cell = stats_cache_cell(&mut cache, kind);
    cell.value = None;
    cell.generation = cell.generation.wrapping_add(1);
}

pub(crate) fn invalidate_caduceus_stats_sample() {
    invalidate_stats_cache_cell(StatsReadCacheKind::Current);
}

pub(crate) async fn caduceus_stats_sample() -> CaduceusStatsReadback {
    cached_caduceus_readback(StatsReadCacheKind::Current, STATS_SAMPLE_TTL, caduceus_http("POST", CADUCEUS_STATS_PATH)).await
}

#[derive(Default)]
pub(crate) struct ScopedAdminStatsCache {
    pub(super) state: Mutex<ScopedAdminStatsCacheState>,
    fetch: tokio::sync::Mutex<()>,
}

#[derive(Default)]
pub(super) struct ScopedAdminStatsCacheState {
    pub(super) value: Option<(Instant, CaduceusStatsReadback)>,
    last_good: Option<CaduceusStatsReadback>,
    generation: u64,
}

pub(crate) async fn scoped_caduceus_admin_stats_sample(
    cache: &ScopedAdminStatsCache,
    fetch: impl Future<Output = CaduceusHttpReadback>,
) -> CaduceusStatsReadback {
    let Ok(_fetch) = tokio::time::timeout(Duration::from_secs(4), cache.fetch.lock()).await else {
        let state = cache.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let result = failed_scoped_admin_observation(&state, "stats-admin-cache-wait-timeout");
        drop(state);
        crate::bands::load_trace::record_cache_state("stats.admin", "timeout", result.sample_id.clone(), result.age);
        return result;
    };
    let generation = {
        let state = cache.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((observed_at, value)) = state.value.as_ref() {
            if observed_at.elapsed() < STATS_SAMPLE_TTL {
                let mut result = value.clone();
                result.age = result.sampled_at.map(|at| at.elapsed());
                let sample_id = result.sample_id.clone();
                let age = result.age;
                let status = if result.stale { "stale" } else { "hit" };
                drop(state);
                crate::bands::load_trace::record_cache_state("stats.admin", status, sample_id, age);
                return result;
            }
        }
        state.generation
    };
    let fetched: CaduceusStatsReadback = fetch.await.into();
    let now = Instant::now();
    let mut state = cache.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut result = fetched;
    if state.generation == generation {
        let next_generation = generation.wrapping_add(1);
        if result.ok {
            result.generation = next_generation;
            result.sampled_at = Some(now);
            result.sampled_at_unix_ms = Some(stats_cache_unix_millis());
            result.sample_id = Some(format!("stats.admin-{next_generation}"));
            result.age = Some(Duration::ZERO);
            result.stale = false;
            state.last_good = Some(result.clone());
        } else {
            result.stale = true;
            result.sample_id = None;
            result.sampled_at = None;
            result.sampled_at_unix_ms = None;
            result.age = None;
            result.generation = 0;
            if let Some(last_good) = state.last_good.as_ref() {
                let mut stale = last_good.clone();
                stale.ok = false;
                stale.status = result.status;
                stale.first_missing_signal = result.first_missing_signal.clone();
                stale.stale = true;
                stale.age = stale.sampled_at.map(|at| at.elapsed());
                result = stale;
            }
        }
        state.value = Some((now, result.clone()));
        state.generation = next_generation;
    }
    let status = if result.stale { "stale" } else { "miss" };
    let sample_id = result.sample_id.clone();
    let age = result.age;
    drop(state);
    crate::bands::load_trace::record_cache_state("stats.admin", status, sample_id, age);
    result
}

fn failed_scoped_admin_observation(state: &ScopedAdminStatsCacheState, signal: &str) -> CaduceusStatsReadback {
    if let Some(last_good) = state.last_good.as_ref() {
        let mut stale = last_good.clone();
        stale.ok = false;
        stale.stale = true;
        stale.first_missing_signal = signal.to_owned();
        stale.age = stale.sampled_at.map(|at| at.elapsed());
        stale
    } else {
        CaduceusStatsReadback {
            ok: false,
            status: 503,
            body: serde_json::json!({"ok":false,"firstMissingSignal":signal}),
            first_missing_signal: signal.to_owned(),
            sampled_at: None,
            sampled_at_unix_ms: None,
            sample_id: None,
            generation: 0,
            stale: true,
            age: None,
        }
    }
}

pub(crate) fn completed_stats_history_peek() -> Option<CaduceusStatsReadback> {
    let lock = stats_read_cache();
    let cache = lock.try_lock().ok()?;
    stats_cache_cell_ref(&cache, StatsReadCacheKind::History).value.as_ref().map(|(_, result)| result.clone())
}

pub(crate) async fn caduceus_stats_history() -> CaduceusStatsReadback {
    cached_caduceus_readback(StatsReadCacheKind::History, STATS_HISTORY_TTL, caduceus_http_json("POST", CADUCEUS_STATS_HISTORY_PATH, serde_json::json!({"limit": 60}), None)).await
}

pub(crate) async fn caduceus_stats_value() -> serde_json::Value {
    caduceus_stats_sample().await.body
}

static PORTAL_METADATA_CACHE: OnceLock<Mutex<Option<(Instant, Result<PortalConfigResponse, String>)>>> = OnceLock::new();

pub(crate) async fn caduceus_indicator_portals() -> Result<PortalConfigResponse, String> {
    let cache = PORTAL_METADATA_CACHE.get_or_init(|| Mutex::new(None));
    if let Some((loaded_at, result)) = cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).as_ref() {
        if loaded_at.elapsed() < HOUSEHOLD_METADATA_TTL {
            return result.clone();
        }
    }
    let started = Instant::now();
    let result = read_portals_config().await;
    let completed = Instant::now();
    let mut slot = cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if slot.as_ref().is_none_or(|(loaded_at, _)| *loaded_at <= started) {
        *slot = Some((completed, result.clone()));
    }
    result
}

pub(crate) fn completed_indicator_portals_peek() -> Option<Result<PortalConfigResponse, String>> {
    let cache = PORTAL_METADATA_CACHE.get_or_init(|| Mutex::new(None));
    let slot = cache.try_lock().ok()?;
    slot.as_ref().map(|(_, result)| result.clone())
}

// Existing callers may invalidate household configuration, but the indicator no
// longer keeps a power-calibration copy of it.
pub(crate) fn invalidate_indicator_household_config() {}

pub(crate) fn invalidate_indicator_portal_metadata() {
    let cache = PORTAL_METADATA_CACHE.get_or_init(|| Mutex::new(None));
    *cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
}

pub(crate) fn invalidate_indicator_metadata() {
    invalidate_indicator_household_config();
    invalidate_indicator_portal_metadata();
}
