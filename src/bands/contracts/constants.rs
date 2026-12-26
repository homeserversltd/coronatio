use crate::bands::crown_law::default_enabled;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

pub(crate) const DEFAULT_TAB_ROOT: &str = "/var/lib/coronatio/tabs";
pub(crate) const APPLIANCE_CONFIG_JSON: &str = "/etc/appliance/config.json";

pub(crate) const INSTALLED_STATIC_ROOT: &str = "/opt/coronatio/source/static";
pub(crate) const DEFAULT_STATIC_ROOT: &str = "static";
pub(crate) const PRIMARY_TABS: [&str; 6] = [
    "admin",
    "portals",
    "upload",
    "stats",
    "backblaze",

    "devices",
];

pub(crate) const REQUIRED_THEME_KEYS: &[&str] = &[
    "color-primary",
    "color-secondary",
    "bg-primary",
    "bg-secondary",
    "bg-tertiary",
    "bg-hover",
    "bg-active",
    "text-primary",
    "text-secondary",
    "text-tertiary",
    "text-disabled",
    "text-accent",
    "status-success",
    "status-error",
    "status-warning",
    "status-info",
    "spacing-xxs",
    "spacing-xs",
    "spacing-sm",
    "spacing-md",
    "spacing-lg",
    "spacing-xl",
    "spacing-2xl",
    "font-family",
    "font-mono",
    "font-size-xs",
    "font-size-sm",
    "font-size-base",
    "font-size-md",
    "font-size-lg",
    "font-size-xl",
    "font-size-2xl",
    "font-weight-normal",
    "font-weight-medium",
    "font-weight-bold",
    "line-height-tight",
    "line-height-normal",
    "line-height-loose",
    "transition-fast",
    "transition-normal",
    "transition-slow",
    "shadow-sm",
    "shadow-md",
    "shadow-lg",
    "radius",
    "radius-sm",
    "radius-md",
    "radius-lg",
    "radius-pill",
    "border-width",
    "focus-ring",
    "header-height",
    "tab-height",
    "control-height",
    "control-padding-x",
    "control-padding-y",
    "content-padding",
    "card-padding",
    "card-min-height",
    "card-radius",
    "modal-radius",
    "portal-icon-size",
    "chart-height",
    "grid-gap",
    "background",
    "text",
    "primary",
    "primaryHover",
    "secondary",
    "accent",
    "error",
    "success",
    "warning",
    "border",
    "statusUp",
    "statusDown",
    "statusPartial",
    "statusUnknown",
    "hiddenTabBackground",
    "hiddenTabText",
    "role-primary",
    "role-on-primary",
    "role-primary-container",
    "role-on-primary-container",
    "role-secondary",
    "role-on-secondary",
    "role-secondary-container",
    "role-on-secondary-container",
    "role-tertiary",
    "role-on-tertiary",
    "role-tertiary-container",
    "role-on-tertiary-container",
    "surface-0",
    "surface-1",
    "surface-2",
    "surface-3",
    "surface-inverse",
    "on-surface",
    "on-surface-muted",
    "outline",
    "outline-variant",
    "state-hover-opacity",
    "state-focus-opacity",
    "state-pressed-opacity",
    "state-drag-opacity",
    "state-selected-opacity",
    "highlight-subtle",
    "highlight-strong",
    "highlight-ring",
    "accent-warm",
    "accent-cool",
    "accent-neutral",
    "accent-critical",
    "gradient-primary",
    "gradient-accent",
    "gradient-surface",
    "gradient-highlight",
    "elevation-0",
    "elevation-1",
    "elevation-2",
    "elevation-3",
    "overlay-scrim",
    "overlay-tint",
    "focus-color",
    "focus-width",
    "focus-offset",
    "contrast-mode",
    "contrast-minimum",
    "density",
    "component-button-container",
    "component-button-on-container",
    "component-button-hover-container",
    "component-card-container",
    "component-card-outline",
    "flag-gradients",
    "flag-highlights",
    "flag-accent-stripes",
    "flag-state-layers",
    "flag-density-scale",
];


#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FavoriteManifest {
    pub(crate) schema: String,
    pub(crate) starred_tab: String,
    pub(crate) tabs: Vec<FavoriteTabManifest>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FavoriteTabManifest {
    pub(crate) id: String,
    pub(crate) display_name: String,
    pub(crate) starred: bool,
    pub(crate) visible: bool,
    pub(crate) admin_only: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FavoriteManifestResponse {
    pub(crate) schema: String,
    pub(crate) source: String,
    pub(crate) starred_tab: String,
    pub(crate) tabs: Vec<FavoriteTabManifest>,
    pub(crate) first_load_law: String,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct StarredTabResponse {
    pub(crate) schema: String,
    pub(crate) success: bool,
    pub(crate) starred_tab: String,
    pub(crate) source: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SetStarredTabRequest {
    pub(crate) tab_name: Option<String>,
    pub(crate) tab: Option<String>,
    pub(crate) is_starred: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ThemeCatalog {
    pub(crate) schema: String,
    pub(crate) default: String,
    pub(crate) themes: BTreeMap<String, BTreeMap<String, String>>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct ThemeCatalogResponse {
    pub(crate) schema: String,
    pub(crate) source: String,
    pub(crate) default: String,
    pub(crate) required: Vec<String>,
    pub(crate) themes: BTreeMap<String, BTreeMap<String, String>>,
}

#[derive(Clone)]
pub(crate) struct AppState {
    pub(crate) tab_root: Arc<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CoronatioRoot {
    pub(crate) schema: String,
    pub(crate) kind: String,
    pub(crate) product: String,
    pub(crate) routes: Vec<String>,
    pub(crate) tab_root: String,
    pub(crate) primary_tabs: Vec<String>,
    pub(crate) first_party_panes: Vec<CrownPane>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CrownPane {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) role: String,
    pub(crate) summary: String,
    pub(crate) order: i64,
    pub(crate) admin_only: bool,
    pub(crate) install_mode: InstallMode,
    pub(crate) route: String,
    pub(crate) state_route: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TabManifest {
    pub(crate) id: String,
    pub(crate) title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    icon: String,
    #[serde(default)]
    display_name: String,
    #[serde(default)]
    pub(crate) order: i64,
    #[serde(default = "default_enabled")]
    enabled: bool,
    #[serde(default)]
    admin_only: bool,
    #[serde(default)]
    visibility: TabVisibility,
    #[serde(default)]
    data: serde_json::Value,
    #[serde(default)]
    pub(crate) route_prefix: String,
    #[serde(default)]
    pub(crate) static_dir: String,
    #[serde(default)]
    service_url: Option<String>,
    #[serde(default)]
    health_route: Option<String>,
    #[serde(default)]
    pub(crate) install_mode: InstallMode,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum InstallMode {
    #[default]
    DynamicCartridge,
    SourceInjectionRecompile,
    FirstPartyNative,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TabList {
    pub(crate) schema: String,
    pub(crate) tab_root: String,
    pub(crate) native_panes: Vec<CrownPane>,
    pub(crate) tabs: Vec<TabManifest>,
    #[serde(default)]
    pub(crate) native_tab_contracts: Vec<CoronatioTabContract>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TabVisibility {
    pub(crate) tab: bool,
    pub(crate) elements: BTreeMap<String, bool>,
}

impl Default for TabVisibility {
    fn default() -> Self {
        Self {
            tab: true,
            elements: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RegistryReadback {
    pub(crate) schema: String,
    pub(crate) source_contract: String,
    pub(crate) starred_tab: String,
    pub(crate) default_route_tab: String,
    pub(crate) force_tab_bar_visibility: bool,
    pub(crate) visible_tabs_user: Vec<String>,
    pub(crate) visible_tabs_admin: Vec<String>,
    pub(crate) validation_rules: Vec<ValidationRule>,
    pub(crate) native_tab_contracts: Vec<CoronatioTabContract>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ValidationRule {
    pub(crate) field: String,
    pub(crate) rule: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CoronatioTabContract {
    pub(crate) id: String,
    pub(crate) display_name: String,
    pub(crate) order: i64,
    pub(crate) enabled: bool,
    pub(crate) admin_only: bool,
    pub(crate) visibility: TabVisibility,
    pub(crate) install_mode: InstallMode,
    pub(crate) route: String,
    pub(crate) state_route: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) data: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) kind: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) client_class: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) transport: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) granted: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) installed: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) discovered: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) listeners: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) runtime: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) xenia_entry: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StartupReadback {
    pub(crate) schema: String,
    pub(crate) phases: Vec<String>,
    pub(crate) current_phase: String,
    pub(crate) connection_status: String,
    pub(crate) initial_tab: String,
    pub(crate) default_route_law: String,
    pub(crate) fallback_tab: String,
    pub(crate) tab_bar_law: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LanePolicyReadback {
    pub(crate) schema: String,
    pub(crate) policies: Vec<InstallLanePolicy>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InstallLanePolicy {
    pub(crate) install_mode: InstallMode,
    pub(crate) success_contract: String,
    pub(crate) failure_contract: String,
    pub(crate) recovery_contract: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FallbackReadback {
    pub(crate) schema: String,
    pub(crate) safe_pane: String,
    pub(crate) activation_reasons: Vec<String>,
    pub(crate) recovery_sequence: Vec<String>,
    pub(crate) receipt_fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdminSessionReadback {
    pub(crate) schema: String,
    pub(crate) pin_validation: String,
    pub(crate) session_timeout_seconds: u64,
    pub(crate) keepalive_route: String,
    pub(crate) logout_route: String,
    pub(crate) token_header: String,
    pub(crate) token_policy: Vec<String>,
    pub(crate) caduceus_membrane: CaduceusMembrane,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CaduceusMembrane {
    pub(crate) schema: String,
    pub(crate) privileged_mutations: Vec<String>,
    pub(crate) coronatio_role: String,
    pub(crate) caduceus_role: String,
    pub(crate) first_missing_signal: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TopicCatalogReadback {
    pub(crate) schema: String,
    pub(crate) transport: String,
    pub(crate) stream_policy: String,
    pub(crate) renew_policy: String,
    pub(crate) core_topics: Vec<TopicContract>,
    pub(crate) admin_topics: Vec<TopicContract>,
    pub(crate) tab_topics: Vec<TabTopicContract>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TabTopicContract {
    pub(crate) pane_id: String,
    pub(crate) topics: Vec<String>,
    pub(crate) event_route: String,
    pub(crate) renew_route: String,
    pub(crate) lifecycle: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TopicContract {
    pub(crate) id: String,
    pub(crate) scope: String,
    pub(crate) cadence_seconds: u64,
    pub(crate) admin_only: bool,
    pub(crate) admin_fields: Vec<String>,
    pub(crate) payload_schema: String,
    pub(crate) changed_rule: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MonitorPulseReadback {
    pub(crate) schema: String,
    pub(crate) topic: TopicContract,
    pub(crate) snapshot_route: String,
    pub(crate) event_route: String,
    pub(crate) renew_route: String,
    pub(crate) stream_contract: PulseStreamContract,
    pub(crate) proof_policy: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PulseStreamContract {
    pub(crate) schema: String,
    pub(crate) first_event: String,
    pub(crate) poke_data: String,
    pub(crate) lease_seconds: u64,
    pub(crate) identity: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LeaseRenewalReadback {
    pub(crate) schema: String,
    pub(crate) stream_id: String,
    pub(crate) route: String,
    pub(crate) lease_seconds: u64,
    pub(crate) status: String,
    pub(crate) next_renewal_before_seconds: u64,
}
