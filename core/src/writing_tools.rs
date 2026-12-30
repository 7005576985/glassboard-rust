//! AI Writing Tools module ported from PixelBoard's
//! `GboardAiWritingToolsSettings` and `GboardAiWritingToolsVoiceCommandPolicy`.

const REQUIRED_VOICE_COMMAND_LANGS: &[&str] = &["de", "es", "fr", "it", "ja"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InferenceBackend {
    GboardServer,
    PrivateInferenceAiCore,
    PrivateInferenceAstrea,
}

impl InferenceBackend {
    pub fn as_str(&self) -> &'static str {
        match self {
            InferenceBackend::GboardServer => "GBOARD_SERVER",
            InferenceBackend::PrivateInferenceAiCore => "PRIVATE_INFERENCE_AICORE",
            InferenceBackend::PrivateInferenceAstrea => "PRIVATE_INFERENCE_ASTREA",
        }
    }

    pub fn from_str(raw: &str) -> Self {
        match raw {
            "PRIVATE_INFERENCE_AICORE" => InferenceBackend::PrivateInferenceAiCore,
            "PRIVATE_INFERENCE_ASTREA" => InferenceBackend::PrivateInferenceAstrea,
            _ => InferenceBackend::GboardServer,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WritingTone {
    Proofread,
    Professional,
    Casual,
    Concise,
    Emotive,
}

impl WritingTone {
    pub fn from_id(id: u8) -> Self {
        match id {
            1 => WritingTone::Professional,
            2 => WritingTone::Casual,
            3 => WritingTone::Concise,
            4 => WritingTone::Emotive,
            _ => WritingTone::Proofread,
        }
    }

    pub fn instruction(&self) -> &'static str {
        match self {
            WritingTone::Proofread => "Fix spelling, grammar, and punctuation without changing meaning.",
            WritingTone::Professional => "Rewrite in a clear, polite, professional tone.",
            WritingTone::Casual => "Rewrite in a relaxed, friendly, casual tone.",
            WritingTone::Concise => "Rewrite more concisely while keeping the key point.",
            WritingTone::Emotive => "Rewrite with warmer, more expressive tone.",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WritingToolsConfig {
    pub enabled: bool,
    pub all_keyboards: bool,
    pub backend: InferenceBackend,
    pub voice_command_languages: Vec<String>,
}

impl Default for WritingToolsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            all_keyboards: true,
            backend: InferenceBackend::GboardServer,
            voice_command_languages: merge_required_languages(&[]),
        }
    }
}

impl WritingToolsConfig {
    pub fn build_prompt(&self, tone: WritingTone, text: &str) -> String {
        format!("{}\n\n{}", tone.instruction(), text.trim())
    }

    pub fn to_json(&self) -> String {
        let langs = self
            .voice_command_languages
            .iter()
            .map(|l| format!("\"{}\"", l))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"enabled\":{},\"allKeyboards\":{},\"backend\":\"{}\",\"voiceCommandLanguages\":[{}]}}",
            self.enabled,
            self.all_keyboards,
            self.backend.as_str(),
            langs
        )
    }
}

/// Ensures PixelBoard's required voice command languages (`de`, `es`, `fr`, `it`, `ja`)
/// are always present alongside any caller-supplied list.
pub fn merge_required_languages(original: &[String]) -> Vec<String> {
    let mut merged = original.to_vec();
    for &lang in REQUIRED_VOICE_COMMAND_LANGS {
        if !merged.iter().any(|l| l == lang) {
            merged.push(lang.to_string());
        }
    }
    merged
}

/// Fast local fallback proofread pass (collapses extra spaces, capitalizes start,
/// fixes standalone `i`, ensures terminal punctuation).
pub fn quick_local_proofread(text: &str) -> String {
    let tokens: Vec<String> = text
        .split_whitespace()
        .map(|tok| {
            if tok == "i" {
                "I".to_string()
            } else {
                tok.to_string()
            }
        })
        .collect();
    let mut out = tokens.join(" ");
    if let Some(first) = out.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    if !out.is_empty() && !out.ends_with(['.', '!', '?']) {
        out.push('.');
    }
    out
}
