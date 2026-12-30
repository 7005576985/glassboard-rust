//! Zero-dependency Gemini API request builder and response parser.
//!
//! No API keys are ever stored in this crate; callers supply their own key
//! securely at runtime on Android (e.g. `local.properties` / `BuildConfig` /
//! EncryptedSharedPreferences).

pub const DEFAULT_GEMINI_MODEL: &str = "gemini-2.5-flash";

/// Escapes a string for embedding inside a JSON string literal.
pub fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Builds the Gemini `generateContent` JSON request body for Rambler cleanup
/// or AI Writing Tools tone rewriting / proofreading.
pub fn build_gemini_request_json(system_instruction: &str, user_text: &str) -> String {
    let escaped_sys = json_escape(system_instruction.trim());
    let escaped_user = json_escape(user_text.trim());
    format!(
        "{{\"system_instruction\":{{\"parts\":[{{\"text\":\"{}\"}}]}},\"contents\":[{{\"role\":\"user\",\"parts\":[{{\"text\":\"{}\"}}]}}],\"generationConfig\":{{\"temperature\":0.2,\"maxOutputTokens\":512}}}}",
        escaped_sys, escaped_user
    )
}

/// Builds the HTTPS endpoint URL for a given Gemini model name.
pub fn gemini_endpoint_url(model: &str) -> String {
    let clean = if model.trim().is_empty() {
        DEFAULT_GEMINI_MODEL
    } else {
        model.trim()
    };
    format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
        clean
    )
}

/// Extracts the first generated text value from a Gemini `generateContent` JSON
/// response without pulling in a full JSON parser dependency.
pub fn extract_gemini_text(response_json: &str) -> Option<String> {
    let needle = "\"text\"";
    let key_pos = response_json.find(needle)?;
    let after_key = &response_json[key_pos + needle.len()..];
    let colon_pos = after_key.find(':')?;
    let after_colon = after_key[colon_pos + 1..].trim_start();
    if !after_colon.starts_with('"') {
        return None;
    }

    let mut chars = after_colon[1..].chars();
    let mut out = String::new();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                if let Some(esc) = chars.next() {
                    match esc {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        '/' => out.push('/'),
                        other => out.push(other),
                    }
                }
            }
            '"' => return Some(out.trim().to_string()),
            other => out.push(other),
        }
    }
    None
}
