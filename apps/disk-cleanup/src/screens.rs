use gpui::{Context, FocusHandle, ScrollHandle, Window};

use crate::app::DiskView;
use crate::theme::{layout, text};
use ui_kit_gpui::theme::stroke;
use ui_kit_gpui::motion::Tween;

mod drive_card;
mod scanning;
mod status_bar;
mod welcome;

pub use scanning::scanning;
pub use status_bar::status_bar;
pub use welcome::welcome;

const STATUS_HEIGHT: f32 =
    text::LINE_SMALL + 2.0 * ui_kit_gpui::chrome::STATUS_PAD_Y + stroke::HAIRLINE;
const SCREEN_EDGE: f32 = 48.0;
const SCREEN_MIN_TOP: f32 = 24.0;

#[derive(Default)]
pub struct ScreensUi {
    arrows: Vec<Tween>,
    scroll: ScrollHandle,
    shown_focus: Option<usize>,
    items: Vec<FocusHandle>,
}

fn sync_item_focus(view: &mut DiskView, window: &mut Window, cx: &mut Context<DiskView>) {
    let on_welcome = view.state.current_screen() == crate::state::Screen::Welcome;
    let item_focused = view.screens.items.iter().position(|h| h.is_focused(window));
    let target = if on_welcome {
        let want = view.state.welcome_focus;
        if item_focused == Some(want) || !(item_focused.is_some() || view.focus.is_focused(window))
        {
            return;
        }
        view.screens.items.get(want).cloned()
    } else if item_focused.is_some() {
        Some(view.focus.clone())
    } else {
        return;
    };
    if let Some(handle) = target {
        cx.defer_in(window, move |_, window, cx| window.focus(&handle, cx));
    }
}

fn hover_focus(this: &mut DiskView, index: usize, cx: &mut Context<DiskView>) {
    if this.state.welcome_focus != index && !this.state.keys_blocked() {
        this.state.welcome_focus = index;
        this.screens.shown_focus = Some(index);
        cx.notify();
    }
}

fn centred_frame(window: &Window, top_share: f32) -> (f32, f32) {
    let viewport = window.viewport_size();
    let width = layout::SCREEN_WIDTH.min(f32::from(viewport.width) - SCREEN_EDGE);
    let body = f32::from(viewport.height) - layout::TITLE_HEIGHT - STATUS_HEIGHT;
    (width.max(0.0), (body * top_share).max(SCREEN_MIN_TOP))
}
