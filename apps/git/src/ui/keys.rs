use gpui::{App, KeyBinding, actions};

pub const KEY_CONTEXT: &str = "NoBSGit";
pub const SEARCH_CONTEXT: &str = "NoBSGitSearch";

actions!(
    nobs_git,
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
        DeletePermanently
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
#[cfg(test)]
pub(crate) use chord;

const MOD_LABEL: &str = if cfg!(target_os = "macos") {
    "Cmd"
} else {
    "Ctrl"
};

pub fn chord_label(key: &str) -> String {
    let mut chars = key.chars();
    let first = chars.next().map(|c| c.to_uppercase().collect::<String>());
    format!(
        "{MOD_LABEL}+{}{}",
        first.unwrap_or_default(),
        chars.as_str()
    )
}

pub fn bind(cx: &mut App) {
    let at = Some(KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("up", Up, at),
        KeyBinding::new("down", Down, at),
        KeyBinding::new("home", Home, at),
        KeyBinding::new("end", End, at),
        KeyBinding::new("pageup", PageUp, at),
        KeyBinding::new("pagedown", PageDown, at),
        KeyBinding::new("right", Expand, at),
        KeyBinding::new("left", Collapse, at),
        KeyBinding::new("enter", Open, at),
        KeyBinding::new("space", StageAndNext, at),
        KeyBinding::new("shift-f10", OpenMenu, at),
        KeyBinding::new("menu", OpenMenu, at),
        KeyBinding::new(chord!("f"), FocusSearch, at),
        KeyBinding::new("escape", ClearSearch, at),
        KeyBinding::new("f6", NextPane, at),
        KeyBinding::new("shift-f6", PreviousPane, at),
        KeyBinding::new("f5", Refresh, None),
        KeyBinding::new("ctrl-`", ToggleTerminal, None),
        KeyBinding::new(chord!("enter"), CommitChanges, at),
        KeyBinding::new(chord!("1"), ShowBranches, at),
        KeyBinding::new(chord!("2"), ShowChanges, at),
        KeyBinding::new("alt-up", ShowRepos, at),
        KeyBinding::new(chord!("3"), ShowFiles, at),
        KeyBinding::new(chord!("4"), ShowHistory, at),
        KeyBinding::new(chord!("l"), ShowLog, at),
        KeyBinding::new(chord!("d"), ShowCompare, at),
        KeyBinding::new(chord!("b"), OpenBranchPicker, at),
        KeyBinding::new(chord!("o"), OpenRepoSwitcher, at),
        KeyBinding::new("f7", NextChange, at),
        KeyBinding::new("shift-f7", PreviousChange, at),
        KeyBinding::new("delete", DiscardSelected, at),
        KeyBinding::new("shift-delete", DeletePermanently, at),
        KeyBinding::new(chord!("k"), AskAgent, at),
        KeyBinding::new(chord!("s"), SaveFile, at),
        KeyBinding::new(chord!("w"), CloseTab, at),
        KeyBinding::new("ctrl-tab", NextUsedTab, at),
        KeyBinding::new("ctrl-shift-tab", PreviousUsedTab, at),
        KeyBinding::new("ctrl-pagedown", NextTab, at),
        KeyBinding::new("ctrl-pageup", PreviousTab, at),
        KeyBinding::new("down", SearchToList, Some(SEARCH_CONTEXT)),
        KeyBinding::new(chord!("shift-a"), SearchActions, None),
    ]);
    if cfg!(target_os = "macos") {
        cx.bind_keys([
            KeyBinding::new(chord!("backspace"), DiscardSelected, at),
            KeyBinding::new("alt-cmd-backspace", DeletePermanently, at),
            KeyBinding::new("alt-cmd-left", NavigateBack, at),
            KeyBinding::new("alt-cmd-right", NavigateForward, at),
        ]);
    } else {
        cx.bind_keys([
            KeyBinding::new("ctrl-alt-left", NavigateBack, at),
            KeyBinding::new("ctrl-alt-right", NavigateForward, at),
        ]);
    }
    super::lsp_keys::bind(cx);
}
