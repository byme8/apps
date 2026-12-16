use std::rc::Rc;

use gpui::{App, KeyBinding, KeyBindingContextPredicate, actions};

use crate::keymap_file::KeymapFile;

pub const KEY_CONTEXT: &str = "AGit";
pub const SEARCH_CONTEXT: &str = "AGitSearch";

actions!(
    agit,
    [
        Up,
        Down,
        Home,
        End,
        PageUp,
        PageDown,
        Expand,
        Collapse,
        Open,
        OpenMenu,
        FocusSearch,
        ClearSearch,
        SearchToList,
        NextPane,
        PreviousPane,
        Refresh,
        CommitChanges,
        StageAndNext,
        ShowBranches,
        ShowChanges,
        ShowRepos,
        ShowFiles,
        ShowHistory,
        ShowLog,
        ShowCompare,
        OpenBranchPicker,
        OpenRepoSwitcher,
        NextChange,
        PreviousChange,
        DiscardSelected,
        AskAgent,
        SaveFile,
        ToggleTerminal,
        CloseTab,
        NextUsedTab,
        PreviousUsedTab,
        NextTab,
        PreviousTab,
        SearchActions,
        NavigateBack,
        NavigateForward,
        DeletePermanently,
        OpenSettings
    ]
);

macro_rules! chord {
    ($key:literal) => {
        if cfg!(target_os = "macos") {
            concat!("cmd-", $key)
        } else {
            concat!("ctrl-", $key)
        }
    };
}
pub(crate) use chord;

pub use super::key_check::KeyIssue;

pub fn register(cx: &mut App) {
    cx.on_action(|_: &OpenSettings, cx| super::settings::open(cx));
}

pub fn bind(cx: &mut App, file: &KeymapFile) -> Vec<KeyIssue> {
    let mut issues = super::key_check::issues(file);
    let mut bindings = Vec::new();
    for (entry, keys) in super::key_check::all_effective(file) {
        let predicate = entry
            .context
            .and_then(|c| KeyBindingContextPredicate::parse(c).ok())
            .map(Rc::new);
        for key in keys {
            match KeyBinding::load(&key, (entry.make)(), predicate.clone(), false, None, cx) {
                Ok(binding) => bindings.push(binding),
                Err(e) => issues.push(KeyIssue {
                    action: entry.action.into(),
                    message: e.to_string(),
                }),
            }
        }
    }
    cx.bind_keys(bindings);
    issues
}

pub fn bind_all(cx: &mut App, file: &KeymapFile) -> Vec<KeyIssue> {
    cx.clear_key_bindings();
    ui_kit_gpui::bind_keys(cx);
    let issues = bind(cx, file);
    ui_kit_terminal::bind_keys(cx);
    issues
}
