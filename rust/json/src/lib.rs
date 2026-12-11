// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/Json.h` / `launcher/Json.cpp` over `serde_json`.
//!
//! `QJsonValue` → `serde_json::Value`, `QJsonObject` → `serde_json::Map`,
//! `JsonException` → [`JsonError`]. Message strings and the
//! `__placeholder__` key substitution are ported verbatim so error text
//! stays identical to the C++ launcher.
//!
//! Divergences: Qt's binary-JSON sniffing and `QDateTime`/`QUrl`/`QUuid`
//! conversions are out of scope (the callers that need them keep C++ or use
//! dedicated crates); `parse_until_garbage` uses serde_json's streaming
//! deserializer instead of `QJsonParseError::offset`.

use serde_json::{Map, Value};

/// Mirrors `class JsonException`.
#[derive(Debug, Clone, PartialEq)]
pub struct JsonError(pub String);

impl std::fmt::Display for JsonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for JsonError {}

pub type Result<T> = std::result::Result<T, JsonError>;

fn err(what: &str, msg: &str) -> JsonError {
    JsonError(format!("{what}: {msg}"))
}

/// Qt-semantics accessors: `QJsonObject["missing"]` yields an undefined
/// QJsonValue (no panic), while `serde_json::Map` indexing panics. These
/// helpers restore the Qt behavior for ports.
pub fn get_value<'a>(obj: &'a Map<String, Value>, key: &str) -> &'a Value {
    obj.get(key).unwrap_or(&Value::Null)
}

pub fn get_str<'a>(obj: &'a Map<String, Value>, key: &str) -> &'a str {
    get_value(obj, key).as_str().unwrap_or("")
}

pub fn get_bool(obj: &Map<String, Value>, key: &str) -> bool {
    get_value(obj, key).as_bool().unwrap_or(false)
}

/// Same Qt semantics, but for a `&Value` that holds an object (nested
/// access like `obj["links"]["websiteUrl"]`).
pub fn get_value_in<'a>(value: &'a Value, key: &str) -> &'a Value {
    value.get(key).unwrap_or(&Value::Null)
}

pub fn get_str_in<'a>(value: &'a Value, key: &str) -> &'a str {
    get_value_in(value, key).as_str().unwrap_or("")
}

pub fn get_bool_in(value: &Value, key: &str) -> bool {
    get_value_in(value, key).as_bool().unwrap_or(false)
}

/// Mirrors `QJsonDocument requireDocument(const QByteArray&, const QString&)`.
pub fn require_document(data: &[u8], what: &str) -> Result<Value> {
    serde_json::from_slice(data).map_err(|e| err(what, &format!("Error parsing JSON: {e}")))
}

/// Mirrors `QJsonObject requireObject(const QJsonDocument&, const QString&)`.
pub fn require_object<'a>(value: &'a Value, what: &str) -> Result<&'a Map<String, Value>> {
    value.as_object().ok_or_else(|| JsonError(format!("{what} is not an object")))
}

/// Mirrors `QJsonArray requireArray(const QJsonDocument&, const QString&)`.
pub fn require_array<'a>(value: &'a Value, what: &str) -> Result<&'a Vec<Value>> {
    value.as_array().ok_or_else(|| JsonError(format!("{what} is not an array")))
}

/// Mirrors `QJsonDocument parseUntilGarbage(...)` — parses the first JSON
/// value and reports the trailing garbage separately.
///
/// Returns `(value, garbage)`; `garbage` is empty when the input parsed fully.
pub fn parse_until_garbage(json: &str) -> Result<(Value, String)> {
    use serde_json::de::Deserializer;
    use serde_json::Value;
    let mut stream = Deserializer::from_str(json).into_iter::<Value>();
    let first = stream
        .next()
        .transpose()
        .map_err(|e| JsonError(format!("Error parsing JSON: {e}")))?
        .ok_or_else(|| JsonError("Error parsing JSON: empty input".into()))?;
    let offset = stream.byte_offset();
    Ok((first, json[offset..].to_string()))
}

/// Mirrors `QString requireIsType<QString>(...)`.
pub fn require_string<'a>(value: &'a Value, what: &str) -> Result<&'a str> {
    value.as_str().ok_or_else(|| JsonError(format!("{what} is not a string")))
}

/// Mirrors `bool requireIsType<bool>(...)`.
pub fn require_bool(value: &Value, what: &str) -> Result<bool> {
    value.as_bool().ok_or_else(|| JsonError(format!("{what} is not a bool")))
}

/// Mirrors `double requireIsType<double>(...)`.
pub fn require_double(value: &Value, what: &str) -> Result<f64> {
    value.as_f64().ok_or_else(|| JsonError(format!("{what} is not a double")))
}

/// Mirrors `int requireIsType<int>(...)`: the C++ routes through double and
/// rejects anything with a fractional part (`fmod(d, 1) != 0`).
pub fn require_integer(value: &Value, what: &str) -> Result<i64> {
    let d = require_double(value, what)?;
    if d % 1.0 != 0.0 {
        return Err(JsonError(format!("{what} is not an integer")));
    }
    Ok(d as i64)
}

/// Mirrors the `requireIsType<T>(parent, key, what)` template, including the
/// `__placeholder__` substitution so messages read `'key's parent does not
/// contain 'key'`.
pub fn require_in_object<'a>(
    parent: &'a Map<String, Value>,
    key: &str,
    what: &str,
) -> Result<&'a Value> {
    let local_what = what.replace("__placeholder__", &format!("'{key}'"));
    if !parent.contains_key(key) {
        return Err(JsonError(format!("{local_what}s parent does not contain {local_what}")));
    }
    Ok(&parent[key])
}

/// Mirrors `QList<T> requireIsArrayOf(const QJsonDocument&)`.
pub fn require_array_of_strings(value: &Value, what: &str) -> Result<Vec<String>> {
    let array = require_array(value, what)?;
    array.iter().map(|v| require_string(v, what).map(str::to_string)).collect()
}

/// Mirrors `QList<T> requireIsArrayOf(parent, key, what)`.
pub fn require_array_of_strings_in_object(
    parent: &Map<String, Value>,
    key: &str,
    what: &str,
) -> Result<Vec<String>> {
    let local_what = what.replace("__placeholder__", &format!("'{key}'"));
    let value = require_in_object(parent, key, what)?;
    require_array_of_strings(value, &local_what)
}

/// Mirrors `void writeString(QJsonObject&, key, value)` — skips empty values.
pub fn write_string(to: &mut Map<String, Value>, key: &str, value: &str) {
    if !value.is_empty() {
        to.insert(key.to_string(), Value::String(value.to_string()));
    }
}

/// Mirrors `void writeStringList(QJsonObject&, key, values)`.
pub fn write_string_list(to: &mut Map<String, Value>, key: &str, values: &[String]) {
    if !values.is_empty() {
        to.insert(
            key.to_string(),
            Value::Array(values.iter().map(|v| Value::String(v.clone())).collect()),
        );
    }
}

/// Mirrors `QStringList toStringList(const QString&)` — returns empty on any
/// parse/type failure, exactly like the C++.
pub fn to_string_list(json_string: &str) -> Vec<String> {
    let parsed: Value = match serde_json::from_str(json_string) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    require_array_of_strings(&parsed, "Document").unwrap_or_default()
}

/// Mirrors `QString fromStringList(const QStringList&)`.
pub fn from_string_list(list: &[String]) -> String {
    serde_json::to_string(&Value::Array(
        list.iter().map(|s| Value::String(s.clone())).collect(),
    ))
    .unwrap_or_default()
}

/// Mirrors `QVariantMap toMap(const QString&)`.
pub fn to_map(json_string: &str) -> Map<String, Value> {
    serde_json::from_str(json_string).unwrap_or_default()
}

/// Mirrors `QString fromMap(const QVariantMap&)`.
pub fn from_map(map: &Map<String, Value>) -> String {
    serde_json::to_string(map).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn require_document_parses_and_reports_errors() {
        assert!(require_document(br#"{"a":1}"#, "Doc").is_ok());
        assert!(require_document(b"not json", "Doc")
            .unwrap_err()
            .0
            .starts_with("Doc: Error parsing JSON: "));
    }

    #[test]
    fn object_and_array_guards() {
        let v: Value = serde_json::from_str("[1]").unwrap();
        assert_eq!(require_object(&v, "Document").unwrap_err().0, "Document is not an object");
        let v: Value = serde_json::from_str("{\"a\":1}").unwrap();
        assert_eq!(require_array(&v, "Document").unwrap_err().0, "Document is not an array");
    }

    #[test]
    fn typed_getters() {
        let v = json!({"s": "x", "b": true, "d": 1.5, "i": 7});
        let o = v.as_object().unwrap();
        assert_eq!(require_string(&o["s"], "Value").unwrap(), "x");
        assert!(require_bool(&o["b"], "Value").unwrap());
        assert_eq!(require_integer(&o["i"], "Value").unwrap(), 7);
        assert_eq!(
            require_integer(&o["d"], "Value").unwrap_err().0,
            "Value is not an integer"
        );
        assert_eq!(require_string(&o["b"], "Value").unwrap_err().0, "Value is not a string");
    }

    #[test]
    fn placeholder_message_matches_c_plus_plus() {
        let v = json!({});
        let o = v.as_object().unwrap();
        assert_eq!(
            require_in_object(o, "fileName", "__placeholder__").unwrap_err().0,
            "'fileName's parent does not contain 'fileName'"
        );
    }

    #[test]
    fn parse_until_garbage_splits_stream() {
        let (value, garbage) = parse_until_garbage("{\"a\":1} trailing stuff").unwrap();
        assert_eq!(value, json!({"a": 1}));
        assert_eq!(garbage, " trailing stuff");
        let (value, garbage) = parse_until_garbage("[1,2]").unwrap();
        assert_eq!(value, json!([1, 2]));
        assert_eq!(garbage, "");
    }

    #[test]
    fn write_helpers_skip_empty() {
        let mut o = Map::new();
        write_string(&mut o, "keep", "v");
        write_string(&mut o, "skip", "");
        write_string_list(&mut o, "list", &["a".into(), "b".into()]);
        write_string_list(&mut o, "nolist", &[]);
        assert_eq!(o.len(), 2);
        assert_eq!(o["list"], json!(["a", "b"]));
    }

    #[test]
    fn settings_roundtrip() {
        let list = vec!["a".to_string(), "b".to_string()];
        assert_eq!(to_string_list(&from_string_list(&list)), list);
        // malformed input -> empty, like the C++
        assert!(to_string_list("garbage").is_empty());
        assert!(to_string_list("{\"not\":\"array\"}").is_empty());

        let mut map = Map::new();
        map.insert("k".into(), json!(42));
        assert_eq!(to_map(&from_map(&map)), map);
    }
}
