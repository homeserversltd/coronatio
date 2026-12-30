use std::sync::Arc;
use crate::bands::caduceus_access::AttendanceCacheService;
use super::{
    caduceus_http_json, caduceus_http_json_with_attendance_and_document_timeout,
    CaduceusHttpReadback,
};
use crate::bands::mutation_authority::admin_fragment_caduceus_json_request;
use crate::bands::surfaces::{upload_display_root, upload_resolve_path, upload_root_path};
use std::sync::OnceLock;
use std::time::Duration;

pub(crate) fn caduceus_hyalos_reflect_best_effort(
    kind: &'static str,
    level: String,
    message: String,
    correlation_id: Option<String>,
    attributes_redacted: Option<serde_json::Value>,
) {
    #[derive(Debug)]
    struct HyalosReflect {
        kind: &'static str,
        level: String,
        message: String,
        correlation_id: Option<String>,
        attributes_redacted: Option<serde_json::Value>,
    }

    static SENDER: OnceLock<tokio::sync::mpsc::Sender<HyalosReflect>> = OnceLock::new();
    let Ok(runtime) = tokio::runtime::Handle::try_current() else { return; };
    let sender = SENDER.get_or_init(|| {
        let (sender, mut receiver) = tokio::sync::mpsc::channel::<HyalosReflect>(128);
        runtime.spawn(async move {
                while let Some(event) = receiver.recv().await {
                    let mut body = serde_json::json!({
                        "organ": "coronatio",
                        "kind": event.kind,
                        "level": event.level,
                        "ok": !matches!(event.level.as_str(), "warn" | "error"),
                        "message": event.message,
                    });
                    if let Some(correlation_id) = event.correlation_id {
                        body["correlation_id"] = serde_json::Value::String(correlation_id);
                    }
                    if let Some(attributes_redacted) = event.attributes_redacted {
                        body["attributes_redacted"] = attributes_redacted;
                    }
                    let _ = caduceus_http_json_with_attendance_and_document_timeout(
                        "POST",
                        "/api/v1/appliance/hyalos-appliance-log/add-one-reflection-deed-to-the-appliance-log-by-offering-it",
                        body,
                        None,
                        None,
                        Duration::from_secs(2),
                    ).await;
                }
            });
        sender
    });
    let _ = sender.try_send(HyalosReflect { kind, level, message, correlation_id, attributes_redacted });
}

pub(crate) async fn hyalos_tail_readback(kind: Option<&str>, count: usize) -> CaduceusHttpReadback {
    let mut body = serde_json::json!({"count": count.clamp(1, 1000)});
    if let Some(kind) = kind { body["kind"] = serde_json::json!(kind); }
    caduceus_http_json("POST", "/api/v1/appliance/hyalos-appliance-log/read-the-newest-appliance-log-lines-filtered-by-kind-organ-world-level-and-ok", body, None).await
}

pub(crate) async fn hyalos_upload_history_readback() -> Option<Vec<serde_json::Value>> {
    let readback = caduceus_http_json("POST", "/api/v1/appliance/hyalos-appliance-log/read-the-newest-appliance-log-lines-filtered-by-kind-organ-world-level-and-ok", serde_json::json!({"kind": "upload", "organ": "file-ingress", "count": 100}), None).await;
    if !readback.ok || !(200..300).contains(&readback.status) {
        return None;
    }
    hyalos_upload_history_from_tail(&readback)
}

fn hyalos_upload_history_from_tail(readback: &CaduceusHttpReadback) -> Option<Vec<serde_json::Value>> {
    use serde_json::Value;

    fn order_key(row: &Value) -> (&str, Option<i64>) {
        // The door speaks UTC. Strip its zone suffix so an exact second sorts before its fractions.
        let at = row.get("at").and_then(Value::as_str).unwrap_or("");
        let utc = at.trim_end_matches('Z').trim_end_matches("+00:00");
        (utc, row.get("id").and_then(Value::as_i64))
    }

    let mut uploads = readback.body.get("events")?.as_array()?.iter().filter(|row| {
        row.get("organ").and_then(Value::as_str) == Some("file-ingress")
            && row.get("verb").and_then(Value::as_str) == Some("upload")
    }).collect::<Vec<_>>();
    uploads.sort_by_key(|row| std::cmp::Reverse(order_key(row)));

    let root = upload_root_path();
    let display_root = upload_display_root(&root);
    Some(uploads.into_iter().take(100).map(|row| {
        let family = row.get("families").and_then(|value| value.get("upload"));
        let field = |key| family.and_then(|value| value.get(key));
        let filename = |value: &Value| value.as_str().filter(|name| {
            !name.trim().is_empty() && *name != "." && *name != ".." && !name.contains(['/', '\\', '\0'])
        }).map(str::to_owned);
        let name = field("filename").and_then(filename)
            .or_else(|| row.get("target").and_then(filename))
            .unwrap_or_else(|| "A file (name not recorded)".to_owned());
        let folder = field("destination").and_then(Value::as_str)
            .and_then(|path| upload_resolve_path(&root, &display_root, path))
            .and_then(|path| path.strip_prefix(&root).ok().map(|relative| relative.display().to_string()))
            .map(|relative| if relative.is_empty() { "Storage root".to_owned() } else { relative })
            .unwrap_or_else(|| "Folder not recorded".to_owned());
        let size = field("bytes").and_then(Value::as_u64)
            .map(hyalos_upload_history_size).unwrap_or_else(|| "Size not recorded".to_owned());
        serde_json::json!({
            "name": name,
            "size": size,
            "folder": folder,
            "at": row.get("at").and_then(Value::as_str),
            "success": matches!(row.get("outcome").and_then(Value::as_str), Some("ok" | "success")),
        })
    }).collect())
}

fn hyalos_upload_history_size(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = 1024 * KIB;
    const GIB: u64 = 1024 * MIB;
    // At one decimal place, half a tenth of the smaller unit rounds up.
    const FIRST_MB: u64 = MIB - KIB / 20;
    const FIRST_GB: u64 = GIB - MIB / 20;

    let (scale, unit) = match bytes {
        0..=1023 => {
            let kilobytes = format!("{:.3}", bytes as f64 / KIB as f64);
            return format!("{} KB", kilobytes.trim_end_matches('0').trim_end_matches('.'));
        }
        FIRST_GB.. => (GIB, "GB"),
        FIRST_MB.. => (MIB, "MB"),
        _ => (KIB, "KB"),
    };
    format!("{:.1} {unit}", bytes as f64 / scale as f64)
}

pub(crate) async fn hyalos_clear_upload_history(attendance_cache: &Arc<AttendanceCacheService>, headers: &axum::http::HeaderMap) -> CaduceusHttpReadback {
    admin_fragment_caduceus_json_request(
        attendance_cache,
        headers,
        "POST",
        "/api/v1/appliance/hyalos-appliance-log/clear-the-appliance-log-all-or-by-kind-and-verb",
        serde_json::json!({"kind": "change", "verb": "upload"}),
    ).await
}
