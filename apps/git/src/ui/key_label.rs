use gpui::{Action, App, KeybindingKeystroke, Modifiers};

use super::key_check::parse_sequence;

fn label_of(m: &Modifiers, key: &str) -> String {
    let platform = if cfg!(target_os = "macos") {
        "Cmd"
    } else {
        "Win"
    };
    let parts = [
        (m.control, "Ctrl"),
        (m.platform, platform),
        (m.alt, "Alt"),
        (m.shift, "Shift"),
    ];
    let mut label: Vec<String> = parts
        .into_iter()
        .filter(|(on, _)| *on)
        .map(|(_, name)| name.to_string())
        .collect();
    let mut chars = key.chars();
    let first = chars.next().map(|c| c.to_uppercase().collect::<String>());
    label.push(format!("{}{}", first.unwrap_or_default(), chars.as_str()));
    label.join("+")
}

pub fn keystroke_label(k: &KeybindingKeystroke) -> String {
    label_of(k.modifiers(), k.key())
}

pub fn sequence_label(keys: &[KeybindingKeystroke]) -> String {
    keys.iter()
        .map(keystroke_label)
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn text_label(keys: &str) -> String {
    match parse_sequence(keys) {
        Ok(strokes) => strokes
            .iter()
            .map(|k| label_of(&k.modifiers, &k.key))
            .collect::<Vec<_>>()
            .join(" "),
        Err(_) => keys.to_string(),
    }
}

pub fn all_labels(action: &dyn Action, cx: &App) -> Vec<String> {
    let keymap = cx.key_bindings();
    let keymap = keymap.borrow();
    keymap
        .bindings_for_action(action)
        .map(|b| sequence_label(b.keystrokes()))
        .collect()
}

pub fn binding_label(action: &dyn Action, cx: &App) -> Option<String> {
    all_labels(action, cx).pop()
}

pub fn with_key(text: &str, action: &dyn Action, cx: &App) -> String {
    match binding_label(action, cx) {
        Some(key) => format!("{text} ({key})"),
        None => text.to_string(),
    }
}

pub fn any_label(action: &dyn Action, cx: &App) -> String {
    let mut labels = all_labels(action, cx);
    labels.reverse();
    if labels.is_empty() {
        "no key".into()
    } else {
        labels.join(" or ")
    }
}
