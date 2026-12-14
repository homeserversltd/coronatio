fn boundary_readback() -> BoundaryReadback {
    BoundaryReadback {
        schema: "coronatio.route-boundary.v1".to_string(),
        api_unknown_path_policy: "/api/* misses return JSON 404 with coronatio.api.error.v1, never shell HTML".to_string(),
        static_shell_policy: "non-API unknown GET paths return the Coronatio shell for client-side routing".to_string(),
        cartridge_static_policy: "/tabs/<tab-id>/... is served from the configured tab root through safe tab ids and manifest validation".to_string(),
        cors_source: "/etc/appliance/config.json global.cors.allowed_origins is appliance hostname data; Coronatio never reads it as an access gate, the PIN is the only gate".to_string(),
        flask_quarry_blueprint_replacement: "dynamic Flask blueprint injection is replaced by dynamic-cartridge, source-injection-recompile, or first-party-native lanes".to_string(),
    }
}

fn installer_readback() -> InstallerReadback {
    InstallerReadback {
        schema: "coronatio.installer.contract.v1".to_string(),
        status: "contract-only".to_string(),
        route: "/api/installer".to_string(),
        authority: "Coronatio exposes typed installer law readbacks; live host mutation remains behind a later Caduceus actuator membrane".to_string(),
        root_manifest_schema: LegacyInstallerRootManifestSchema {
            required_fields: vec!["name", "version", "config", "files"].into_iter().map(String::from).collect(),
            config_fields: vec!["repository.url", "repository.branch", "git_managed"].into_iter().map(String::from).collect(),
            file_sections: vec!["backend", "frontend", "permissions", "system", "config", "readme", "license"].into_iter().map(String::from).collect(),
            sample_source: "legacy-tabs/quarry/index.json".to_string(),
        },
        component_manifest_schema: LegacyInstallerComponentManifestSchema {
            loci: vec!["frontend/index.json", "backend/index.json"].into_iter().map(String::from).collect(),
            fields: vec!["name", "version", "files[]", "source", "target", "type", "identifier", "marker", "description"].into_iter().map(String::from).collect(),
            operation_types: vec!["copy", "append", "symlink"].into_iter().map(String::from).collect(),
            blueprint_marker: "LEGACY INSTALLER BLUEPRINTS".to_string(),
        },
        file_operation_schema: LegacyInstallerFileOperationSchema {
            source_field: "source path relative to package root".to_string(),
            target_field: "absolute old-host target or Coronatio lane target declared by later actuator".to_string(),
            operation_type_field: "type defaults to copy; append uses marker/identifier".to_string(),
            identifier_field: "tab/package identifier for injected blocks and rollback".to_string(),
            marker_field: "append insertion marker such as LEGACY INSTALLER BLUEPRINTS".to_string(),
            description_field: "human receipt text for operation intent".to_string(),
            supported_operations: vec!["copy", "append", "symlink"].into_iter().map(String::from).collect(),
        },
        validation_phases: installer_validation_phases(),
        install_phases: installer_install_phases(),
        rollback_law: installer_rollback_law(),
        lifecycle_law: installer_lifecycle_law(),
        lane_mapping: installer_lane_mapping(),
        first_missing_live_signal: "Caduceus installer actuator and receipt ledger are not wired; no package files, dependencies, config, build, or service state are mutated by Coronatio".to_string(),
    }
}

fn installer_validation_phases() -> Vec<InstallerPhase> {
    vec![
        installer_phase(1, "current-config-validation", "validate_config_with_factory_fallback before package work", "read current Coronatio registry/config and reject invalid baseline before staging mutation", "read-only Coronatio contract now; Caduceus later"),
        installer_phase(2, "package-manifest-validation", "validate_package_manifest over root/component manifests", "require root package schema and frontend/backend operation schema before admission", "read-only Coronatio contract now; Caduceus later"),
        installer_phase(3, "name-collision", "check_name_collision unless reinstall/batch post-build restoration skips installed check", "reject duplicate visible tab/package identity unless reinstall authority is explicit", "read-only Coronatio contract now; Caduceus later"),
        installer_phase(4, "version-conflict", "SemanticVersionChecker.validate_legacy_installer_tab_dependencies", "surface version conflicts as typed blockers before file/package mutation", "read-only Coronatio contract now; Caduceus later"),
        installer_phase(5, "dependency-validation", "backend requirements, frontend package patch, and system dependencies are detected before install", "classify dependency families without installing them in Coronatio", "read-only Coronatio contract now; Caduceus later"),
    ]
}

fn installer_install_phases() -> Vec<InstallerPhase> {
    vec![
        installer_phase(1, "backend-file-operations", "root files.backend and backend/index.json copy/append operations, including blueprint marker injection", "map backend operations to dynamic service boundary or source-injection lane; Flask blueprint injection is quarry only", "Caduceus later"),
        installer_phase(2, "frontend-file-operations", "root files.frontend and frontend/index.json copy operations into src/tablets/<tab>", "map frontend payload to dynamic cartridge static assets or source-injection recompile", "Caduceus later"),
        installer_phase(3, "permissions-files", "files.permissions copied to /etc/sudoers.d in the old installer", "permissions require privileged Caduceus policy and receipt before any live write", "Caduceus only"),
        installer_phase(4, "root-files", "root config/readme/license and other files copied under the old tablet root", "non-code payloads become manifest/docs/license artifacts inside the installed cartridge", "Caduceus later"),
        installer_phase(5, "package-installations", "backend/requirements.txt, frontend/package.patch.json, system/dependencies.json", "dependency mutation is declared but not executed by Coronatio contract route", "Caduceus only"),
        installer_phase(6, "config-patches", "homeserver.patch.json applied to /etc/appliance/config.json", "later registry transaction law owns deep merge, validation, atomic write, and permissions", "Caduceus later"),
        installer_phase(7, "tab-hooks", "tab-specific hooks such as backupTab venv note", "hooks must become typed per-tab Caduceus actions, never ad-hoc Python side effects", "Caduceus only"),
        installer_phase(8, "frontend-rebuild", "BuildManager.rebuild_frontend unless batch mode defers it", "source-injection-recompile lane requires build/test/admission before restart", "Caduceus plus this house's internal review pipeline for repo-backed source"),
        installer_phase(9, "service-restart", "ServiceManager.restart_homeserver_services unless batch mode defers it", "restart is an explicit post-build live-body proof, not part of this readback route", "Caduceus only"),
    ]
}

fn installer_phase(
    sequence: u64,
    id: &str,
    source_law: &str,
    coronatio_contract: &str,
    mutation_authority: &str,
) -> InstallerPhase {
    InstallerPhase {
        id: id.to_string(),
        sequence,
        source_law: source_law.to_string(),
        coronatio_contract: coronatio_contract.to_string(),
        mutation_authority: mutation_authority.to_string(),
    }
}

fn installer_rollback_law() -> RollbackLaw {
    RollbackLaw {
        schema: "coronatio.installer.rollback.v1".to_string(),
        order: vec!["config rollback", "package rollback", "file operation rollback", "service state rollback"].into_iter().map(String::from).collect(),
        config_restore: "restore config backup before package/file cleanup; restore-patches reapplies installed tab homeserver.patch.json files alphabetically for post-build recovery".to_string(),
        file_operation_reversal: "copy/symlink outputs are removed or restored from backups; append blocks are removed by marker and identifier".to_string(),
        service_state_restore: "captured service states are restored after file/package rollback".to_string(),
        batch_restore: "batch mode may defer build/restart and may fall back to individual tab installation while preserving success/failure lists".to_string(),
    }
}

fn installer_lifecycle_law() -> Vec<InstallerLifecycleLaw> {
    vec![
        InstallerLifecycleLaw {
            action: "install".to_string(),
            sequence: vec![
                "validate current config",
                "validate manifest",
                "check collision",
                "validate dependencies",
                "perform files",
                "install packages",
                "apply config patches",
                "run hooks",
                "rebuild frontend",
                "restart service",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            post_build_policy:
                "single install rebuilds/restarts immediately unless batch mode defers".to_string(),
        },
        InstallerLifecycleLaw {
            action: "uninstall".to_string(),
            sequence: vec![
                "find installed tab",
                "remove registered package/file/config effects",
                "optionally skip build/restart during batch/reinstall",
                "rebuild/restart after final operation",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            post_build_policy:
                "uninstall manager owns cleanup; Coronatio only reads law until Caduceus exists"
                    .to_string(),
        },
        InstallerLifecycleLaw {
            action: "reinstall".to_string(),
            sequence: vec![
                "prove installed state or locate available package",
                "uninstall with skip_build_and_restart",
                "install with name collision bypass",
                "batch reinstall defers final build/restart",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            post_build_policy:
                "reinstall preserves one final build/restart boundary after successful replacement"
                    .to_string(),
        },
        InstallerLifecycleLaw {
            action: "restore-patches".to_string(),
            sequence: vec![
                "list recorded quarry tab patches",
                "find homeserver.patch.json",
                "sort by tab name",
                "apply each patch deterministically",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            post_build_policy:
                "post-build config recovery only; it does not reinstall files or dependencies"
                    .to_string(),
        },
    ]
}

fn installer_lane_mapping() -> Vec<InstallerLaneMapping> {
    vec![
        InstallerLaneMapping { install_mode: InstallMode::DynamicCartridge, accepted_package: "manifest + static assets + optional localhost service boundary".to_string(), post_install_requirement: "reload registry and serve /tabs/<tab-id>/... without Coronatio recompile".to_string(), rejected_shape: "Flask blueprint injection as live runtime authority".to_string() },
        InstallerLaneMapping { install_mode: InstallMode::SourceInjectionRecompile, accepted_package: "trusted frontend/backend source operations requiring host rebuild".to_string(), post_install_requirement: "copy source in a governed lane, run Rust/source proof, publish/admit source, then restart through Caduceus when requested".to_string(), rejected_shape: "unreviewed source mutation in canonical checkout".to_string() },
        InstallerLaneMapping { install_mode: InstallMode::FirstPartyNative, accepted_package: "none for user packages; only Coronatio source may define this lane".to_string(), post_install_requirement: "Rust source and tests admitted through this house's internal review pipeline".to_string(), rejected_shape: "legacy installer package claiming first-party-native".to_string() },
    ]
}

pub(crate) fn caduceus_stats_value(path: &str) -> serde_json::Value {
    #[cfg(test)]
    STATS_CURRENT_PULLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    if path == "/api/v1/appliance/stats" {
        indicators::caduceus_stats_value()
    } else {
        caduceus_http("GET", path).body
    }
}
#[cfg(test)]
static STATS_CURRENT_PULLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
#[cfg(test)]
pub(crate) fn reset_stats_current_pull_count_for_test() { STATS_CURRENT_PULLS.store(0, std::sync::atomic::Ordering::SeqCst); }
#[cfg(test)]
pub(crate) fn stats_current_pull_count_for_test() -> usize { STATS_CURRENT_PULLS.load(std::sync::atomic::Ordering::SeqCst) }

fn stats_number(value: Option<&serde_json::Value>) -> Option<f64> { value.and_then(|value| value.as_f64().or_else(|| value.as_u64().map(|value| value as f64))) }
fn stats_u64(value: Option<&serde_json::Value>) -> Option<u64> { value.and_then(|value| value.as_u64().or_else(|| value.as_f64().and_then(|value| (value >= 0.0).then_some(value as u64)))) }
fn stats_memory(memory: Option<&serde_json::Value>, total_key: &str, free_key: &str, used_key: Option<&str>) -> StatsMemory {
    let total=stats_u64(memory.and_then(|v|v.get(total_key))); let free=stats_u64(memory.and_then(|v|v.get(free_key))); let used=used_key.and_then(|k|stats_u64(memory.and_then(|v|v.get(k)))).or_else(||total.zip(free).map(|(t,f)|t.saturating_sub(f))); let percent=total.filter(|t|*t>0).and_then(|t|used.map(|u|((u.saturating_mul(100)/t).min(100)) as u8)); StatsMemory{total_bytes:total,used_bytes:used,free_bytes:free,percent}
}
pub(crate) fn stats_caduceus_snapshot(body: serde_json::Value, roster: StatsKeaLeases, raw_leases: Vec<StatsKeaLease>, sampled_at: u64) -> StatsSnapshot {
    let load=body.get("load"); let memory=body.get("memory"); let temperature=body.pointer("/temperature/celsius");
    let resources=StatsResources{load:StatsLoad{one:stats_number(load.and_then(|v|v.get("one"))),five:stats_number(load.and_then(|v|v.get("five"))),fifteen:stats_number(load.and_then(|v|v.get("fifteen"))),cpu_temperature_celsius:stats_number(temperature)},memory:stats_memory(memory,"MemTotal","MemAvailable",Some("usedBytes")),swap:stats_memory(memory,"SwapTotal","SwapFree",Some("usedBytesSwap"))};
    let interfaces=body.pointer("/network/interfaces").and_then(serde_json::Value::as_array).map(|rows|rows.iter().filter_map(|row|Some(StatsNetworkInterface{name:row.get("name")?.as_str()?.to_string(),status:row.get("operstate").and_then(|v|v.as_str()).unwrap_or("unknown").to_string(),rx_bytes:stats_u64(row.get("rxBytes")).unwrap_or(0),tx_bytes:stats_u64(row.get("txBytes")).unwrap_or(0)})).collect()).unwrap_or_default();
    let tcp=body.get("tcp"); let established=stats_u64(tcp.and_then(|v|v.get("established"))).unwrap_or(0); let listening=stats_u64(tcp.and_then(|v|v.get("listen"))).unwrap_or(0); let total=tcp.and_then(serde_json::Value::as_object).map(|v|v.values().filter_map(serde_json::Value::as_u64).sum()).unwrap_or(0);
    let storage: Vec<StatsDrive>=body.pointer("/disk/usage").and_then(serde_json::Value::as_array).map(|rows|rows.iter().map(|r|StatsDrive{name:r.get("filesystem").and_then(|v|v.as_str()).unwrap_or("storage").to_string(),mount:r.get("path").and_then(|v|v.as_str()).unwrap_or("").to_string(),total_bytes:stats_u64(r.get("totalBytes")),used_bytes:stats_u64(r.get("usedBytes")),free_bytes:stats_u64(r.get("availableBytes")),usage_percent:r.get("usePercent").and_then(|v|v.as_str()).and_then(|v|v.trim_end_matches('%').parse().ok()),source:"Caduceus appliance stats".to_string()}).collect()).unwrap_or_default();
    let io=StatsIo{devices:body.pointer("/disk/io").and_then(serde_json::Value::as_array).map(|rows|rows.iter().map(|r|StatsIoDevice{device:r.get("device").and_then(|v|v.as_str()).unwrap_or("disk").to_string(),mount:r.get("mount").and_then(|v|v.as_str()).unwrap_or("").to_string(),read_bytes:stats_u64(r.get("readBytes")).unwrap_or(0),write_bytes:stats_u64(r.get("writeBytes")).unwrap_or(0)}).collect()).unwrap_or_default()};
    let processes=body.get("processes").and_then(serde_json::Value::as_array).map(|rows|rows.iter().map(|r|StatsProcess{name:r.get("command").or_else(||r.get("name")).and_then(|v|v.as_str()).unwrap_or("process").to_string(),cpu_percent:stats_number(r.get("cpuPercent")).unwrap_or(0.0),memory_bytes:stats_u64(r.get("rssBytes").or_else(||r.get("memoryBytes"))).unwrap_or(0),process_count:stats_u64(r.get("processCount")).unwrap_or(1)}).collect()).unwrap_or_default();
    let network=StatsNetwork{interfaces,connections:StatsConnectionCounts{established,listening,total}}; let services=stats_services();
    StatsSnapshot{schema:"coronatio.stats.snapshot.v1".to_string(),pane_id:"stats".to_string(),product:"Coronatio".to_string(),sampled_at,doctrine:StatsViewportDoctrine{quarry_sources:vec!["Caduceus appliance stats readback".to_string()],preserved_sections:vec!["cpu-chart".to_string(),"network".to_string(),"io-section".to_string(),"memory".to_string(),"disk-usage".to_string(),"kea-leases".to_string(),"process-usage".to_string()],refresh_seconds:5,authority:"read-only Caduceus appliance stats snapshot".to_string()},transport:StatsTransport{snapshot_route:"/api/stats".to_string(),event_route:"/api/stats/pulse".to_string(),renew_route:"/api/stats/pulse/renew".to_string(),stream_status:"available".to_string(),stream_reason:"persistent SSE pulse stream and renewal route are registered; pokes carry no stats payload".to_string()},resources,storage:storage.clone(),network,io,leases:raw_leases,kea_leases:roster,processes,services:services.clone(),telemetry:StatsTelemetry{load1:stats_number(load.and_then(|v|v.get("one"))),cpu_temperature_celsius:stats_number(temperature),service_health:Some(service_health_summary(&services)),storage_posture:Some(storage_posture_summary(&storage)),first_missing_signal:String::new(),sample_age_ms:None,last_missed_at:None,roster_sample_age_ms:None,roster_last_missed_at:None,roster_first_missing_signal:String::new(),section_stale:StatsSectionStale::default(),section_sample_age_ms:std::collections::HashMap::new(),stale_sections:Vec::new()},next_routes:StatsNextRoutes{snapshot:"/api/stats".to_string(),events:"/api/stats/pulse".to_string(),renew:"/api/stats/pulse/renew".to_string()}}
}
async fn stats_snapshot() -> StatsSnapshot { pulse::stats_snapshot().await }
async fn stats_history() -> impl IntoResponse { pulse::stats_history().await }
