use gpui::{
    AnyElement, ClickEvent, Context, Div, PathBuilder, SharedString, Window, canvas, div, point,
    prelude::*, px,
};
use ui_kit_gpui::columns::{self as kit, COL_WIDTH, ROW_HEIGHT, Row};
use ui_kit_gpui::dialog;
use ui_kit_gpui::dialog_focus::DialogCancel;
use ui_kit_gpui::motion::{Presence, Timing, Tween, ease};
use ui_kit_gpui::theme::{palette, radius};
use ui_kit_gpui::widgets::{button, labelled, meter, primary_button};

use crate::Showcase;
use crate::page::{block, caption, labelled_item, page, stage, wrap_row};

const HIGHLIGHT_TIME: f64 = 0.08;
const MARK_TIME: f64 = 0.15;
const ITEMS: [(&str, &str, f32, bool); 7] = [
    ("Videos", "48.2 GB", 0.46, true),
    ("Games", "31.7 GB", 0.30, true),
    ("Downloads", "12.4 GB", 0.12, true),
    ("pagefile.sys", "8.00 GB", 0.077, false),
    ("Projects", "3.35 GB", 0.032, true),
    ("notes.txt", "68.0 KB", 0.0, false),
    ("System Volume Information", "0 B", 0.0, true),
];

pub struct ColumnDemo {
    selected: usize,
    focused: bool,
    highlight: Tween,
    marks: Vec<Tween>,
    opened: f64,
}

impl Default for ColumnDemo {
    fn default() -> Self {
        Self {
            selected: 0,
            focused: true,
            highlight: Tween::new(0.0, HIGHLIGHT_TIME),
            marks: ITEMS.iter().map(|_| Tween::new(0.0, MARK_TIME)).collect(),
            opened: f64::NEG_INFINITY,
        }
    }
}

#[derive(Default)]
pub struct DialogDemo {
    permanent: bool,
    risky_ok: bool,
    modal: bool,
    opened: Option<f64>,
}

pub struct MotionDemo {
    level: Tween,
    panel: Presence<()>,
}

impl Default for MotionDemo {
    fn default() -> Self {
        Self {
            level: Tween::new(0.25, 0.4),
            panel: Presence {
                key: (),
                opened: f64::NEG_INFINITY,
                slides: true,
                closed: None,
            },
        }
    }
}

fn row_look(
    i: usize,
    selected: bool,
    column_focused: bool,
    mark: f32,
    grow: f32,
    highlight: Option<f32>,
) -> Row {
    let (name, size, share, is_dir) = ITEMS[i];
    Row {
        name: name.into(),
        size: size.into(),
        share,
        grow,
        is_dir,
        unreadable: i == 6,
        selected,
        column_focused,
        marked: mark >= 0.5,
        mark_progress: mark,
        highlight,
    }
}

fn column_frame(header: impl IntoElement, body: impl IntoElement) -> Div {
    let p = palette();
    div()
        .flex_none()
        .w(px(COL_WIDTH))
        .h(px(kit::HEADER_HEIGHT
            + ROW_HEIGHT * ITEMS.len() as f32
            + 8.0))
        .flex()
        .flex_col()
        .bg(p.canvas)
        .border_r_1()
        .border_color(p.line)
        .child(header)
        .child(body)
}

fn header(id: &'static str, title: &'static str, size: &str) -> impl IntoElement {
    kit::header(
        id,
        title,
        "Size ↓",
        size,
        "Sorted by size, largest first. Click to sort by name, A to Z.",
    )
}

fn static_states() -> Div {
    let unfocused = (0..3).fold(div().relative().flex().flex_col(), |d, i| {
        let sel = i == 1;
        d.child(kit::row(
            ("s-left", i),
            row_look(i, sel, false, 0.0, 1.0, sel.then_some(0.0)),
        ))
    });
    let marks = [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    let focused = (0..ITEMS.len()).fold(div().relative().flex().flex_col(), |d, i| {
        let sel = i == 0;
        d.child(kit::row(
            ("s-right", i),
            row_look(i, sel, true, marks[i], 1.0, sel.then_some(0.0)),
        ))
    });
    let framed = |content: Div| {
        div()
            .flex()
            .rounded(px(radius::CARD))
            .overflow_hidden()
            .border_1()
            .border_color(palette().line)
            .child(content)
    };
    div().flex().flex_wrap().gap(px(20.0)).child(framed(
        div()
            .flex()
            .child(column_frame(header("h-left", "C:\\", "112 GB"), unfocused))
            .child(column_frame(header("h-right", "Users", "104 GB"), focused)),
    ))
}

fn empty_column() -> Div {
    div()
        .rounded(px(radius::CARD))
        .overflow_hidden()
        .border_1()
        .border_color(palette().line)
        .child(column_frame(
            header("h-empty", "Empty", "0 B"),
            kit::empty_note("This folder is empty."),
        ))
}

pub fn columns(view: &mut Showcase, window: &mut Window, cx: &mut Context<Showcase>) -> AnyElement {
    let now = view.now();
    let demo = &mut view.columns;
    demo.highlight
        .set(demo.selected as f64 * f64::from(ROW_HEIGHT), now);
    let y = demo.highlight.value(now) as f32;
    let grow = ease(now - demo.opened, Timing::default().open * 2.0);
    let mut moving = demo.highlight.moving(now) || grow < 1.0;
    let mut list = div().relative().flex().flex_col();
    for i in 0..ITEMS.len() {
        let mark = demo.marks[i].value(now) as f32;
        moving |= demo.marks[i].moving(now);
        let look = row_look(
            i,
            i == demo.selected,
            demo.focused,
            mark,
            grow,
            Some(y - i as f32 * ROW_HEIGHT),
        );
        list = list.child(kit::row(("live", i), look).on_click(cx.listener(
            move |this, e: &ClickEvent, _, cx| {
                this.columns.selected = i;
                this.columns.focused = true;
                if e.click_count() == 2 {
                    let now = this.now();
                    let t = &mut this.columns.marks[i];
                    t.set(if t.target() > 0.5 { 0.0 } else { 1.0 }, now);
                }
                cx.notify();
            },
        )));
    }
    if moving {
        window.request_animation_frame();
    }
    let focus_label = if demo.focused {
        "Unfocus column"
    } else {
        "Focus column"
    };
    let controls = div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(8.0))
        .child(labelled(
            button("toggle-mark", "Mark or unmark", true).on_click(cx.listener(
                |this, _: &ClickEvent, _, cx| {
                    let now = this.now();
                    let t = &mut this.columns.marks[this.columns.selected];
                    t.set(if t.target() > 0.5 { 0.0 } else { 1.0 }, now);
                    cx.notify();
                },
            )),
            "Mark or unmark",
        ))
        .child(labelled(
            button("toggle-focus", focus_label, true).on_click(cx.listener(
                |this, _: &ClickEvent, _, cx| {
                    this.columns.focused = !this.columns.focused;
                    cx.notify();
                },
            )),
            focus_label,
        ))
        .child(labelled(
            button("regrow", "Replay bar growth", true).on_click(cx.listener(
                |this, _: &ClickEvent, _, cx| {
                    this.columns.opened = this.now();
                    cx.notify();
                },
            )),
            "Replay bar growth",
        ))
        .child(caption(
            "Click a row to select it, double-click to mark it.",
        ));
    page(
        "Column and row",
        "Each row carries a bar as wide as its share of the parent, so a sorted column reads as a bar chart.",
    )
    .child(block(
        "States",
        Some("columns::header, row, empty_note"),
        static_states(),
    ))
    .child(block(
        "Interactive",
        Some("the selection glides with motion::Tween; marking blends the bar from accent to danger"),
        div()
            .flex()
            .gap(px(24.0))
            .child(
                div()
                    .rounded(px(radius::CARD))
                    .overflow_hidden()
                    .border_1()
                    .border_color(palette().line)
                    .child(column_frame(header("h-live", "Users", "104 GB"), list)),
            )
            .child(controls.w(px(200.0)))
            .child(empty_column()),
    ))
    .into_any_element()
}

fn close_modal(this: &mut Showcase, window: &mut Window, cx: &mut Context<Showcase>) {
    this.dialog.modal = false;
    if !this.dialog_focus.close(window, cx) {
        window.focus(&this.focus, cx);
    }
    cx.notify();
}

fn confirm_dialog(
    view: &Showcase,
    cx: &mut Context<Showcase>,
    id: &'static str,
) -> gpui::Stateful<Div> {
    let p = palette();
    let modal = id == "modal";
    let initial = view.dialog_focus.initial().clone();
    let d = &view.dialog;
    let title = if d.permanent {
        "Delete 3 items permanently?"
    } else {
        "Move 3 items to the Recycle Bin?"
    };
    let (action, fill) = if d.permanent {
        ("Delete permanently", p.danger)
    } else {
        ("Move to Recycle Bin", p.accent)
    };
    let can = d.risky_ok;
    let items = [
        ("C:\\Users\\you\\Downloads\\old-installers", "12.4 GB"),
        ("C:\\Users\\you\\AppData\\Local\\Temp", "3.35 GB"),
        ("C:\\Users\\you\\Videos\\raw", "48.2 GB"),
    ]
    .map(|(a, b)| (a.to_owned(), b.to_owned()));
    dialog::confirm_panel(id, title)
        .child(dialog::subtitle("This frees about 63.9 GB."))
        .child(dialog::item_list(SharedString::from(format!("{id}-list")), items))
        .child(dialog::warning(
            "These look like system or profile folders. Deleting them can break Windows or your apps:",
            ["C:\\Users\\you\\AppData\\Local\\Temp".to_owned()],
        ))
        .child(
            dialog::checkbox(format!("{id}-risky"), "I understand, delete them anyway", d.risky_ok).on_click(
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.dialog.risky_ok = !this.dialog.risky_ok;
                    cx.notify();
                }),
            ),
        )
        .child(
            dialog::checkbox(
                format!("{id}-permanent"),
                "Delete permanently, skipping the Recycle Bin",
                d.permanent,
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.dialog.permanent = !this.dialog.permanent;
                cx.notify();
            })),
        )
        .child(
            dialog::actions()
                .child(
                    labelled(button(SharedString::from(format!("{id}-cancel")), "Cancel", true), "Cancel")
                        .when(modal, |b| b.track_focus(&initial))
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| close_modal(this, window, cx))),
                )
                .child(labelled(primary_button(SharedString::from(format!("{id}-go")), action, fill, can), action)),
        )
}

pub fn dialog_page(view: &mut Showcase, cx: &mut Context<Showcase>) -> AnyElement {
    let open = labelled(
        primary_button("open-modal", "Open as a modal…", palette().accent, true).on_click(
            cx.listener(|this, _: &ClickEvent, _, cx| {
                this.dialog.modal = true;
                cx.notify();
            }),
        ),
        "Open as a modal…",
    );
    page(
        "Confirmation dialog",
        "Destructive actions are reversible by default and always confirmed; the irreversible variant is opt-in.",
    )
    .child(block(
        "Inline and modal",
        Some("dialog::confirm_panel, subtitle, item_list, warning, checkbox, actions; tick the boxes"),
        div()
            .flex()
            .gap(px(24.0))
            .child(div().flex_none().bg(palette().canvas).p(px(8.0)).rounded(px(radius::CARD)).child(confirm_dialog(view, cx, "inline")))
            .child(
                div()
                    .w(px(240.0))
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(px(10.0))
                    .child(open)
                    .child(caption("dialog::backdrop with fade_in"))
                    .child(caption("dialog_focus::DialogFocus: focus starts"))
                    .child(caption("on Cancel and Tab stays inside;"))
                    .child(caption("Escape, Cancel or a click outside"))
                    .child(caption("closes it.")),
            ),
    ))
    .into_any_element()
}

pub fn dialog_overlay(
    view: &mut Showcase,
    window: &mut Window,
    cx: &mut Context<Showcase>,
) -> Option<AnyElement> {
    let now = view.now();
    let open = view.dialog.modal;
    let alpha = dialog::fade_in(&mut view.dialog.opened, open, now, window);
    if !open {
        return None;
    }
    if !view.dialog_focus.is_open() {
        cx.defer_in(window, |this, window, cx| {
            this.dialog_focus.open(None, window, cx)
        });
    }
    let body = confirm_dialog(view, cx, "modal").on_click(|_, _, cx| cx.stop_propagation());
    let shade = dialog::backdrop("backdrop", alpha, body)
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| close_modal(this, window, cx)));
    let cancel = cx.listener(|this, _: &DialogCancel, window, cx| close_modal(this, window, cx));
    Some(view.dialog_focus.scope(shade, cancel).into_any_element())
}

fn ease_curve() -> impl IntoElement {
    let p = palette();
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            let mut path = PathBuilder::stroke(px(2.0));
            for step in 0..=60 {
                let t = step as f32 / 60.0;
                let v = ease(f64::from(t), 1.0);
                let at = point(bounds.origin.x + px(t * w), bounds.origin.y + px(h - v * h));
                if step == 0 {
                    path.move_to(at);
                } else {
                    path.line_to(at);
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, p.accent);
            }
        },
    )
    .w(px(240.0))
    .h(px(120.0))
}

pub fn motion(view: &mut Showcase, window: &mut Window, cx: &mut Context<Showcase>) -> AnyElement {
    let p = palette();
    let now = view.now();
    let timing = Timing::default();
    let m = &view.motion;
    let level = m.level.value(now) as f32;
    let shown = m.panel.shown(now, &timing);
    if m.level.moving(now) || m.panel.moving(now, &timing) {
        window.request_animation_frame();
    }
    let slide = div()
        .relative()
        .w(px(COL_WIDTH))
        .h(px(80.0))
        .overflow_hidden()
        .rounded(px(radius::CARD))
        .bg(p.canvas)
        .border_1()
        .border_color(p.line)
        .child(
            div()
                .absolute()
                .top_0()
                .left(px(COL_WIDTH * (shown - 1.0)))
                .w(px(COL_WIDTH))
                .h_full()
                .opacity(shown)
                .bg(p.raised)
                .flex()
                .items_center()
                .justify_center()
                .child("A column sliding in"),
        );
    let toggle_label = if m.panel.live() && shown > 0.0 {
        "Close"
    } else {
        "Open"
    };
    page(
        "Motion",
        "Something moves only because the person did something. Ease-out cubic everywhere.",
    )
    .child(block(
        "Curve",
        Some("motion::ease: 1 - (1 - t)^3"),
        wrap_row(vec![
            stage().bg(p.canvas).child(ease_curve()).into_any_element(),
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(caption(format!(
                    "open {:.2} s, close {:.2} s (Timing::default)",
                    timing.open, timing.close
                )))
                .child(caption(format!("dialog fade {:.3} s", dialog::FADE)))
                .child(caption(format!(
                    "row highlight {HIGHLIGHT_TIME} s, mark blend {MARK_TIME} s"
                )))
                .into_any_element(),
        ]),
    ))
    .child(block(
        "Presence",
        Some("motion::Presence: opens over 0.20 s, closes over 0.13 s"),
        div()
            .flex()
            .items_center()
            .gap(px(20.0))
            .child(slide)
            .child(labelled(
                button("presence", toggle_label, true).on_click(cx.listener(
                    |this, _: &ClickEvent, _, cx| {
                        let now = this.now();
                        let panel = &mut this.motion.panel;
                        if panel.live() && panel.opened.is_finite() {
                            panel.closed = Some(now);
                        } else {
                            panel.opened = now;
                            panel.closed = None;
                        }
                        cx.notify();
                    },
                )),
                toggle_label,
            )),
    ))
    .child(block(
        "Tween",
        Some("motion::Tween glides a value to each new target"),
        div()
            .flex()
            .items_center()
            .gap(px(20.0))
            .child(div().w(px(360.0)).child(meter(level, p.accent)))
            .child(labelled_item(
                format!("{:.0}%", level * 100.0),
                labelled(
                    button("tween", "New target", true).on_click(cx.listener(
                        |this, _: &ClickEvent, _, cx| {
                            let now = this.now();
                            let next = if this.motion.level.target() > 0.5 {
                                0.15
                            } else {
                                0.9
                            };
                            this.motion.level.set(next, now);
                            cx.notify();
                        },
                    )),
                    "New target",
                ),
            )),
    ))
    .into_any_element()
}

pub fn title_bar_page() -> AnyElement {
    page(
        "Title bar",
        "This window's own title bar is chrome::title_bar; its outline is chrome::window_edges.",
    )
    .child(block(
        "Anatomy",
        Some("chrome::title_content holds the app's content; window buttons are added by the kit"),
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(caption("Drag anywhere on the bar to move the window; double-click toggles maximize."))
            .child(caption("Hover the window buttons: raised_hover, and danger for close, each with a tooltip."))
            .child(caption("When not maximized a 1-point outline in line_strong at 60% marks the window edge.")),
    ))
    .into_any_element()
}
