use std::sync::OnceLock;

use gpui::Action;

use super::keys::*;
use super::lsp_keys::{FindImplementations, FindUsages, GoBack, GoToDefinition};
use crate::keymap_file::Known;

pub const GROUPS: [&str; 7] = [
    "Lists", "Panes", "Navigate", "Editor", "Git", "Tools", "Search",
];

pub struct KeyEntry {
    pub action: &'static str,
    pub title: &'static str,
    pub group: &'static str,
    pub context: Option<&'static str>,
    pub defaults: Vec<&'static str>,
    pub make: fn() -> Box<dyn Action>,
}

fn entry<A: Action + Default>(
    title: &'static str,
    group: &'static str,
    context: Option<&'static str>,
    defaults: &[&'static str],
) -> KeyEntry {
    KeyEntry {
        action: A::name_for_type(),
        title,
        group,
        context,
        defaults: defaults.to_vec(),
        make: || Box::new(A::default()),
    }
}

fn on_mac<'a>(mac: &'a [&'static str], other: &'a [&'static str]) -> &'a [&'static str] {
    if cfg!(target_os = "macos") {
        mac
    } else {
        other
    }
}

fn rows() -> Vec<KeyEntry> {
    let at = Some(KEY_CONTEXT);
    let search = Some(SEARCH_CONTEXT);
    vec![
        entry::<Up>("Move Up", "Lists", at, &["up"]),
        entry::<Down>("Move Down", "Lists", at, &["down"]),
        entry::<Home>("First Item", "Lists", at, &["home"]),
        entry::<End>("Last Item", "Lists", at, &["end"]),
        entry::<PageUp>("Page Up", "Lists", at, &["pageup"]),
        entry::<PageDown>("Page Down", "Lists", at, &["pagedown"]),
        entry::<Expand>("Expand", "Lists", at, &["right"]),
        entry::<Collapse>("Collapse", "Lists", at, &["left"]),
        entry::<Open>("Open", "Lists", at, &["enter"]),
        entry::<OpenMenu>("Open Context Menu", "Lists", at, &["shift-f10", "menu"]),
        entry::<NextPane>("Next Pane", "Panes", at, &["f6"]),
        entry::<PreviousPane>("Previous Pane", "Panes", at, &["shift-f6"]),
        entry::<ShowRepos>("Show Repositories", "Panes", at, &["alt-up"]),
        entry::<ShowBranches>("Show Branches", "Panes", at, &[chord!("1")]),
        entry::<ShowChanges>("Show Changes", "Panes", at, &[chord!("2")]),
        entry::<ShowFiles>("Show Files", "Panes", at, &[chord!("3")]),
        entry::<ShowHistory>("Show History", "Panes", at, &[chord!("4")]),
        entry::<ShowLog>("Show Log", "Panes", at, &[chord!("l")]),
        entry::<ShowCompare>("Show Compare", "Panes", at, &[chord!("d")]),
        entry::<NavigateBack>(
            "Back",
            "Navigate",
            at,
            on_mac(&["alt-cmd-left"], &["ctrl-alt-left"]),
        ),
        entry::<NavigateForward>(
            "Forward",
            "Navigate",
            at,
            on_mac(&["alt-cmd-right"], &["ctrl-alt-right"]),
        ),
        entry::<OpenRepoSwitcher>(
            "Open Folder or Repository...",
            "Navigate",
            at,
            &[chord!("o")],
        ),
        entry::<GoToDefinition>("Go to Definition", "Navigate", at, &["f12"]),
        entry::<FindUsages>("Find Usages", "Navigate", at, &["shift-f12"]),
        entry::<FindImplementations>("Find Implementations", "Navigate", at, &["ctrl-f12"]),
        entry::<GoBack>(
            "Back from Definition",
            "Navigate",
            at,
            on_mac(&["alt-left", "ctrl--"], &["alt-left"]),
        ),
        entry::<SaveFile>("Save File", "Editor", at, &[chord!("s")]),
        entry::<CloseTab>("Close Tab", "Editor", at, &[chord!("w")]),
        entry::<NextUsedTab>("Next Recent Tab", "Editor", at, &["ctrl-tab"]),
        entry::<PreviousUsedTab>("Previous Recent Tab", "Editor", at, &["ctrl-shift-tab"]),
        entry::<NextTab>("Next Tab", "Editor", at, &["ctrl-pagedown"]),
        entry::<PreviousTab>("Previous Tab", "Editor", at, &["ctrl-pageup"]),
        entry::<NextChange>("Next Change", "Editor", at, &["f7"]),
        entry::<PreviousChange>("Previous Change", "Editor", at, &["shift-f7"]),
        entry::<CommitChanges>("Commit", "Git", at, &[chord!("enter")]),
        entry::<StageAndNext>("Stage and Next", "Git", at, &["space"]),
        entry::<OpenBranchPicker>("Switch Branch...", "Git", at, &[chord!("b")]),
        entry::<DiscardSelected>(
            "Discard Selected",
            "Git",
            at,
            on_mac(&["delete", "cmd-backspace"], &["delete"]),
        ),
        entry::<DeletePermanently>(
            "Delete Permanently",
            "Git",
            at,
            on_mac(&["shift-delete", "alt-cmd-backspace"], &["shift-delete"]),
        ),
        entry::<Refresh>("Refresh", "Tools", None, &["f5"]),
        entry::<ToggleTerminal>("Toggle Terminal", "Tools", None, &["ctrl-`"]),
        entry::<AskAgent>("Ask Agent", "Tools", at, &[chord!("k")]),
        entry::<OpenSettings>("Settings...", "Tools", None, &[chord!(",")]),
        entry::<FocusSearch>("Focus Search", "Search", at, &[chord!("f")]),
        entry::<ClearSearch>("Clear Search", "Search", at, &["escape"]),
        entry::<SearchToList>("Search to List", "Search", search, &["down"]),
        entry::<SearchActions>("Search Actions", "Search", None, &[chord!("shift-a")]),
    ]
}

pub fn table() -> &'static [KeyEntry] {
    static TABLE: OnceLock<Vec<KeyEntry>> = OnceLock::new();
    TABLE.get_or_init(rows)
}

pub fn find(action: &str) -> Option<&'static KeyEntry> {
    table().iter().find(|e| e.action == action)
}

pub fn known() -> Vec<Known<'static>> {
    table()
        .iter()
        .map(|e| Known {
            action: e.action,
            title: e.title,
            group: e.group,
            defaults: &e.defaults,
        })
        .collect()
}
