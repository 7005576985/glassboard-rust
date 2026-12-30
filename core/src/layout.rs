//! Gboard-inspired keyboard layouts (QWERTY, Symbols, Extended Symbols).
//! No Rambler voice dictation or AI Writing Tools keys are included.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutMode {
    Letters,
    Symbols,
    ExtendedSymbols,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyRole {
    Letter,
    Utility,
    Shift,
    Symbols,
    Space,
    Action,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyCode {
    Char(char),
    Shift,
    Backspace,
    SymbolsToggle,
    ExtendedSymbolsToggle,
    EmojiComma,
    Space,
    Period,
    Action,
}

#[derive(Debug, Clone, PartialEq)]
pub struct KeyDef {
    pub label: String,
    pub hint: Option<char>,
    pub weight: f32,
    pub role: KeyRole,
    pub code: KeyCode,
}

impl KeyDef {
    fn letter(ch: char, hint: Option<char>, uppercase: bool) -> Self {
        let display = if uppercase {
            ch.to_ascii_uppercase()
        } else {
            ch.to_ascii_lowercase()
        };
        Self {
            label: display.to_string(),
            hint,
            weight: 1.0,
            role: KeyRole::Letter,
            code: KeyCode::Char(display),
        }
    }

    fn symbol(label: &'static str, ch: char) -> Self {
        Self {
            label: label.to_string(),
            hint: None,
            weight: 1.0,
            role: KeyRole::Letter,
            code: KeyCode::Char(ch),
        }
    }
}

/// Builds the 4-row keyboard layout matching the reference Gboard/PixelBoard grid.
pub fn build_layout(mode: LayoutMode, uppercase: bool) -> Vec<Vec<KeyDef>> {
    match mode {
        LayoutMode::Letters => vec![
            vec![
                KeyDef::letter('q', Some('1'), uppercase),
                KeyDef::letter('w', Some('2'), uppercase),
                KeyDef::letter('e', Some('3'), uppercase),
                KeyDef::letter('r', Some('4'), uppercase),
                KeyDef::letter('t', Some('5'), uppercase),
                KeyDef::letter('y', Some('6'), uppercase),
                KeyDef::letter('u', Some('7'), uppercase),
                KeyDef::letter('i', Some('8'), uppercase),
                KeyDef::letter('o', Some('9'), uppercase),
                KeyDef::letter('p', Some('0'), uppercase),
            ],
            vec![
                KeyDef::letter('a', None, uppercase),
                KeyDef::letter('s', None, uppercase),
                KeyDef::letter('d', None, uppercase),
                KeyDef::letter('f', None, uppercase),
                KeyDef::letter('g', None, uppercase),
                KeyDef::letter('h', None, uppercase),
                KeyDef::letter('j', None, uppercase),
                KeyDef::letter('k', None, uppercase),
                KeyDef::letter('l', None, uppercase),
            ],
            vec![
                KeyDef {
                    label: "SHIFT".to_string(),
                    hint: None,
                    weight: 1.45,
                    role: KeyRole::Shift,
                    code: KeyCode::Shift,
                },
                KeyDef::letter('z', None, uppercase),
                KeyDef::letter('x', None, uppercase),
                KeyDef::letter('c', None, uppercase),
                KeyDef::letter('v', None, uppercase),
                KeyDef::letter('b', None, uppercase),
                KeyDef::letter('n', None, uppercase),
                KeyDef::letter('m', None, uppercase),
                KeyDef {
                    label: "DEL".to_string(),
                    hint: None,
                    weight: 1.45,
                    role: KeyRole::Utility,
                    code: KeyCode::Backspace,
                },
            ],
            vec![
                KeyDef {
                    label: "?123".to_string(),
                    hint: None,
                    weight: 1.5,
                    role: KeyRole::Symbols,
                    code: KeyCode::SymbolsToggle,
                },
                KeyDef {
                    label: ",".to_string(),
                    hint: Some('☺'),
                    weight: 1.0,
                    role: KeyRole::Utility,
                    code: KeyCode::EmojiComma,
                },
                KeyDef {
                    label: "".to_string(),
                    hint: None,
                    weight: 4.5,
                    role: KeyRole::Space,
                    code: KeyCode::Space,
                },
                KeyDef {
                    label: ".".to_string(),
                    hint: None,
                    weight: 1.0,
                    role: KeyRole::Utility,
                    code: KeyCode::Period,
                },
                KeyDef {
                    label: "SEARCH".to_string(),
                    hint: None,
                    weight: 1.5,
                    role: KeyRole::Action,
                    code: KeyCode::Action,
                },
            ],
        ],
        LayoutMode::Symbols => vec![
            vec![
                KeyDef::symbol("1", '1'),
                KeyDef::symbol("2", '2'),
                KeyDef::symbol("3", '3'),
                KeyDef::symbol("4", '4'),
                KeyDef::symbol("5", '5'),
                KeyDef::symbol("6", '6'),
                KeyDef::symbol("7", '7'),
                KeyDef::symbol("8", '8'),
                KeyDef::symbol("9", '9'),
                KeyDef::symbol("0", '0'),
            ],
            vec![
                KeyDef::symbol("@", '@'),
                KeyDef::symbol("#", '#'),
                KeyDef::symbol("$", '$'),
                KeyDef::symbol("_", '_'),
                KeyDef::symbol("&", '&'),
                KeyDef::symbol("-", '-'),
                KeyDef::symbol("+", '+'),
                KeyDef::symbol("(", '('),
                KeyDef::symbol(")", ')'),
            ],
            vec![
                KeyDef {
                    label: "=\\<".to_string(),
                    hint: None,
                    weight: 1.45,
                    role: KeyRole::Utility,
                    code: KeyCode::ExtendedSymbolsToggle,
                },
                KeyDef::symbol("*", '*'),
                KeyDef::symbol("\"", '"'),
                KeyDef::symbol("'", '\''),
                KeyDef::symbol(":", ':'),
                KeyDef::symbol(";", ';'),
                KeyDef::symbol("!", '!'),
                KeyDef::symbol("?", '?'),
                KeyDef {
                    label: "DEL".to_string(),
                    hint: None,
                    weight: 1.45,
                    role: KeyRole::Utility,
                    code: KeyCode::Backspace,
                },
            ],
            bottom_row("ABC"),
        ],
        LayoutMode::ExtendedSymbols => vec![
            vec![
                KeyDef::symbol("~", '~'),
                KeyDef::symbol("`", '`'),
                KeyDef::symbol("|", '|'),
                KeyDef::symbol("•", '•'),
                KeyDef::symbol("√", '√'),
                KeyDef::symbol("π", 'π'),
                KeyDef::symbol("÷", '÷'),
                KeyDef::symbol("×", '×'),
                KeyDef::symbol("§", '§'),
                KeyDef::symbol("Δ", 'Δ'),
            ],
            vec![
                KeyDef::symbol("£", '£'),
                KeyDef::symbol("€", '€'),
                KeyDef::symbol("¥", '¥'),
                KeyDef::symbol("^", '^'),
                KeyDef::symbol("°", '°'),
                KeyDef::symbol("=", '='),
                KeyDef::symbol("{", '{'),
                KeyDef::symbol("}", '}'),
                KeyDef::symbol("\\", '\\'),
            ],
            vec![
                KeyDef {
                    label: "?123".to_string(),
                    hint: None,
                    weight: 1.45,
                    role: KeyRole::Utility,
                    code: KeyCode::ExtendedSymbolsToggle,
                },
                KeyDef::symbol("%", '%'),
                KeyDef::symbol("©", '©'),
                KeyDef::symbol("®", '®'),
                KeyDef::symbol("™", '™'),
                KeyDef::symbol("✓", '✓'),
                KeyDef::symbol("[", '['),
                KeyDef::symbol("]", ']'),
                KeyDef {
                    label: "DEL".to_string(),
                    hint: None,
                    weight: 1.45,
                    role: KeyRole::Utility,
                    code: KeyCode::Backspace,
                },
            ],
            bottom_row("ABC"),
        ],
    }
}

fn bottom_row(toggle_label: &'static str) -> Vec<KeyDef> {
    vec![
        KeyDef {
            label: toggle_label.to_string(),
            hint: None,
            weight: 1.5,
            role: KeyRole::Symbols,
            code: KeyCode::SymbolsToggle,
        },
        KeyDef {
            label: ",".to_string(),
            hint: Some('☺'),
            weight: 1.0,
            role: KeyRole::Utility,
            code: KeyCode::EmojiComma,
        },
        KeyDef {
            label: "".to_string(),
            hint: None,
            weight: 4.5,
            role: KeyRole::Space,
            code: KeyCode::Space,
        },
        KeyDef {
            label: ".".to_string(),
            hint: None,
            weight: 1.0,
            role: KeyRole::Utility,
            code: KeyCode::Period,
        },
        KeyDef {
            label: "SEARCH".to_string(),
            hint: None,
            weight: 1.5,
            role: KeyRole::Action,
            code: KeyCode::Action,
        },
    ]
}
