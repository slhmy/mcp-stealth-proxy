//! JSON utilities

use serde::de::DeserializeOwned;

/// Parse JSON from bytes
pub fn parse_json<T: DeserializeOwned>(json: &[u8]) -> serde_json::Result<T> {
    serde_json::from_slice(json)
}

/// Safe JSON value extraction helpers
pub mod value {
    use serde_json::Value;

    pub fn get_str<'a>(value: &'a Value, path: &[&str]) -> Option<&'a str> {
        let mut current = value;
        for key in path {
            current = current.get(key)?;
        }
        current.as_str()
    }

    pub fn get_u64(value: &Value, path: &[&str]) -> Option<u64> {
        let mut current = value;
        for key in path {
            current = current.get(key)?;
        }
        current.as_u64()
    }
}