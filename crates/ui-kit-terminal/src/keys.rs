use std::rc::Rc;

use alacritty_terminal::term::TermMode;
use gpui::{App, KeyBinding, KeyBindingContextPredicate, Keystroke, NoAction, actions};

pub const KEY_CONTEXT: &str = "KitTerminal";

actions!(ui_kit_terminal, [Copy, Paste]);

const NAMED_KEYS: [&str; 27] = [
    "up",
    "down",
    "left",
    "right",
    "home",
    "end",
    "pageup",
    "pagedown",
    "insert",
    "delete",
    "backspace",
    "enter",
    "tab",
    "escape",
    "space",
    "f1",
    "f2",
    "f3",
    "f4",
    "f5",
    "f6",
    "f7",
    "f8",
    "f9",
    "f10",
    "f11",
    "f12",
];
const NAMED_MODIFIERS: [&str; 7] = [
    "",
    "shift-",
    "ctrl-",
    "alt-",
    "ctrl-shift-",
    "ctrl-alt-",
    "alt-shift-",
];
const CHAR_KEYS: &str = "abcdefghijklmnopqrstuvwxyz0123456789";
const CHAR_MODIFIERS: [&str; 5] = ["ctrl-", "alt-", "ctrl-shift-", "ctrl-alt-", "alt-shift-"];
const COPY_KEYS: [&str; 2] = ["ctrl-shift-c", "ctrl-insert"];
const PASTE_KEYS: [&str; 3] = ["ctrl-v", "ctrl-shift-v", "shift-insert"];
#[cfg(target_os = "macos")]
const PLATFORM_COPY_KEYS: &[&str] = &["cmd-c"];
#[cfg(not(target_os = "macos"))]
const PLATFORM_COPY_KEYS: &[&str] = &[];
#[cfg(target_os = "macos")]
const PLATFORM_PASTE_KEYS: &[&str] = &["cmd-v"];
#[cfg(not(target_os = "macos"))]
const PLATFORM_PASTE_KEYS: &[&str] = &[];

pub fn bind_keys(cx: &mut App) {
    let ctx = Some(KEY_CONTEXT);
    let named = NAMED_KEYS
        .iter()
        .flat_map(|key| NAMED_MODIFIERS.iter().map(move |m| format!("{m}{key}")));
    let chars = CHAR_KEYS
        .chars()
        .flat_map(|key| CHAR_MODIFIERS.iter().map(move |m| format!("{m}{key}")));
    let reserved = |k: &String| COPY_KEYS.contains(&k.as_str()) || PASTE_KEYS.contains(&k.as_str());
    let predicate = KeyBindingContextPredicate::parse(KEY_CONTEXT)
        .ok()
        .map(Rc::new);
    let mut bindings: Vec<KeyBinding> = named
        .chain(chars)
        .filter(|k| !reserved(k))
        .filter_map(|k| {
            KeyBinding::load(&k, Box::new(NoAction), predicate.clone(), false, None, cx).ok()
        })
        .collect();
    let copy_keys = COPY_KEYS.iter().chain(PLATFORM_COPY_KEYS);
    let paste_keys = PASTE_KEYS.iter().chain(PLATFORM_PASTE_KEYS);
    bindings.extend(copy_keys.map(|k| KeyBinding::new(k, Copy, ctx)));
    bindings.extend(paste_keys.map(|k| KeyBinding::new(k, Paste, ctx)));
    cx.bind_keys(bindings);
}

pub(crate) fn escape(keystroke: &Keystroke, mode: TermMode) -> Option<Vec<u8>> {
    let m = &keystroke.modifiers;
    let code = 1 + u8::from(m.shift) + 2 * u8::from(m.alt) + 4 * u8::from(m.control);
    let app_cursor = mode.contains(TermMode::APP_CURSOR);
    let cursor = |c: char| match (code, app_cursor) {
        (1, true) => format!("\x1bO{c}"),
        (1, false) => format!("\x1b[{c}"),
        _ => format!("\x1b[1;{code}{c}"),
    };
    let tilde = |n: u8| {
        if code == 1 {
            format!("\x1b[{n}~")
        } else {
            format!("\x1b[{n};{code}~")
        }
    };
    let ss3 = |c: char| {
        if code == 1 {
            format!("\x1bO{c}")
        } else {
            format!("\x1b[1;{code}{c}")
        }
    };
    let alt = |bytes: &str| {
        if m.alt {
            format!("\x1b{bytes}")
        } else {
            bytes.to_string()
        }
    };
    let text = match keystroke.key.as_str() {
        "up" => cursor('A'),
        "down" => cursor('B'),
        "right" => cursor('C'),
        "left" => cursor('D'),
        "home" => cursor('H'),
        "end" => cursor('F'),
        "insert" => tilde(2),
        "delete" => tilde(3),
        "pageup" => tilde(5),
        "pagedown" => tilde(6),
        "f1" => ss3('P'),
        "f2" => ss3('Q'),
        "f3" => ss3('R'),
        "f4" => ss3('S'),
        "f5" => tilde(15),
        "f6" => tilde(17),
        "f7" => tilde(18),
        "f8" => tilde(19),
        "f9" => tilde(20),
        "f10" => tilde(21),
        "f11" => tilde(23),
        "f12" => tilde(24),
        "enter" => alt("\r"),
        "tab" if m.shift => "\x1b[Z".into(),
        "tab" => alt("\t"),
        "escape" => alt("\x1b"),
        "backspace" if m.control => alt("\x08"),
        "backspace" => alt("\x7f"),
        "space" if m.control => alt("\0"),
        "space" if m.alt => alt(" "),
        key => return modified_char(keystroke, key),
    };
    Some(text.into_bytes())
}

fn modified_char(keystroke: &Keystroke, key: &str) -> Option<Vec<u8>> {
    let m = &keystroke.modifiers;
    let mut chars = key.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else {
        return None;
    };
    let typed = keystroke.key_char.as_deref();
    if m.control && m.alt && typed.is_some_and(|t| t != key) {
        return None;
    }
    let prefix: &[u8] = if m.alt { b"\x1b" } else { b"" };
    if m.control {
        return control_byte(c).map(|b| [prefix, &[b]].concat());
    }
    if m.alt {
        let shifted = if m.shift {
            c.to_uppercase().collect()
        } else {
            c.to_string()
        };
        return Some([prefix, typed.unwrap_or(&shifted).as_bytes()].concat());
    }
    None
}

fn control_byte(c: char) -> Option<u8> {
    match c {
        'a'..='z' => Some(c as u8 - b'a' + 1),
        '@' | '2' => Some(0),
        '[' | '3' => Some(0x1b),
        '\\' | '4' => Some(0x1c),
        ']' | '5' => Some(0x1d),
        '^' | '6' => Some(0x1e),
        '_' | '7' | '/' | '-' => Some(0x1f),
        '8' => Some(0x7f),
        _ => None,
    }
}
