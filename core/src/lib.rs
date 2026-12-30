//! GlassBoard Core — Rust keyboard engine with PixelBoard's Rambler dictation,
//! AI Writing Tools, clipboard history, and glassmorphism UI design tokens.

pub mod ai_client;
pub mod clipboard;
pub mod ffi;
pub mod layout;
pub mod rambler;
pub mod state;
pub mod suggestions;
pub mod theme;
pub mod writing_tools;

use clipboard::ClipboardHistory;
use layout::{build_layout, KeyCode, KeyDef};
use rambler::RamblerConfig;
use state::{KeyOutput, KeyboardState};
use theme::GlassTheme;
use writing_tools::WritingToolsConfig;

/// Primary facade combining state, layouts, offline suggestions, clipboard
/// history, Rambler voice dictation, AI Writing Tools, and glassmorphism tokens.
#[derive(Debug, Clone)]
pub struct GlassBoardEngine {
    pub state: KeyboardState,
    pub clipboard: ClipboardHistory,
    pub theme: GlassTheme,
    pub rambler: RamblerConfig,
    pub writing_tools: WritingToolsConfig,
}

impl Default for GlassBoardEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl GlassBoardEngine {
    pub fn new() -> Self {
        Self {
            state: KeyboardState::new(),
            clipboard: ClipboardHistory::default(),
            theme: GlassTheme::dark_blue_glass(),
            rambler: RamblerConfig::default(),
            writing_tools: WritingToolsConfig::default(),
        }
    }

    pub fn current_layout(&self) -> Vec<Vec<KeyDef>> {
        build_layout(self.state.layout_mode, self.state.is_uppercase())
    }

    pub fn press_key(&mut self, code: KeyCode) -> KeyOutput {
        self.state.handle_key(code)
    }

    pub fn suggestions(&self, limit: usize) -> Vec<&'static str> {
        suggestions::suggest_prefix(&self.state.composing_word, limit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use layout::LayoutMode;
    use state::ShiftState;
    use std::ffi::{CStr, CString};

    #[test]
    fn shift_cycles_and_auto_unshifts_after_letter() {
        let mut engine = GlassBoardEngine::new();
        assert_eq!(engine.state.shift, ShiftState::Shifted);

        assert_eq!(
            engine.press_key(KeyCode::Char('H')),
            KeyOutput::CommitText("H".to_string())
        );
        assert_eq!(engine.state.shift, ShiftState::Off);

        engine.press_key(KeyCode::Shift);
        assert_eq!(engine.state.shift, ShiftState::Shifted);
        engine.press_key(KeyCode::Shift);
        assert_eq!(engine.state.shift, ShiftState::CapsLock);
        engine.press_key(KeyCode::Shift);
        assert_eq!(engine.state.shift, ShiftState::Off);
    }

    #[test]
    fn layout_switches_cleanly_without_ai_or_rambler_keys() {
        let mut engine = GlassBoardEngine::new();
        let letters = engine.current_layout();
        assert_eq!(letters.len(), 4);
        assert_eq!(letters[0].len(), 10);
        assert_eq!(letters[0][0].hint, Some('1'));

        // Verify no Rambler or AI keys appear anywhere.
        for row in &letters {
            for key in row {
                let lower = key.label.to_ascii_lowercase();
                assert!(!lower.contains("rambler"));
                assert!(!lower.contains("gemini"));
                assert!(!lower.contains("ai"));
            }
        }

        engine.press_key(KeyCode::SymbolsToggle);
        assert_eq!(engine.state.layout_mode, LayoutMode::Symbols);
        engine.press_key(KeyCode::ExtendedSymbolsToggle);
        assert_eq!(engine.state.layout_mode, LayoutMode::ExtendedSymbols);
        engine.press_key(KeyCode::SymbolsToggle);
        assert_eq!(engine.state.layout_mode, LayoutMode::Letters);
    }

    #[test]
    fn offline_suggestions_match_prefix() {
        let mut engine = GlassBoardEngine::new();
        engine.press_key(KeyCode::Char('g'));
        engine.press_key(KeyCode::Char('l'));
        engine.press_key(KeyCode::Char('a'));
        let list = engine.suggestions(3);
        assert!(list.contains(&"glass"));
        assert!(list.contains(&"glassmorphism"));
    }

    #[test]
    fn clipboard_preserves_pinned_items_on_clear_unpinned() {
        let mut engine = GlassBoardEngine::new();
        let pinned_id = engine.clipboard.push("keep me");
        engine.clipboard.push("drop me");
        assert!(engine.clipboard.toggle_pin(pinned_id));
        engine.clipboard.clear_unpinned();
        assert_eq!(engine.clipboard.items().len(), 1);
        assert_eq!(engine.clipboard.items()[0].text, "keep me");
        engine.clipboard.clear_all();
        assert!(engine.clipboard.items().is_empty());
    }

    #[test]
    fn theme_json_exports_glassmorphism_tokens() {
        let engine = GlassBoardEngine::new();
        let json = engine.theme.to_json();
        assert!(json.contains("\"backdropBlurRadiusDp\":22"));
        assert!(json.contains("\"keyCornerDp\":12"));
        assert!(json.contains("\"spaceCornerDp\":14"));
    }

    #[test]
    fn ffi_roundtrip_commits_and_reports_shift() {
        unsafe {
            let ptr = ffi::glassboard_engine_new();
            assert!(!ptr.is_null());
            assert!(ffi::glassboard_is_shift_active(ptr));

            let key = CString::new("G").unwrap();
            let res_ptr = ffi::glassboard_press_key(ptr, key.as_ptr());
            let res = CStr::from_ptr(res_ptr).to_str().unwrap();
            assert_eq!(res, "COMMIT:G");
            ffi::glassboard_string_free(res_ptr);
            assert!(!ffi::glassboard_is_shift_active(ptr));

            let theme_ptr = ffi::glassboard_theme_json(ptr);
            let theme_json = CStr::from_ptr(theme_ptr).to_str().unwrap();
            assert!(theme_json.contains("backdropTop"));
            ffi::glassboard_string_free(theme_ptr);

            ffi::glassboard_engine_free(ptr);
        }
    }

    #[test]
    fn rambler_cleans_fillers_and_respects_verbatim_mode() {
        let mut engine = GlassBoardEngine::new();
        assert_eq!(
            engine.rambler.cleanup_transcript("um hello hello uh world"),
            "Hello world."
        );
        engine.rambler.verbatim_mode = true;
        assert_eq!(
            engine.rambler.cleanup_transcript("um hello hello uh world"),
            "um hello hello uh world"
        );
        assert_eq!(
            engine.rambler.effective_instruction(),
            rambler::STRICT_VERBATIM_INSTRUCTION
        );
    }

    #[test]
    fn writing_tools_builds_prompts_and_merges_required_languages() {
        let engine = GlassBoardEngine::new();
        let langs = writing_tools::merge_required_languages(&["en".to_string()]);
        assert!(langs.contains(&"en".to_string()));
        assert!(langs.contains(&"ja".to_string()));

        let prompt = engine
            .writing_tools
            .build_prompt(writing_tools::WritingTone::Concise, "  please shorten this ");
        assert!(prompt.contains("concisely"));
        assert!(prompt.contains("please shorten this"));

        assert_eq!(
            writing_tools::quick_local_proofread("i   think  this works"),
            "I think this works."
        );
    }

    #[test]
    fn ffi_exposes_rambler_and_writing_tools() {
        unsafe {
            let ptr = ffi::glassboard_engine_new();
            let raw = CString::new("uh test test message").unwrap();
            let cleaned_ptr = ffi::glassboard_rambler_cleanup(ptr, raw.as_ptr());
            assert_eq!(CStr::from_ptr(cleaned_ptr).to_str().unwrap(), "Test message.");
            ffi::glassboard_string_free(cleaned_ptr);

            assert!(ffi::glassboard_rambler_toggle_verbatim(ptr));
            let verbatim_ptr = ffi::glassboard_rambler_cleanup(ptr, raw.as_ptr());
            assert_eq!(
                CStr::from_ptr(verbatim_ptr).to_str().unwrap(),
                "uh test test message"
            );
            ffi::glassboard_string_free(verbatim_ptr);

            let wt_cfg_ptr = ffi::glassboard_writing_tools_config_json(ptr);
            assert!(CStr::from_ptr(wt_cfg_ptr)
                .to_str()
                .unwrap()
                .contains("GBOARD_SERVER"));
            ffi::glassboard_string_free(wt_cfg_ptr);

            ffi::glassboard_engine_free(ptr);
        }
    }

    #[test]
    fn gemini_request_and_response_roundtrip() {
        let req = ai_client::build_gemini_request_json(
            "Fix grammar only.",
            "hello \"world\"\nline two",
        );
        assert!(req.contains("Fix grammar only."));
        assert!(req.contains("hello \\\"world\\\"\\nline two"));

        let sample_response =
            r#"{"candidates":[{"content":{"parts":[{"text":"Hello, world.\nLine two."}]}}]}"#;
        assert_eq!(
            ai_client::extract_gemini_text(sample_response),
            Some("Hello, world.\nLine two.".to_string())
        );
    }
}
