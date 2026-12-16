use gpui::{App, KeyBindingContextPredicate, KeyContext};
use ui_kit_gpui::focus::TAB_ORDER_CONTEXT;
use ui_kit_gpui::selection;

use super::key_check::{HOST_OS, all_effective, normal};
use super::key_table::KeyEntry;
use super::keys::KEY_CONTEXT;
use crate::keymap_file::KeymapFile;

pub struct Clash {
    pub first: &'static KeyEntry,
    pub second: &'static KeyEntry,
    pub keys: String,
}

fn overlap(a: Option<&str>, b: Option<&str>) -> bool {
    a.is_none() || b.is_none() || a == b
}

fn normals(keys: &[String]) -> Vec<String> {
    keys.iter().filter_map(|k| normal(k)).collect()
}

pub fn clashes(file: &KeymapFile) -> Vec<Clash> {
    let all: Vec<(&'static KeyEntry, Vec<String>)> = all_effective(file)
        .into_iter()
        .map(|(e, keys)| (e, normals(&keys)))
        .collect();
    let mut out = Vec::new();
    for (i, (a, a_keys)) in all.iter().enumerate() {
        for (b, b_keys) in &all[i + 1..] {
            if !overlap(a.context, b.context) {
                continue;
            }
            for key in a_keys.iter().filter(|k| b_keys.contains(k)) {
                out.push(Clash {
                    first: a,
                    second: b,
                    keys: key.clone(),
                });
            }
        }
    }
    out
}

pub fn git_user(entry: &KeyEntry, keys: &str, file: &KeymapFile) -> Option<&'static KeyEntry> {
    let wanted = normal(keys)?;
    all_effective(file)
        .into_iter()
        .find_map(|(other, other_keys)| {
            let hit = other.action != entry.action
                && overlap(entry.context, other.context)
                && normals(&other_keys).contains(&wanted);
            hit.then_some(other)
        })
}

fn is_git(name: &str) -> bool {
    name.starts_with("agit::") || name.starts_with("agit_lsp::")
}

fn context_stack(context: &str) -> Vec<KeyContext> {
    let root = format!(
        "{KEY_CONTEXT} {TAB_ORDER_CONTEXT} {}",
        selection::KEY_CONTEXT
    );
    let mut first = KeyContext::new_with_defaults(HOST_OS);
    first.extend(&KeyContext::parse(&root).unwrap_or_default());
    let mut stack = vec![first];
    if context != KEY_CONTEXT {
        stack.push(KeyContext::parse(context).unwrap_or_default());
    }
    stack
}

fn active_with(predicate: Option<&KeyBindingContextPredicate>, context: Option<&str>) -> bool {
    match (predicate, context) {
        (None, _) => true,
        (Some(_), None) => false,
        (Some(p), Some(c)) => p.depth_of(&context_stack(c)).is_some(),
    }
}

pub fn kit_user(entry: &KeyEntry, keys: &str, cx: &App) -> Option<String> {
    let wanted = normal(keys)?;
    let keymap = cx.key_bindings();
    let keymap = keymap.borrow();
    keymap.bindings().find_map(|b| {
        let name = b.action().name();
        let strokes: Vec<String> = b
            .keystrokes()
            .iter()
            .map(|k| k.inner().unparse(HOST_OS))
            .collect();
        if is_git(name)
            || strokes.join(" ") != wanted
            || !active_with(b.predicate().as_deref(), entry.context)
        {
            return None;
        }
        let owner = if name.starts_with("ui_kit_terminal") {
            "the terminal"
        } else {
            "kit"
        };
        Some(format!("{name} ({owner})"))
    })
}
