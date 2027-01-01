use crate::bands::contracts::{MonitorPulseReadback, PulseStreamContract, TopicContract};

pub(super) fn core_topic_contracts() -> Vec<TopicContract> {
    vec![
        topic_contract(
            "notifications.status",
            "core",
            30,
            false,
            vec![],
            "guest-readable household notifications; Admin Mode controls use Caduceus attendance",
            "data-free poke on changed notification view; pull through one shared 30-second cache",
        ),
        topic_contract(
            "internet.status",
            "core",
            10,
            false,
            vec!["publicIp", "ipDetails", "dnsServers"],
            "internet status and public ingress posture",
            "status/public IP/DNS changes",
        ),
        topic_contract(
            "tailscale.status",
            "core",
            10,
            false,
            vec!["ip", "tailnet", "isEnabled", "loginUrl"],
            "tailscale status and admin login hints",
            "status/interface/admin field changes",
        ),
        topic_contract(
            "vpn.status",
            "core",
            10,
            false,
            vec!["connectionDetails", "credentials"],
            "VPN and transmission status",
            "vpnStatus/transmissionStatus/isEnabled changes",
        ),
        topic_contract(
            "services.status",
            "core",
            10,
            false,
            vec!["isEnabled"],
            "service health posture",
            "service status or enabled-state changes",
        ),
        topic_contract(
            "power.status",
            "core",
            1,
            false,
            vec![],
            "power sample",
            "always broadcast realtime power samples",
        ),

    ]
}

pub(super) fn admin_topic_contracts() -> Vec<TopicContract> {
    vec![
        topic_contract(
            "admin.disk.info",
            "admin",
            30,
            true,
            vec![],
            "disk, encryption, NAS compatibility, and mount posture",
            "device/error/encryption/mount/filesystem/periodic changes",
        ),
        topic_contract(
            "admin.system",
            "admin",
            2,
            true,
            vec![],
            "admin system details",
            "admin-only system stats pulse",
        ),
        topic_contract(
            "sync.status",
            "admin",
            2,
            true,
            vec![],
            "sync job status",
            "sync status changes",
        ),
    ]
}

fn topic_contract(
    id: &str,
    scope: &str,
    cadence_seconds: u64,
    admin_only: bool,
    admin_fields: Vec<&str>,
    payload_schema: &str,
    changed_rule: &str,
) -> TopicContract {
    TopicContract {
        id: id.to_string(),
        scope: scope.to_string(),
        cadence_seconds,
        admin_only,
        admin_fields: admin_fields.into_iter().map(String::from).collect(),
        payload_schema: payload_schema.to_string(),
        changed_rule: changed_rule.to_string(),
    }
}

fn stats_topic_contract() -> TopicContract {
    topic_contract(
        "stats.tick",
        "tab:stats",
        crate::bands::pulse::STATS_INTERVAL_SECONDS,
        false,
        vec![],
        "Stats snapshot constructed for the current session",
        "periodic snapshot while a Stats subscriber is connected",
    )
}

pub(crate) fn monitor_pulse_readback() -> MonitorPulseReadback {
    MonitorPulseReadback {
        topic: stats_topic_contract(),
        snapshot_route: "/api/stats".to_string(),
        event_route: "/api/stats/pulse".to_string(),
        stream_contract: pulse_stream_contract(),
        proof_policy: vec![
            "the opening frame carries stream identity; stats.tick carries an allowlisted stats snapshot".to_string(),
            "structural invalidation pokes are data-free and ride core pulse".to_string(),
            "admin-only lanes are selected at stream construction from session capability"
                .to_string(),
            "SSE keepalive and disconnect own stream lifetime".to_string(),
        ],
    }
}

fn pulse_stream_contract() -> PulseStreamContract {
    PulseStreamContract {
        first_event: "pulse.open".to_string(),
        poke_data: "{}".to_string(),
        lease_seconds: 0,
        identity: "stream id in the first frame identifies membership for upgrade and downgrade".to_string(),
    }
}
