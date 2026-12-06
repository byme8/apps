use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, Bounds, ClickEvent, Context, DismissEvent, IntoElement, Pixels, Point,
    SharedString, Window, canvas, div, point, prelude::*, px,
};
use ui_kit_gpui::icons::chevron_down;
use ui_kit_gpui::menu::{ANCHOR_GAP, ContextMenu, MenuItem};
use ui_kit_gpui::theme::{palette, space, stroke, text};
use ui_kit_gpui::widgets::{QUIET_GLYPH_GAP, button, labelled, tip};

use crate::webcam_window::WebcamWindow;

const PICKER_MAX: f32 = 280.0;
const PICKER_MIN: f32 = 80.0;
const CHEVRON_BOX: f32 = 10.0;
const LABEL_WIDTH: f32 = 72.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    Camera,
    Mic,
}

type Anchor = Rc<Cell<Option<Bounds<Pixels>>>>;

#[derive(Default)]
pub struct Anchors {
    camera: Anchor,
    mic: Anchor,
}

impl Anchors {
    fn of(&self, which: Pick) -> &Anchor {
        match which {
            Pick::Camera => &self.camera,
            Pick::Mic => &self.mic,
        }
    }
}

pub fn section_label(label: &'static str) -> impl IntoElement {
    div()
        .flex_none()
        .w(px(LABEL_WIDTH))
        .text_size(px(text::SMALL))
        .text_color(palette().text_dim)
        .child(label)
}

fn menu_origin(
    trigger: Option<Bounds<Pixels>>,
    rows: usize,
    click: Point<Pixels>,
    window: &Window,
) -> Point<Pixels> {
    let Some(b) = trigger else {
        return click;
    };
    let margin = px(space::MENU_MARGIN);
    let gap = px(ANCHOR_GAP);
    let menu_h =
        px(rows as f32 * space::CONTROL_HEIGHT + 2.0 * (space::MENU_MARGIN + stroke::HAIRLINE));
    let below = window.viewport_size().height - b.bottom() - gap - margin;
    let above = b.top() - gap - margin;
    if below >= menu_h || below >= above {
        point(b.left(), b.bottom() + gap)
    } else {
        point(b.left(), (b.top() - gap - menu_h).max(margin))
    }
}

impl WebcamWindow {
    fn choices(&self, which: Pick) -> (Vec<String>, usize) {
        match which {
            Pick::Camera => (
                self.cameras.iter().map(|c| c.name.clone()).collect(),
                self.camera,
            ),
            Pick::Mic => (self.mics.iter().map(|m| m.name.clone()).collect(), self.mic),
        }
    }

    pub fn picker(&self, which: Pick, cx: &mut Context<Self>) -> AnyElement {
        let (names, current) = self.choices(which);
        let (id, kind) = match which {
            Pick::Camera => ("camera-picker", "Camera"),
            Pick::Mic => ("mic-picker", "Microphone"),
        };
        let name = SharedString::from(names.get(current).cloned().unwrap_or_default());
        if names.len() < 2 {
            return div()
                .id(id)
                .flex_shrink(1.0)
                .min_w_0()
                .max_w(px(PICKER_MAX))
                .h(px(space::CONTROL_HEIGHT))
                .flex()
                .items_center()
                .text_color(palette().text)
                .child(div().min_w_0().truncate().child(name.clone()))
                .tooltip(tip(name))
                .into_any_element();
        }
        let cell = self.anchors.of(which).clone();
        let probe = canvas(move |bounds, _, _| cell.set(Some(bounds)), |_, _, _, _| {})
            .absolute()
            .size_full();
        labelled(button(id, name.clone(), true), format!("{kind}: {name}"))
            .relative()
            .flex_shrink(1.0)
            .min_w(px(PICKER_MIN))
            .max_w(px(PICKER_MAX))
            .child(
                chevron_down(palette().icon_dim)
                    .size(px(CHEVRON_BOX))
                    .ml(px(QUIET_GLYPH_GAP)),
            )
            .child(probe)
            .hoverable_tooltip(tip(name))
            .on_click(cx.listener(move |w, e: &ClickEvent, window, cx| {
                w.open_picker(which, e.position(), window, cx)
            }))
            .into_any_element()
    }

    fn open_picker(
        &mut self,
        which: Pick,
        click: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (names, current) = self.choices(which);
        if names.len() < 2 {
            return;
        }
        let at = menu_origin(self.anchors.of(which).get(), names.len(), click, window);
        let items = names
            .into_iter()
            .enumerate()
            .map(|(i, name)| {
                let this = cx.entity().downgrade();
                MenuItem::action(name, true, move |window, cx| {
                    let _ = this.update(cx, |w, cx| match which {
                        Pick::Camera => w.pick_camera(i, window, cx),
                        Pick::Mic => w.pick_mic(i, cx),
                    });
                })
                .checked(i == current)
            })
            .collect();
        let menu = cx.new(|cx| ContextMenu::new(at, items, window, cx));
        let subscription = cx.subscribe(&menu, |w, _, _: &DismissEvent, cx| {
            w.menu = None;
            cx.notify();
        });
        self.menu = Some((menu, subscription));
        cx.notify();
    }
}
