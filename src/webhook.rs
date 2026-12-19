use crate::error::Result;
use crate::types::Update;

/// Parses a webhook request body into an [`Update`].
pub fn parse_update(body: &[u8]) -> Result<Update> {
    Ok(serde_json::from_slice(body)?)
}

/// Parses a webhook request body (UTF-8 JSON) into an [`Update`].
pub fn parse_update_str(body: &str) -> Result<Update> {
    Ok(serde_json::from_str(body)?)
}

/// Constant-time check for the `X-Telegram-Bot-Api-Secret-Token` header
/// against the secret configured with `setWebhook`.
pub fn verify_secret(header_value: Option<&str>, expected: &str) -> bool {
    let Some(header) = header_value else {
        return false;
    };
    if expected.is_empty() || header.len() != expected.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (a, b) in header.bytes().zip(expected.bytes()) {
        diff |= a ^ b;
    }
    diff == 0
}
