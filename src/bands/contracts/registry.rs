use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PersistedStoreLaw {
    pub(crate) store_name: String,
    pub(crate) storage_key: String,
    pub(crate) source_path: String,
    pub(crate) persisted_fields: Vec<String>,
    pub(crate) boundary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PersistedFieldLaw {
    pub(crate) field: String,
    pub(crate) old_source: String,
    pub(crate) old_behavior: String,
    pub(crate) coronatio_owner: String,
    pub(crate) migration_rule: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DebounceLaw {
    pub(crate) source: String,
    pub(crate) interval_ms: u64,
    pub(crate) purpose: String,
    pub(crate) coronatio_rule: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StaleStateLaw {
    pub(crate) source: String,
    pub(crate) stale_condition: String,
    pub(crate) old_recovery: String,
    pub(crate) coronatio_rule: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StateOwnershipLaw {
    pub(crate) state_family: String,
    pub(crate) owner: String,
    pub(crate) reason: String,
}
