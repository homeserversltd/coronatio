#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct BoundaryReadback {
    schema: String,
    api_unknown_path_policy: String,
    static_shell_policy: String,
    cartridge_static_policy: String,
    cors_source: String,
    flask_quarry_blueprint_replacement: String,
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
struct StatsSnapshot {
    schema: String,
    pane_id: String,
    product: String,
    sampled_at: u64,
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct SystemStatsGuestProjection {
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
struct StatsKeaLeases {
    status: String,
    entries: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct SystemStatsAdminProjection {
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

fn project_system_stats_guest(raw: &StatsSnapshot, facts: &IrisFacts) -> SystemStatsGuestProjection {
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

fn project_system_stats_admin(raw: &StatsSnapshot) -> SystemStatsAdminProjection {
    SystemStatsAdminProjection {
        schema: raw.schema.clone(),
        topic: "system.stats".to_string(),
        sampled_at: raw.sampled_at,
        pane_id: raw.pane_id.clone(),
        product: raw.product.clone(),
        doctrine: StatsViewportDoctrine {
            quarry_sources: raw.doctrine.quarry_sources.clone(),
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
struct StatsTransport {
    snapshot_route: String,
    event_route: String,
    renew_route: String,
    stream_status: String,
    stream_reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct StatsViewportDoctrine {
    quarry_sources: Vec<String>,
    preserved_sections: Vec<String>,
    refresh_seconds: u64,
    authority: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct StatsResources {
    load: StatsLoad,
    memory: StatsMemory,
    swap: StatsMemory,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct StatsLoad {
    one: Option<f64>,
    five: Option<f64>,
    fifteen: Option<f64>,
    cpu_temperature_celsius: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct StatsMemory {
    total_bytes: Option<u64>,
    used_bytes: Option<u64>,
    free_bytes: Option<u64>,
    percent: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct StatsDrive {
    name: String,
    mount: String,
    total_bytes: Option<u64>,
    used_bytes: Option<u64>,
    free_bytes: Option<u64>,
    usage_percent: Option<u8>,
    source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct StatsNetwork {
    interfaces: Vec<StatsNetworkInterface>,
    connections: StatsConnectionCounts,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct StatsNetworkInterface {
    name: String,
    status: String,
    rx_bytes: u64,
    tx_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct StatsConnectionCounts {
    established: u64,
    listening: u64,
    total: u64,
}


#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct StatsIo {
    devices: Vec<StatsIoDevice>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct StatsIoDevice {
    device: String,
    mount: String,
    read_bytes: u64,
    write_bytes: u64,
}


#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct StatsKeaLease {
    hostname: String,
    ip: String,
    mac: String,
    note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct StatsProcess {
    name: String,
    cpu_percent: f64,
    memory_bytes: u64,
    process_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct StatsService {
    name: String,
    status: String,
    details: String,
    route: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct StatsTelemetry {
    load1: Option<f64>,
    cpu_temperature_celsius: Option<f64>,
    service_health: Option<String>,
    storage_posture: Option<String>,
    first_missing_signal: String,
    #[serde(default)]
    sample_age_ms: Option<u64>,
    #[serde(default)]
    last_missed_at: Option<u64>,
    #[serde(default)]
    roster_sample_age_ms: Option<u64>,
    #[serde(default)]
    roster_last_missed_at: Option<u64>,
    #[serde(default)]
    roster_first_missing_signal: String,
    #[serde(default)]
    section_stale: StatsSectionStale,
    #[serde(default)]
    section_sample_age_ms: std::collections::HashMap<String, u64>,
    #[serde(default)]
    stale_sections: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase", default)]
struct StatsSectionStale {
    cpu: bool,
    memory: bool,
    network: bool,
    storage: bool,
    io: bool,
    processes: bool,
    kea_leases: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct StatsNextRoutes {
    snapshot: String,
    events: String,
    renew: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct PortalConfigResponse {
    schema: String,
    route: String,
    success: bool,
    source: String,
    factory_source: Option<String>,
    portals: Vec<PortalEntry>,
    factory_portals: Vec<String>,
    first_missing_signal: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct PortalFactoryResponse {
    schema: String,
    success: bool,
    source: Option<String>,
    factory_portals: Vec<String>,
    first_missing_signal: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct PortalEntry {
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    services: Vec<String>,
    #[serde(default = "default_portal_type")]
    r#type: String,
    #[serde(default)]
    port: Option<u16>,
    #[serde(default, rename = "localURL")]
    local_url: String,
    #[serde(default, rename = "remoteURL")]
    remote_url: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default = "default_true")]
    visible: bool,
}

fn default_true() -> bool {
    true
}

fn default_portal_type() -> String {
    "systemd".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct AdminServiceStateReadback {
    id: String,
    label: String,
    enabled: bool,
    state: String,
    source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct FrontendStorageReadback {
    schema: String,
    status: String,
    route: String,
    quarry_sources: Vec<String>,
    persisted_stores: Vec<PersistedStoreLaw>,
    persistence_fields: Vec<PersistedFieldLaw>,
    debounce_law: Vec<DebounceLaw>,
    stale_state_law: Vec<StaleStateLaw>,
    coronatio_ownership: Vec<StateOwnershipLaw>,
    migration_path: Vec<String>,
    forbidden_persistence: Vec<String>,
    first_missing_live_signal: String,
}


