use gpui::{
    AnyElement, Bounds, Context, MouseButton, Pixels, Point, anchored, deferred, div, point,
    prelude::*, px,
};
use ui_kit_gpui::chip::CHIP_HEIGHT;
use ui_kit_gpui::theme::{self, palette, radius, space, text};
use ui_kit_gpui::widgets::{labelled, tip_surface};
use ui_kit_gpui::{elevation, snapshot};

use crate::ui::pane::Pane;

const OFFSET: (f32, f32) = (6.0, 10.0);
const KEYS: &str = if cfg!(target_os = "macos") {
    "Cmd+K"
} else {
    "Ctrl+K"
};

#[derive(Clone, Copy)]
struct Anchor {
    released: Point<Pixels>,
    lower: bool,
    from_edge: Pixels,
}

impl Anchor {
    fn new(released: Point<Pixels>, selection: Bounds<Pixels>) -> Self {
        let y = released.y.clamp(selection.top(), selection.bottom());
        let lower = selection.bottom() - y <= y - selection.top();
        let edge = if lower {
            selection.bottom()
        } else {
            selection.top()
        };
        Self {
            released,
            lower,
            from_edge: y - edge,
        }
    }

    fn beside(&self, selection: Bounds<Pixels>) -> Point<Pixels> {
        let edge = if self.lower {
            selection.bottom()
        } else {
            selection.top()
        };
        let x = self.released.x.clamp(selection.left(), selection.right());
        let y = (edge + self.from_edge).clamp(selection.top(), selection.bottom());
        point(x, y) + point(px(OFFSET.0), px(OFFSET.1))
    }
}

#[derive(Default)]
pub struct Chip {
    anchor: Option<Anchor>,
}

impl Chip {
    fn place(
        &mut self,
        released: Option<Point<Pixels>>,
        selection: Option<Bounds<Pixels>>,
    ) -> Option<Point<Pixels>> {
        let Some(released) = released else {
            self.anchor = None;
            return None;
        };
        let selection = selection?;
        let kept = self.anchor.filter(|anchor| anchor.released == released);
        let anchor = kept.unwrap_or_else(|| Anchor::new(released, selection));
        self.anchor = Some(anchor);
        Some(anchor.beside(selection))
    }
}

impl Pane {
    pub(super) fn cite_chip(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let target = self.cite.target.as_ref()?;
        let citable = target.citation(cx).is_some();
        let released = target.released_at(cx).filter(|_| citable);
        let at = self.cite.chip.place(released, target.bounds(cx))?;
        let p = palette();
        let chip = labelled(tip_surface().id("cite-chip"), "Cite")
            .children(snapshot::control("chip", "Cite", true))
            .occlude()
            .flex()
            .items_center()
            .gap(px(space::ITEM_X))
            .h(px(CHIP_HEIGHT))
            .rounded(px(radius::BUTTON))
            .shadow(elevation::menu())
            .cursor_pointer()
            .hover(move |s| s.bg(p.control_hover))
            .child(
                div()
                    .text_size(px(text::BODY))
                    .text_color(p.text_strong)
                    .font_weight(theme::MEDIUM)
                    .child("Cite"),
            )
            .child(div().text_color(p.text_dim).child(KEYS))
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_click(cx.listener(|pane, _, window, cx| pane.open_cite(window, cx)));
        let popup = anchored().position(at).snap_to_window().child(chip);
        Some(deferred(popup).with_priority(1).into_any_element())
    }
}
