//! Rambler natural voice typing module ported from PixelBoard's
//! `GboardRamblerSettings`.

pub const STRICT_VERBATIM_INSTRUCTION: &str =
    "Transcribe strictly verbatim word-for-word as spoken. Preserve exact wording, repetitions, filler words, and sentence structure. Do not summarize, condense, rephrase, paraphrase, or omit details.";

pub const NATURAL_CLEANUP_INSTRUCTION: &str =
    "Clean up stutters, filler words (um, uh, ah), and self-corrections while preserving the speaker's intended meaning and adding natural punctuation.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DictationMode {
    Standard,
    Rambler,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RamblerConfig {
    pub enabled: bool,
    pub mode: DictationMode,
    pub indic_native_script: bool,
    pub verbatim_mode: bool,
    pub custom_instruction: String,
}

impl Default for RamblerConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            mode: DictationMode::Rambler,
            indic_native_script: true,
            verbatim_mode: false,
            custom_instruction: String::new(),
        }
    }
}

impl RamblerConfig {
    /// Returns the active instruction string sent to the dictation backend.
    pub fn effective_instruction(&self) -> &str {
        if self.verbatim_mode {
            STRICT_VERBATIM_INSTRUCTION
        } else if !self.custom_instruction.trim().is_empty() {
            self.custom_instruction.trim()
        } else {
            NATURAL_CLEANUP_INSTRUCTION
        }
    }

    /// Performs fast, local Rambler-style transcript cleanup when `verbatim_mode`
    /// is off (removes filler words and consecutive duplicate words, capitalizes
    /// the first letter, and adds trailing punctuation if missing).
    pub fn cleanup_transcript(&self, raw: &str) -> String {
        let trimmed = raw.trim();
        if trimmed.is_empty() || self.verbatim_mode || self.mode != DictationMode::Rambler {
            return trimmed.to_string();
        }

        let mut cleaned: Vec<String> = Vec::new();
        for token in trimmed.split_whitespace() {
            let bare = token
                .trim_matches(|c: char| matches!(c, ',' | '.' | '!' | '?'))
                .to_ascii_lowercase();
            if matches!(bare.as_str(), "um" | "uh" | "ah" | "er" | "erm") {
                continue;
            }
            if let Some(prev) = cleaned.last() {
                let prev_bare = prev
                    .trim_matches(|c: char| matches!(c, ',' | '.' | '!' | '?'))
                    .to_ascii_lowercase();
                if prev_bare == bare && !bare.is_empty() {
                    continue;
                }
            }
            cleaned.push(token.to_string());
        }

        let mut result = cleaned.join(" ");
        if let Some(first) = result.get_mut(0..1) {
            first.make_ascii_uppercase();
        }
        if !result.is_empty() && !result.ends_with(['.', '!', '?']) {
            result.push('.');
        }
        result
    }

    pub fn to_json(&self) -> String {
        let mode_str = match self.mode {
            DictationMode::Standard => "STANDARD",
            DictationMode::Rambler => "RAMBLER",
        };
        let escaped_custom = self.custom_instruction.replace('\\', "\\\\").replace('"', "\\\"");
        format!(
            "{{\"enabled\":{},\"mode\":\"{}\",\"indicNativeScript\":{},\"verbatimMode\":{},\"customInstruction\":\"{}\"}}",
            self.enabled, mode_str, self.indic_native_script, self.verbatim_mode, escaped_custom
        )
    }
}
