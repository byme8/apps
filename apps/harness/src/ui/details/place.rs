use ui_kit_gpui::theme::space;

pub const WIDTH: f32 = 280.0;
pub const GAP: f32 = 12.0;
pub const CLEARANCE: f32 = 32.0;
const LANE_MIN: f32 = 640.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Hidden,
    Beside,
    Over,
}

pub fn fits(room: f32) -> bool {
    room - space::GUTTER - CLEARANCE - WIDTH - GAP >= LANE_MIN
}

pub fn place(room: f32, is_hidden: bool, is_over: bool) -> Place {
    match (fits(room), is_hidden, is_over) {
        (true, false, _) => Place::Beside,
        (false, _, true) => Place::Over,
        _ => Place::Hidden,
    }
}
