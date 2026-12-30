//! Keyboard state machine: shift/caps-lock, composing word, undo stack, and layout mode.

use crate::layout::{KeyCode, LayoutMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShiftState {
    Off,
    Shifted,
    CapsLock,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyOutput {
    CommitText(String),
    Backspace,
    SubmitAction,
    RedrawLayout,
    NoOp,
}

#[derive(Debug, Clone)]
pub struct KeyboardState {
    pub layout_mode: LayoutMode,
    pub shift: ShiftState,
    pub composing_word: String,
    undo_stack: Vec<String>,
}

impl Default for KeyboardState {
    fn default() -> Self {
        Self::new()
    }
}

impl KeyboardState {
    pub fn new() -> Self {
        Self {
            layout_mode: LayoutMode::Letters,
            shift: ShiftState::Shifted,
            composing_word: String::new(),
            undo_stack: Vec::new(),
        }
    }

    pub fn is_uppercase(&self) -> bool {
        matches!(self.shift, ShiftState::Shifted | ShiftState::CapsLock)
    }

    pub fn is_shift_active(&self) -> bool {
        self.is_uppercase()
    }

    pub fn handle_key(&mut self, code: KeyCode) -> KeyOutput {
        match code {
            KeyCode::Char(ch) => {
                let text = ch.to_string();
                if ch.is_alphabetic() {
                    self.composing_word.push(ch);
                    if self.shift == ShiftState::Shifted {
                        self.shift = ShiftState::Off;
                    }
                } else {
                    self.composing_word.clear();
                }
                self.undo_stack.push(text.clone());
                KeyOutput::CommitText(text)
            }
            KeyCode::Space => {
                self.composing_word.clear();
                self.undo_stack.push(" ".to_string());
                KeyOutput::CommitText(" ".to_string())
            }
            KeyCode::Period => {
                self.composing_word.clear();
                self.shift = ShiftState::Shifted;
                self.undo_stack.push(".".to_string());
                KeyOutput::CommitText(".".to_string())
            }
            KeyCode::EmojiComma => {
                self.composing_word.clear();
                self.undo_stack.push(",".to_string());
                KeyOutput::CommitText(",".to_string())
            }
            KeyCode::Backspace => {
                self.composing_word.pop();
                KeyOutput::Backspace
            }
            KeyCode::Shift => {
                self.shift = match self.shift {
                    ShiftState::Off => ShiftState::Shifted,
                    ShiftState::Shifted => ShiftState::CapsLock,
                    ShiftState::CapsLock => ShiftState::Off,
                };
                KeyOutput::RedrawLayout
            }
            KeyCode::SymbolsToggle => {
                self.layout_mode = match self.layout_mode {
                    LayoutMode::Letters => LayoutMode::Symbols,
                    LayoutMode::Symbols | LayoutMode::ExtendedSymbols => LayoutMode::Letters,
                };
                self.composing_word.clear();
                KeyOutput::RedrawLayout
            }
            KeyCode::ExtendedSymbolsToggle => {
                self.layout_mode = match self.layout_mode {
                    LayoutMode::Symbols => LayoutMode::ExtendedSymbols,
                    LayoutMode::ExtendedSymbols => LayoutMode::Symbols,
                    LayoutMode::Letters => LayoutMode::Symbols,
                };
                KeyOutput::RedrawLayout
            }
            KeyCode::Action => {
                self.composing_word.clear();
                KeyOutput::SubmitAction
            }
        }
    }

    pub fn accept_suggestion(&mut self, word: &str) -> String {
        let mut commit = String::with_capacity(word.len() + 1);
        if self.is_uppercase() {
            let mut chars = word.chars();
            if let Some(first) = chars.next() {
                commit.push(first.to_ascii_uppercase());
                commit.push_str(chars.as_str());
            }
            if self.shift == ShiftState::Shifted {
                self.shift = ShiftState::Off;
            }
        } else {
            commit.push_str(word);
        }
        commit.push(' ');
        self.composing_word.clear();
        commit
    }

    pub fn pop_undo(&mut self) -> Option<String> {
        self.undo_stack.pop()
    }
}
