use crate::error::CoreResult;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

/// Computes a deterministic lowercase SHA-256 hex digest for UTF-8 bytes.
pub fn sha256_hex(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Serializes any `Serialize` value into canonical JSON with recursively sorted object keys.
pub fn canonical_json<T: Serialize>(value: &T) -> CoreResult<String> {
    let raw = serde_json::to_value(value)?;
    let sorted = sort_value(raw);
    Ok(serde_json::to_string(&sorted)?)
}

fn sort_value(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut entries: Vec<(String, Value)> = map.into_iter().collect();
            entries.sort_by(|(a, _), (b, _)| a.cmp(b));
            let mut sorted = serde_json::Map::new();
            for (k, v) in entries {
                sorted.insert(k, sort_value(v));
            }
            Value::Object(sorted)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(sort_value).collect()),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn sha256_is_deterministic() {
        let a = sha256_hex("17bugs");
        let b = sha256_hex("17bugs");
        let c = sha256_hex("17bugs!");
        assert_eq!(a.len(), 64);
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn canonical_json_ignores_key_insertion_order() {
        let a = json!({ "z": 1, "a": { "d": 4, "b": 2 } });
        let b = json!({ "a": { "b": 2, "d": 4 }, "z": 1 });
        let ca = canonical_json(&a);
        let cb = canonical_json(&b);
        assert!(ca.is_ok());
        assert_eq!(ca.ok(), cb.ok());
    }
}
