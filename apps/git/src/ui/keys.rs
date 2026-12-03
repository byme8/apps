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
        StageAndNext
    ]
);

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
        KeyBinding::new("ctrl-f", FocusSearch, at),
        KeyBinding::new("escape", ClearSearch, at),
        KeyBinding::new("f6", NextPane, at),
        KeyBinding::new("shift-f6", PreviousPane, at),
        KeyBinding::new("tab", NextPane, at),
        KeyBinding::new("shift-tab", PreviousPane, at),
        KeyBinding::new("f5", Refresh, None),
        KeyBinding::new("ctrl-enter", CommitChanges, at),
        KeyBinding::new("down", SearchToList, Some(SEARCH_CONTEXT)),
    ]);
}
