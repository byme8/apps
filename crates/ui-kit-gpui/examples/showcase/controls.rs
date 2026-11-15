use gpui::{
    AnyElement, ClickEvent, Context, DismissEvent, Entity, MouseButton, MouseDownEvent,
    SharedString, Subscription, Window, div, prelude::*, px,
};
use ui_kit_gpui::dialog::{SelectRadio, checkbox, on_select, radio};
use ui_kit_gpui::glyph;
use ui_kit_gpui::menu::{ContextMenu, MenuItem};
use ui_kit_gpui::number_field::{NumberField, NumberFieldEvent};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};
use ui_kit_gpui::theme::{palette, radius};
use ui_kit_gpui::widgets::{divider, icon_button, labelled, tip};

use crate::Showcase;
use crate::page::{block, caption, labelled_item, page, wrap_row};

const RATES: [&str; 3] = ["44.1 kHz", "48 kHz", "96 kHz"];

pub struct ControlsDemo {
    pub name: Entity<TextField>,
    empty: Entity<TextField>,
    time: Entity<NumberField>,
    gain: Entity<NumberField>,
    menu: Option<Entity<ContextMenu>>,
    rate: usize,
    snap: bool,
    text_log: SharedString,
    number_log: SharedString,
    menu_log: SharedString,
    subscriptions: Vec<Subscription>,
}

fn time_text(seconds: f64) -> String {
    let ms = (seconds * 1000.0).round() as i64;
    format!("{}:{:02}.{:03}", ms / 60_000, ms / 1000 % 60, ms % 1000)
}

fn time_parse(s: &str) -> Option<f64> {
    let s = s.trim();
    match s.split_once(':') {
        Some((m, rest)) => Some(m.trim().parse::<f64>().ok()? * 60.0 + rest.trim().parse::<f64>().ok()?),
        None => s.parse().ok(),
    }
}

fn gain_text(db: f64) -> String {
    format!("{db:+.1} dB")
}

fn gain_parse(s: &str) -> Option<f64> {
    s.trim().trim_end_matches("dB").trim().parse().ok()
}

impl ControlsDemo {
    pub fn new(window: &mut Window, cx: &mut Context<Showcase>) -> Self {
        let name = cx.new(|cx| TextField::new(cx).with_text("Take 3, vocals").with_label("Track name"));
        let empty = cx.new(|cx| TextField::new(cx).with_placeholder("Search microphones").with_label("Search"));
        let time = cx.new(|cx| {
            NumberField::new(83.25, 0.0..=3600.0, 0.01, time_text, time_parse, window, cx).with_label("Start")
        });
        let gain = cx.new(|cx| {
            NumberField::new(-3.0, -60.0..=12.0, 0.1, gain_text, gain_parse, window, cx).with_label("Gain")
        });
        let mut subscriptions = Vec::new();
        for (field, which) in [(&name, "name"), (&empty, "search")] {
            subscriptions.push(cx.subscribe(field, move |this: &mut Showcase, field, e: &TextFieldEvent, cx| {
                let text = field.read(cx).text().to_owned();
                this.controls.text_log = format!("{which}: {e:?} \"{text}\"").into();
                cx.notify();
            }));
        }
        for (field, which) in [(&time, "start"), (&gain, "gain")] {
            subscriptions.push(cx.subscribe(field, move |this: &mut Showcase, _, e: &NumberFieldEvent, cx| {
                this.controls.number_log = format!("{which}: {e:?}").into();
                cx.notify();
            }));
        }
        Self {
            name,
            empty,
            time,
            gain,
            menu: None,
            rate: 1,
            snap: true,
            text_log: "Type, select, copy, paste; Enter submits, Escape cancels.".into(),
            number_log: "Drag sideways to scrub, click to type.".into(),
            menu_log: "Right-click the area.".into(),
            subscriptions,
        }
    }
}

fn open_menu(this: &mut Showcase, e: &MouseDownEvent, window: &mut Window, cx: &mut Context<Showcase>) {
    let view = cx.entity().downgrade();
    let say = move |what: &'static str| {
        let view = view.clone();
        move |_: &mut Window, cx: &mut gpui::App| {
            let _ = view.update(cx, |this, cx| {
                this.controls.menu_log = format!("Chose \"{what}\"").into();
                cx.notify();
            });
        }
    };
    let items = vec![
        MenuItem::action("Cut", true, say("Cut")),
        MenuItem::action("Copy", true, say("Copy")),
        MenuItem::action("Paste", false, say("Paste")),
        MenuItem::separator(),
        MenuItem::submenu(
            "Move to track",
            true,
            vec![
                MenuItem::action("Track 1", true, say("Track 1")),
                MenuItem::action("Track 2", true, say("Track 2")),
                MenuItem::submenu("New track", true, vec![MenuItem::action("Mono", true, say("Mono")), MenuItem::action("Stereo", true, say("Stereo"))]),
            ],
        ),
        MenuItem::submenu("Export", false, Vec::new()),
        MenuItem::separator(),
        MenuItem::action("Delete", true, say("Delete")),
    ];
    let menu = cx.new(|cx| ContextMenu::new(e.position, items, window, cx));
    this.controls.subscriptions.push(cx.subscribe(&menu, |this: &mut Showcase, _, _: &DismissEvent, cx| {
        this.controls.menu = None;
        cx.notify();
    }));
    this.controls.menu = Some(menu);
    cx.notify();
}

pub fn controls(view: &Showcase, cx: &mut Context<Showcase>) -> AnyElement {
    let p = palette();
    let d = &view.controls;
    let ib = |id: &'static str, g: char, color, enabled: bool, name: &'static str| {
        labelled(icon_button(id, g, color, enabled).tooltip(tip(name)), name).into_any_element()
    };
    let toolbar = div()
        .flex()
        .items_center()
        .gap(px(4.0))
        .child(ib("ib-new", glyph::FILE_PLUS, None, true, "New"))
        .child(ib("ib-open", glyph::FOLDER_OPEN, None, true, "Open"))
        .child(ib("ib-save", glyph::FLOPPY_DISK, None, true, "Save"))
        .child(divider())
        .child(ib("ib-import", glyph::IMPORT, None, true, "Import"))
        .child(ib("ib-export", glyph::EXPORT, None, true, "Export the mix"))
        .child(divider())
        .child(ib("ib-undo", glyph::UNDO, None, true, "Undo"))
        .child(ib("ib-redo", glyph::REDO, None, false, "Redo"));
    let all = [
        ("microphone", glyph::MICROPHONE),
        ("caret up", glyph::CARET_UP),
        ("caret down", glyph::CARET_DOWN),
        ("play", glyph::PLAY),
        ("stop", glyph::STOP),
        ("record", glyph::RECORD),
        ("speaker muted", glyph::SPEAKER_MUTED),
        ("speaker high", glyph::SPEAKER_HIGH),
        ("headphones", glyph::HEADPHONES),
        ("scissors", glyph::SCISSORS),
        ("crop", glyph::CROP),
        ("x", glyph::X),
        ("split horizontal", glyph::SPLIT_HORIZONTAL),
        ("magnet", glyph::MAGNET),
        ("arrows out horizontal", glyph::ARROWS_OUT_HORIZONTAL),
        ("zoom in", glyph::ZOOM_IN),
        ("zoom out", glyph::ZOOM_OUT),
        ("trash", glyph::TRASH),
    ];
    let glyphs = all
        .iter()
        .enumerate()
        .map(|(i, &(name, g))| {
            labelled_item(name, labelled(icon_button(("ib-all", i), g, None, true).tooltip(tip(name)), name))
                .into_any_element()
        })
        .collect();
    let states = wrap_row(vec![
        labelled_item("default", ib("st-default", glyph::PLAY, None, true, "Play")).into_any_element(),
        labelled_item("danger (record)", ib("st-record", glyph::RECORD, Some(p.danger), true, "Record")).into_any_element(),
        labelled_item("danger_text (muted)", ib("st-muted", glyph::SPEAKER_MUTED, Some(p.danger_text), true, "Unmute")).into_any_element(),
        labelled_item("accent (snapping on)", ib("st-snap", glyph::MAGNET, Some(p.accent), true, "Snapping")).into_any_element(),
        labelled_item("success (solo)", ib("st-solo", glyph::HEADPHONES, Some(p.success), true, "Solo")).into_any_element(),
        labelled_item("disabled", ib("st-off", glyph::SCISSORS, None, false, "Cut")).into_any_element(),
    ]);

    let mut radios = div().flex().flex_col().gap(px(4.0));
    for (i, rate) in RATES.into_iter().enumerate() {
        radios = radios.child(on_select(
            radio(format!("rate-{i}"), rate, d.rate == i),
            cx.listener(move |this, _: &SelectRadio, _, cx| {
                this.controls.rate = i;
                cx.notify();
            }),
        ));
    }
    let toggles = div()
        .flex()
        .gap(px(40.0))
        .child(labelled_item("dialog::radio", radios))
        .child(labelled_item(
            "dialog::checkbox, for comparison",
            checkbox("snap", "Snap to zero crossings", d.snap).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.controls.snap = !this.controls.snap;
                cx.notify();
            })),
        ));

    let fields = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .gap(px(20.0))
                .child(labelled_item("with text", div().w(px(240.0)).child(d.name.clone())))
                .child(labelled_item("empty, placeholder", div().w(px(240.0)).child(d.empty.clone()))),
        )
        .child(caption(d.text_log.clone()));
    let numbers = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .gap(px(20.0))
                .child(labelled_item("time, m:ss.mmm, 0.01 s per point", div().w(px(110.0)).child(d.time.clone())))
                .child(labelled_item("gain, -60 to +12 dB, 0.1 per point", div().w(px(110.0)).child(d.gain.clone()))),
        )
        .child(caption(d.number_log.clone()));
    let target = div()
        .id("menu-target")
        .flex()
        .items_center()
        .justify_center()
        .w(px(360.0))
        .h(px(120.0))
        .rounded(px(radius::CARD))
        .border_1()
        .border_color(p.line_strong)
        .bg(p.canvas)
        .text_color(p.text_dim)
        .on_mouse_down(MouseButton::Right, cx.listener(open_menu))
        .child("Right-click here");
    let menu = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(target)
        .child(caption(d.menu_log.clone()))
        .children(d.menu.clone());

    page(
        "Controls",
        "The editing controls Audio Recorder needs: icon buttons, radios, text and number fields, context menus.",
    )
    .child(block("Icon buttons in a toolbar", Some("widgets::icon_button, widgets::divider; Redo disabled"), toolbar))
    .child(block("Icon button colours and states", Some("the glyph takes the button's text colour unless one is passed"), states))
    .child(block("Every glyph", Some("ui_kit_gpui::glyph"), wrap_row(glyphs)))
    .child(block("Radio", Some("click to choose"), toggles))
    .child(block("Text field", Some("text_field::TextField; line_strong edge while focused"), fields))
    .child(block("Number field", Some("number_field::NumberField; emits Changed, EditStarted, EditEnded"), numbers))
    .child(block("Context menu", Some("menu::ContextMenu; submenus open on hover, Escape or an outside click closes"), menu))
    .into_any_element()
}
