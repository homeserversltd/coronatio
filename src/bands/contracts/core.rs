use crate::bands::crown_law::default_element_grant_from_facts;
use crate::bands::iris::{IrisFacts, RenderState, Session};
use serde::{Deserialize, Serialize};
use super::registry::{
    DebounceLaw, PersistedFieldLaw, PersistedStoreLaw, StaleStateLaw, StateOwnershipLaw,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BoundaryReadback {
    pub(crate) schema: String,
    pub(crate) api_unknown_path_policy: String,
    pub(crate) static_shell_policy: String,
    pub(crate) cartridge_static_policy: String,
    pub(crate) cors_source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct InternetStatusSnapshot {
    schema: String,
    ok: bool,
    success: bool,
    status: String,
    timestamp: f64,
    authority: String,
    hosts: Vec<String>,
    timeout_seconds: u64,
    first_missing_signal: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct InternetStatusGuestProjection {
    schema: String,
    ok: bool,
    success: bool,
    status: String,
    timestamp: f64,
    first_missing_signal: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct InternetStatusAdminProjection {
    schema: String,
    ok: bool,
    success: bool,
    status: String,
    timestamp: f64,
    authority: String,
    hosts: Vec<String>,
    timeout_seconds: u64,
    first_missing_signal: String,
}

fn project_internet_status_guest(raw: &InternetStatusSnapshot) -> InternetStatusGuestProjection {
    InternetStatusGuestProjection {
        schema: raw.schema.clone(),
        ok: raw.ok,
        success: raw.success,
        status: raw.status.clone(),
        timestamp: raw.timestamp,
        first_missing_signal: raw.first_missing_signal.clone(),
    }
}

fn project_internet_status_admin(raw: &InternetStatusSnapshot) -> InternetStatusAdminProjection {
    InternetStatusAdminProjection {
        schema: raw.schema.clone(),
        ok: raw.ok,
        success: raw.success,
        status: raw.status.clone(),
        timestamp: raw.timestamp,
        authority: raw.authority.clone(),
        hosts: raw.hosts.clone(),
        timeout_seconds: raw.timeout_seconds,
        first_missing_signal: raw.first_missing_signal.clone(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsSnapshot {
    pub(crate) schema: String,
    pub(crate) pane_id: String,
    pub(crate) product: String,
    pub(crate) sampled_at: u64,
    pub(crate) doctrine: StatsViewportDoctrine,
    pub(crate) transport: StatsTransport,
    pub(crate) resources: StatsResources,
    pub(crate) storage: Vec<StatsDrive>,
    pub(crate) network: StatsNetwork,
    pub(crate) io: StatsIo,
    pub(crate) leases: Vec<StatsKeaLease>,
    pub(crate) kea_leases: StatsKeaLeases,
    pub(crate) processes: Vec<StatsProcess>,
    pub(crate) services: Vec<StatsService>,
    pub(crate) telemetry: StatsTelemetry,
    pub(crate) next_routes: StatsNextRoutes,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SystemStatsGuestProjection {
    schema: String,
    topic: String,
    sampled_at: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    resources: Option<StatsResources>,
    #[serde(skip_serializing_if = "Option::is_none")]
    storage: Option<Vec<StatsDrive>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    network: Option<StatsNetwork>,
    #[serde(skip_serializing_if = "Option::is_none")]
    io: Option<StatsIo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    processes: Option<Vec<StatsProcess>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    telemetry: Option<StatsTelemetry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    kea_leases: Option<StatsKeaLeases>,
    next_routes: StatsNextRoutes,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsKeaLeases {
    pub(crate) status: String,
    pub(crate) entries: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SystemStatsAdminProjection {
    schema: String,
    topic: String,
    sampled_at: u64,
    pane_id: String,
    product: String,
    doctrine: StatsViewportDoctrine,
    transport: StatsTransport,
    resources: StatsResources,
    storage: Vec<StatsDrive>,
    network: StatsNetwork,
    io: StatsIo,
    leases: Vec<StatsKeaLease>,
    kea_leases: StatsKeaLeases,
    processes: Vec<StatsProcess>,
    services: Vec<StatsService>,
    telemetry: StatsTelemetry,
    next_routes: StatsNextRoutes,
}

pub(crate) fn project_system_stats_guest(raw: &StatsSnapshot, facts: &IrisFacts) -> SystemStatsGuestProjection {
    let cpu_visible = stats_element_visible(facts, "cpu-chart");
    let network_visible = stats_element_visible(facts, "network-chart");
    let io_visible = stats_element_visible(facts, "io-section");
    let memory_visible = stats_element_visible(facts, "memory-usage");
    let storage_visible = stats_element_visible(facts, "disk-usage");
    let roster_visible = stats_element_visible(facts, "kea-leases");
    let processes_visible = stats_element_visible(facts, "process-usage");
    SystemStatsGuestProjection {
        schema: raw.schema.clone(),
        topic: "system.stats".to_string(),
        sampled_at: raw.sampled_at,
        resources: (cpu_visible || memory_visible).then(|| raw.resources.clone()),
        storage: storage_visible.then(|| raw.storage.clone()),
        network: network_visible.then(|| raw.network.clone()),
        io: io_visible.then(|| raw.io.clone()),
        processes: processes_visible.then(|| raw.processes.clone()),
        telemetry: (cpu_visible || network_visible || io_visible || memory_visible || storage_visible || roster_visible || processes_visible).then(|| {
            let mut telemetry = raw.telemetry.clone();
            if !(cpu_visible || storage_visible) {
                telemetry.load1 = None;
                telemetry.cpu_temperature_celsius = None;
                telemetry.service_health = None;
                telemetry.storage_posture = None;
            }
            telemetry
        }),
        kea_leases: roster_visible.then(|| raw.kea_leases.clone()),
        next_routes: raw.next_routes.clone(),
    }
}

fn stats_element_visible(facts: &IrisFacts, element_id: &str) -> bool {
    default_element_grant_from_facts(facts, Session::Guest, "stats", element_id).state == RenderState::Visible
}

pub(crate) fn project_system_stats_admin(raw: &StatsSnapshot) -> SystemStatsAdminProjection {
    SystemStatsAdminProjection {
        schema: raw.schema.clone(),
        topic: "system.stats".to_string(),
        sampled_at: raw.sampled_at,
        pane_id: raw.pane_id.clone(),
        product: raw.product.clone(),
        doctrine: StatsViewportDoctrine {
            preserved_sections: raw.doctrine.preserved_sections.clone(),
            refresh_seconds: raw.doctrine.refresh_seconds,
            authority: raw.doctrine.authority.clone(),
        },
        transport: StatsTransport {
            snapshot_route: raw.transport.snapshot_route.clone(),
            event_route: raw.transport.event_route.clone(),
            renew_route: raw.transport.renew_route.clone(),
            stream_status: raw.transport.stream_status.clone(),
            stream_reason: raw.transport.stream_reason.clone(),
        },
        resources: raw.resources.clone(),
        storage: raw.storage.clone(),
        network: raw.network.clone(),
        io: raw.io.clone(),
        leases: raw.leases.clone(),
        kea_leases: raw.kea_leases.clone(),
        processes: raw.processes.clone(),
        services: raw.services.clone(),
        telemetry: raw.telemetry.clone(),
        next_routes: StatsNextRoutes {
            snapshot: raw.next_routes.snapshot.clone(),
            events: raw.next_routes.events.clone(),
            renew: raw.next_routes.renew.clone(),
        },
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsTransport {
    pub(crate) snapshot_route: String,
    pub(crate) event_route: String,
    pub(crate) renew_route: String,
    pub(crate) stream_status: String,
    pub(crate) stream_reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsViewportDoctrine {
    pub(crate) preserved_sections: Vec<String>,
    pub(crate) refresh_seconds: u64,
    pub(crate) authority: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsResources {
    pub(crate) load: StatsLoad,
    pub(crate) memory: StatsMemory,
    pub(crate) swap: StatsMemory,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsLoad {
    pub(crate) one: Option<f64>,
    pub(crate) five: Option<f64>,
    pub(crate) fifteen: Option<f64>,
    pub(crate) cpu_temperature_celsius: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsMemory {
    pub(crate) total_bytes: Option<u64>,
    pub(crate) used_bytes: Option<u64>,
    pub(crate) free_bytes: Option<u64>,
    pub(crate) percent: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsDrive {
    pub(crate) name: String,
    pub(crate) mount: String,
    pub(crate) total_bytes: Option<u64>,
    pub(crate) used_bytes: Option<u64>,
    pub(crate) free_bytes: Option<u64>,
    pub(crate) usage_percent: Option<u8>,
    pub(crate) source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsNetwork {
    pub(crate) interfaces: Vec<StatsNetworkInterface>,
    pub(crate) connections: StatsConnectionCounts,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsNetworkInterface {
    pub(crate) name: String,
    pub(crate) status: String,
    pub(crate) rx_bytes: u64,
    pub(crate) tx_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsConnectionCounts {
    pub(crate) established: u64,
    pub(crate) listening: u64,
    pub(crate) total: u64,
}


#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsIo {
    pub(crate) devices: Vec<StatsIoDevice>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsIoDevice {
    pub(crate) device: String,
    pub(crate) mount: String,
    pub(crate) read_bytes: u64,
    pub(crate) write_bytes: u64,
}


#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsKeaLease {
    pub(crate) hostname: String,
    pub(crate) ip: String,
    pub(crate) mac: String,
    pub(crate) note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsProcess {
    pub(crate) name: String,
    pub(crate) cpu_percent: f64,
    pub(crate) memory_bytes: u64,
    pub(crate) process_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsService {
    pub(crate) name: String,
    pub(crate) status: String,
    pub(crate) details: String,
    pub(crate) route: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsTelemetry {
    pub(crate) load1: Option<f64>,
    pub(crate) cpu_temperature_celsius: Option<f64>,
    pub(crate) service_health: Option<String>,
    pub(crate) storage_posture: Option<String>,
    pub(crate) first_missing_signal: String,
    #[serde(default)]
    pub(crate) sample_age_ms: Option<u64>,
    #[serde(default)]
    pub(crate) last_missed_at: Option<u64>,
    #[serde(default)]
    pub(crate) roster_sample_age_ms: Option<u64>,
    #[serde(default)]
    pub(crate) roster_last_missed_at: Option<u64>,
    #[serde(default)]
    pub(crate) roster_first_missing_signal: String,
    #[serde(default)]
    pub(crate) section_stale: StatsSectionStale,
    #[serde(default)]
    pub(crate) section_sample_age_ms: std::collections::HashMap<String, u64>,
    #[serde(default)]
    pub(crate) stale_sections: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct StatsSectionStale {
    pub(crate) cpu: bool,
    pub(crate) memory: bool,
    pub(crate) network: bool,
    pub(crate) storage: bool,
    pub(crate) io: bool,
    pub(crate) processes: bool,
    pub(crate) kea_leases: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatsNextRoutes {
    pub(crate) snapshot: String,
    pub(crate) events: String,
    pub(crate) renew: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PortalConfigResponse {
    pub(crate) schema: String,
    pub(crate) route: String,
    pub(crate) success: bool,
    pub(crate) source: String,
    pub(crate) factory_source: Option<String>,
    pub(crate) portals: Vec<PortalEntry>,
    pub(crate) factory_portals: Vec<String>,
    pub(crate) first_missing_signal: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PortalFactoryResponse {
    pub(crate) schema: String,
    pub(crate) success: bool,
    pub(crate) source: Option<String>,
    pub(crate) factory_portals: Vec<String>,
    pub(crate) first_missing_signal: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PortalEntry {
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) description: String,
    #[serde(default)]
    pub(crate) services: Vec<String>,
    #[serde(default = "default_portal_type")]
    pub(crate) r#type: String,
    #[serde(default)]
    pub(crate) port: Option<u16>,
    #[serde(default, rename = "localURL")]
    pub(crate) local_url: String,
    #[serde(default, rename = "remoteURL")]
    remote_url: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default = "default_true")]
    pub(crate) visible: bool,
}

fn default_true() -> bool {
    true
}

fn default_portal_type() -> String {
    "systemd".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdminServiceStateReadback {
    pub(crate) id: String,
    pub(crate) label: String,
    pub(crate) enabled: bool,
    pub(crate) state: String,
    pub(crate) source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FrontendStorageReadback {
    pub(crate) schema: String,
    pub(crate) status: String,
    pub(crate) route: String,
    pub(crate) persisted_stores: Vec<PersistedStoreLaw>,
    pub(crate) persistence_fields: Vec<PersistedFieldLaw>,
    pub(crate) debounce_law: Vec<DebounceLaw>,
    pub(crate) stale_state_law: Vec<StaleStateLaw>,
    pub(crate) coronatio_ownership: Vec<StateOwnershipLaw>,
    pub(crate) migration_path: Vec<String>,
    pub(crate) forbidden_persistence: Vec<String>,
    pub(crate) first_missing_live_signal: String,
}
