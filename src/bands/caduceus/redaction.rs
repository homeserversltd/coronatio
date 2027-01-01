use serde_json::Value;

pub(crate) const REDACTED: &str = "[REDACTED]";

#[derive(Clone, Copy)]
pub(crate) enum ReceiptRedaction<'a> {
    KeymanFields,
    TailscaleAuthkey(&'a str),
}

pub(super) fn withhold_echoed_secret(value: &mut Value, secret: &str) {
    if secret.is_empty() {
        return;
    }
    match value {
        Value::String(text) if text.contains(secret) => *value = Value::Null,
        Value::Array(values) => values.iter_mut().for_each(|value| withhold_echoed_secret(value, secret)),
        Value::Object(fields) => fields.retain(|name, value| {
            if name.contains(secret) {
                return false;
            }
            withhold_echoed_secret(value, secret);
            true
        }),
        _ => {},
    }
}

fn tailscale_credential_field(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    let Some(suffix) = name.strip_prefix("auth") else { return name == "key"; };
    suffix == "key" || suffix.strip_suffix("key").is_some_and(|separator| separator.chars().count() == 1)
}

pub(crate) fn redact_receipt(value: Value, policy: ReceiptRedaction<'_>) -> Value {
    let redact_text = |text: String| match policy {
        ReceiptRedaction::TailscaleAuthkey(secret) if !secret.is_empty() => text.replace(secret, REDACTED),
        _ => text,
    };
    match value {
        Value::String(text) => Value::String(redact_text(text)),
        Value::Array(values) => Value::Array(values.into_iter().map(|value| redact_receipt(value, policy)).collect()),
        Value::Object(values) => Value::Object(values.into_iter().filter_map(|(name, value)| {
            // Keyman withholds sensitive names as well as their values.
            if matches!(policy, ReceiptRedaction::KeymanFields) {
                let normalized = name.to_ascii_lowercase();
                if ["password", "secret", "token", "credential", "key_material"]
                    .iter().any(|needle| normalized.contains(needle))
                {
                    return None;
                }
            }
            let value = if matches!(policy, ReceiptRedaction::TailscaleAuthkey(_))
                && tailscale_credential_field(&name)
            {
                Value::String(REDACTED.to_owned())
            } else {
                redact_receipt(value, policy)
            };
            Some((redact_text(name), value))
        }).collect()),
        value => value,
    }
}
