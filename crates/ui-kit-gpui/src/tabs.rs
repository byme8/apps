use std::rc::Rc;

use gpui::{
    App, ElementId, IntoElement, Pixels, Point, Role, ScrollHandle, SharedString, Window, div,
    prelude::*, px,
};

pub use crate::tabs_drag::TAB_INSERT_BAR;
use crate::tabs_drag::Target;
use crate::tabs_item::{Handlers, tab};

pub const TAB_STRIP_HEIGHT: f32 = 32.0;
pub const TAB_STRIP_PAD: f32 = 8.0;
pub const TAB_HEIGHT: f32 = 24.0;
pub const TAB_SPACING: f32 = 2.0;
pub const TAB_MAX_WIDTH: f32 = 240.0;
pub const TAB_MIN_WIDTH: f32 = 72.0;
pub const TAB_PAD_LEFT: f32 = 10.0;
pub const TAB_PAD_RIGHT: f32 = 4.0;
pub const TAB_GAP: f32 = 6.0;
pub const TAB_BUTTON: f32 = 16.0;
pub const TAB_GLYPH: f32 = 12.0;
pub const TAB_DIRTY_DOT: f32 = 6.0;
pub const PIN: char = '\u{E3E2}';
pub const TALL_TAB_HEIGHT: f32 = 32.0;
pub const TALL_TAB_PAD: f32 = 12.0;
pub const TALL_DETAIL_MAX: f32 = 96.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabSize {
    #[default]
    Compact,
    Tall,
}

pub(crate) type OnIndex = Rc<dyn Fn(usize, &mut Window, &mut App)>;
pub(crate) type OnMenu = Rc<dyn Fn(usize, Point<Pixels>, &mut Window, &mut App)>;

#[derive(Clone)]
pub struct Tab {
    pub key: SharedString,
    pub title: SharedString,
    pub detail: Option<SharedString>,
    pub tooltip: SharedString,
    pub preview: bool,
    pub pinned: bool,
    pub dirty: bool,
    pub icon: Option<std::sync::Arc<gpui::Image>>,
}

#[derive(IntoElement)]
pub struct TabStrip {
    id: ElementId,
    tabs: Vec<Tab>,
    active: Option<usize>,
    scroll: ScrollHandle,
    size: TabSize,
    handlers: Handlers,
}

impl TabStrip {
    pub fn new(
        id: impl Into<ElementId>,
        tabs: Vec<Tab>,
        active: Option<usize>,
        scroll: ScrollHandle,
    ) -> Self {
        Self {
            id: id.into(),
            tabs,
            active,
            scroll,
            size: TabSize::default(),
            handlers: Handlers::default(),
        }
    }

    pub fn tall(mut self) -> Self {
        self.size = TabSize::Tall;
        self
    }

    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.handlers.select = Some(Rc::new(f));
        self
    }

    pub fn on_close(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.handlers.close = Some(Rc::new(f));
        self
    }

    pub fn on_unpin(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.handlers.unpin = Some(Rc::new(f));
        self
    }

    pub fn on_double_click(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.handlers.double_click = Some(Rc::new(f));
        self
    }

    pub fn on_context_menu(
        mut self,
        f: impl Fn(usize, Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.handlers.context_menu = Some(Rc::new(f));
        self
    }

    pub fn on_reorder(mut self, f: impl Fn(usize, usize, &mut Window, &mut App) + 'static) -> Self {
        self.handlers.reorder = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for TabStrip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            tabs,
            active,
            scroll,
            size,
            handlers,
        } = self;
        let drag = handlers.reorder.clone().map(|reorder| Target {
            strip: id.clone(),
            reorder,
        });
        let last = tabs.len().saturating_sub(1);
        let items = tabs
            .into_iter()
            .enumerate()
            .map(|(i, t)| {
                tab(i, t, active == Some(i), size, &handlers, drag.as_ref(), cx).into_any_element()
            })
            .collect::<Vec<_>>();
        let filler = div().id("tab-strip-tail").flex_1().min_w_0().h_full();
        let filler = match &drag {
            Some(d) => d.drop_zone(filler, last, true),
            None => filler,
        };
        div()
            .id(id)
            .role(Role::TabList)
            .flex()
            .flex_none()
            .w_full()
            .h(px(TAB_STRIP_HEIGHT))
            .pl(px(TAB_STRIP_PAD))
            .overflow_x_scroll()
            .track_scroll(&scroll)
            .children(items)
            .child(filler)
    }
}
