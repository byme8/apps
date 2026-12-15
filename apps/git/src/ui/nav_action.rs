#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavAction {
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Expand,
    Collapse,
    Open,
}
