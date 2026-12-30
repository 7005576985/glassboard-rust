//! Zero-dependency C-ABI bridge used by Android JNI (`libglassboard_core.so`).

use std::ffi::{CStr, CString};
use std::os::raw::c_char;

use crate::layout::KeyCode;
use crate::state::KeyOutput;
use crate::GlassBoardEngine;

#[no_mangle]
pub extern "C" fn glassboard_engine_new() -> *mut GlassBoardEngine {
    Box::into_raw(Box::new(GlassBoardEngine::new()))
}

#[no_mangle]
pub unsafe extern "C" fn glassboard_engine_free(ptr: *mut GlassBoardEngine) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr));
    }
}

#[no_mangle]
pub unsafe extern "C" fn glassboard_theme_json(ptr: *const GlassBoardEngine) -> *mut c_char {
    if ptr.is_null() {
        return std::ptr::null_mut();
    }
    let json = (*ptr).theme.to_json();
    CString::new(json).map(CString::into_raw).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn glassboard_suggestions_json(
    ptr: *const GlassBoardEngine,
    limit: usize,
) -> *mut c_char {
    if ptr.is_null() {
        return std::ptr::null_mut();
    }
    let suggestions = (*ptr).suggestions(limit);
    let mut out = String::from("[");
    for (i, word) in suggestions.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push('"');
        out.push_str(word);
        out.push('"');
    }
    out.push(']');
    CString::new(out).map(CString::into_raw).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn glassboard_press_key(
    ptr: *mut GlassBoardEngine,
    key_id: *const c_char,
) -> *mut c_char {
    if ptr.is_null() || key_id.is_null() {
        return std::ptr::null_mut();
    }
    let key_str = match CStr::from_ptr(key_id).to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    let code = match key_str {
        "SHIFT" => KeyCode::Shift,
        "DEL" => KeyCode::Backspace,
        "SYMBOLS" => KeyCode::SymbolsToggle,
        "EXT_SYMBOLS" => KeyCode::ExtendedSymbolsToggle,
        "COMMA" => KeyCode::EmojiComma,
        "SPACE" => KeyCode::Space,
        "PERIOD" => KeyCode::Period,
        "ACTION" => KeyCode::Action,
        other => match other.chars().next() {
            Some(ch) => KeyCode::Char(ch),
            None => return std::ptr::null_mut(),
        },
    };
    let response = match (*ptr).press_key(code) {
        KeyOutput::CommitText(text) => format!("COMMIT:{}", text),
        KeyOutput::Backspace => "BACKSPACE".to_string(),
        KeyOutput::SubmitAction => "ACTION".to_string(),
        KeyOutput::RedrawLayout => "REDRAW".to_string(),
        KeyOutput::NoOp => "NOOP".to_string(),
    };
    CString::new(response).map(CString::into_raw).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn glassboard_is_shift_active(ptr: *const GlassBoardEngine) -> bool {
    if ptr.is_null() {
        return false;
    }
    (*ptr).state.is_shift_active()
}

#[no_mangle]
pub unsafe extern "C" fn glassboard_rambler_toggle_verbatim(ptr: *mut GlassBoardEngine) -> bool {
    if ptr.is_null() {
        return false;
    }
    (*ptr).rambler.verbatim_mode = !(*ptr).rambler.verbatim_mode;
    (*ptr).rambler.verbatim_mode
}

#[no_mangle]
pub unsafe extern "C" fn glassboard_rambler_cleanup(
    ptr: *const GlassBoardEngine,
    raw_text: *const c_char,
) -> *mut c_char {
    if ptr.is_null() || raw_text.is_null() {
        return std::ptr::null_mut();
    }
    let raw = match CStr::from_ptr(raw_text).to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    let cleaned = (*ptr).rambler.cleanup_transcript(raw);
    CString::new(cleaned).map(CString::into_raw).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn glassboard_rambler_config_json(ptr: *const GlassBoardEngine) -> *mut c_char {
    if ptr.is_null() {
        return std::ptr::null_mut();
    }
    let json = (*ptr).rambler.to_json();
    CString::new(json).map(CString::into_raw).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn glassboard_writing_tools_config_json(
    ptr: *const GlassBoardEngine,
) -> *mut c_char {
    if ptr.is_null() {
        return std::ptr::null_mut();
    }
    let json = (*ptr).writing_tools.to_json();
    CString::new(json).map(CString::into_raw).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn glassboard_writing_tools_prompt(
    ptr: *const GlassBoardEngine,
    tone_id: u8,
    text: *const c_char,
) -> *mut c_char {
    if ptr.is_null() || text.is_null() {
        return std::ptr::null_mut();
    }
    let input = match CStr::from_ptr(text).to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    let prompt = (*ptr)
        .writing_tools
        .build_prompt(crate::writing_tools::WritingTone::from_id(tone_id), input);
    CString::new(prompt).map(CString::into_raw).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn glassboard_writing_tools_proofread(text: *const c_char) -> *mut c_char {
    if text.is_null() {
        return std::ptr::null_mut();
    }
    let input = match CStr::from_ptr(text).to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    let fixed = crate::writing_tools::quick_local_proofread(input);
    CString::new(fixed).map(CString::into_raw).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn glassboard_build_gemini_request(
    system_instruction: *const c_char,
    user_text: *const c_char,
) -> *mut c_char {
    if system_instruction.is_null() || user_text.is_null() {
        return std::ptr::null_mut();
    }
    let sys = match CStr::from_ptr(system_instruction).to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    let user = match CStr::from_ptr(user_text).to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    let body = crate::ai_client::build_gemini_request_json(sys, user);
    CString::new(body).map(CString::into_raw).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn glassboard_extract_gemini_text(
    response_json: *const c_char,
) -> *mut c_char {
    if response_json.is_null() {
        return std::ptr::null_mut();
    }
    let raw = match CStr::from_ptr(response_json).to_str() {
        Ok(s) => s,
        Err(_) => return std::ptr::null_mut(),
    };
    let extracted = match crate::ai_client::extract_gemini_text(raw) {
        Some(t) => t,
        None => return std::ptr::null_mut(),
    };
    CString::new(extracted).map(CString::into_raw).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn glassboard_string_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(CString::from_raw(ptr));
    }
}
