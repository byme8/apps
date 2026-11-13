use gpui::{App, KeyBinding, actions};

pub const KEY_CONTEXT: &str = "TaskManager";
pub const DIALOG_CONTEXT: &str = "GroupDialog";
pub const CONTROL_CONTEXT: &str = "GroupDialogControl";
pub const CONFIRM_CONTEXT: &str = "GroupConfirm";
pub const FILTER_CONTEXT: &str = "TaskManagerFilter";

actions!(
    task_manager,
    [
        Up,
        Down,
        Home,
        End,
        PageUp,
        PageDown,
        Expand,
        Collapse,
        NextSort,
        TogglePause,
        Refresh,
        ShowProcesses,
        ShowPerformance,
        NewGroup,
        EditGroup,
        DeleteGroup,
        MoveGroupUp,
        MoveGroupDown,
        OpenMenu,
        FocusNext,
        FocusPrevious,
        DialogCancel,
        DialogActivate,
        DialogLeft,
        DialogRight,
        EndTask,
        EndTree,
        OpenLocation,
        FocusFilter,
        ClearFilter,
        FilterToTable
    ]
);

pub fn bind(cx: &mut App) {
    let at = Some(KEY_CONTEXT);
    let dialog = Some(DIALOG_CONTEXT);
    let control = Some(CONTROL_CONTEXT);
    let confirm = Some(CONFIRM_CONTEXT);
    let filter = Some(FILTER_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("up", Up, at),
        KeyBinding::new("down", Down, at),
        KeyBinding::new("home", Home, at),
        KeyBinding::new("end", End, at),
        KeyBinding::new("pageup", PageUp, at),
        KeyBinding::new("pagedown", PageDown, at),
        KeyBinding::new("right", Expand, at),
        KeyBinding::new("left", Collapse, at),
        KeyBinding::new("ctrl-s", NextSort, at),
        KeyBinding::new("ctrl-p", TogglePause, at),
        KeyBinding::new("f5", Refresh, at),
        KeyBinding::new("ctrl-1", ShowProcesses, at),
        KeyBinding::new("ctrl-2", ShowPerformance, at),
        KeyBinding::new("ctrl-n", NewGroup, at),
        KeyBinding::new("f2", EditGroup, at),
        KeyBinding::new("ctrl-delete", DeleteGroup, at),
        KeyBinding::new("alt-up", MoveGroupUp, at),
        KeyBinding::new("alt-down", MoveGroupDown, at),
        KeyBinding::new("shift-f10", OpenMenu, at),
        KeyBinding::new("menu", OpenMenu, at),
        KeyBinding::new("delete", EndTask, at),
        KeyBinding::new("shift-delete", EndTree, at),
        KeyBinding::new("enter", OpenLocation, at),
        KeyBinding::new("ctrl-f", FocusFilter, at),
        KeyBinding::new("escape", ClearFilter, at),
        KeyBinding::new("down", FilterToTable, filter),
        KeyBinding::new("tab", FocusNext, dialog),
        KeyBinding::new("shift-tab", FocusPrevious, dialog),
        KeyBinding::new("escape", DialogCancel, dialog),
        KeyBinding::new("enter", DialogActivate, control),
        KeyBinding::new("space", DialogActivate, control),
        KeyBinding::new("left", DialogLeft, control),
        KeyBinding::new("right", DialogRight, control),
        KeyBinding::new("escape", DialogCancel, confirm),
        KeyBinding::new("tab", FocusNext, confirm),
        KeyBinding::new("shift-tab", FocusPrevious, confirm),
        KeyBinding::new("space", DialogActivate, confirm),
    ]);
}
