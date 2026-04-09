//! SSE stream handling

use futures_util::Stream;
use std::pin::Pin;

pub type ByteStream = Pin<Box<dyn Stream<Item = Result<Vec<u8>, reqwest::Error>> + Send>>;

/// Create SSE formatted bytes
pub fn format_sse_event(data: &str) -> Vec<u8> {
    format!("data: {}\n\n", data).into_bytes()
}

/// Parse SSE event from bytes
pub fn parse_sse_event(bytes: &[u8]) -> Option<&str> {
    if bytes.len() < 6 {
        return None;
    }
    // Find "data: " prefix
    if &bytes[0..6] == b"data: " {
        let end = memchr::memchr(b'\n', bytes)?;
        Some(std::str::from_utf8(&bytes[6..end]).ok()?)
    } else {
        None
    }
}