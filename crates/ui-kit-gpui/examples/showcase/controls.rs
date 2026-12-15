use gpui::{
    AnyElement, ClickEvent, Context, Entity, SharedString, Subscription, Window, div, prelude::*,
    px,
};
use ui_kit_gpui::dialog::{
    SelectRadio, checkbox, checkbox_enabled, on_select, radio, radio_enabled, radio_group,
};
use ui_kit_gpui::glyph;
use ui_kit_gpui::number_field::{NumberField, NumberFieldEvent};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};
use ui_kit_gpui::theme::palette;
use ui_kit_gpui::widgets::{divider, icon_button, labelled, tip};

use crate::Showcase;
use crate::page::{block, caption, labelled_item, page, wrap_row};

const RATES: [&str; 3] = ["44.1 kHz", "48 kHz", "96 kHz"];

pub struct ControlsDemo {
    pub name: Entity<TextField>,
    empty: Entity<TextField>,
    locked: Entity<TextField>,
    notes: Entity<TextField>,
    time: Entity<NumberField>,
    gain: Entity<NumberField>,
    frozen: Entity<NumberField>,
    rate: usize,
    snap: bool,
    text_log: SharedString,
    number_log: SharedString,
    _subscriptions: Vec<Subscription>,
}

fn time_text(seconds: f64) -> String {
    let ms = (seconds * 1000.0).round() as i64;
    format!("{}:{:02}.{:03}", ms / 60_000, ms / 1000 % 60, ms % 1000)
}

fn time_parse(s: &str) -> Option<f64> {
    let s = s.trim();
    match s.split_once(':') {
        Some((m, rest)) => {
            Some(m.trim().parse::<f64>().ok()? * 60.0 + rest.trim().parse::<f64>().ok()?)
        }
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
        let name = cx.new(|cx| {
            TextField::new(cx)
                .with_text("Take 3, vocals")
                .with_label("Track name")
        });
        let empty = cx.new(|cx| {
            TextField::new(cx)
                .with_placeholder("Search microphones")
                .with_label("Search")
        });
        let locked = cx.new(|cx| {
            TextField::new(cx)
                .with_text("Recorded with USB Audio")
                .with_label("Source")
                .disabled(true)
        });
        let time = cx.new(|cx| {
            NumberField::new(83.25, 0.0..=3600.0, 0.01, time_text, time_parse, window, cx)
                .with_label("Start")
        });
        let gain = cx.new(|cx| {
            NumberField::new(-3.0, -60.0..=12.0, 0.1, gain_text, gain_parse, window, cx)
                .with_label("Gain")
        });
        let frozen = cx.new(|cx| {
            NumberField::new(0.0, -60.0..=12.0, 0.1, gain_text, gain_parse, window, cx)
                .with_label("Master gain")
                .disabled(true, cx)
        });
        let mut subscriptions = Vec::new();
        for (field, which) in [(&name, "name"), (&empty, "search")] {
            subscriptions.push(cx.subscribe(
                field,
                move |this: &mut Showcase, field, e: &TextFieldEvent, cx| {
                    let text = field.read(cx).text().to_owned();
                    this.controls.text_log = format!("{which}: {e:?} \"{text}\"").into();
                    cx.notify();
                },
            ));
        }
        for (field, which) in [(&time, "start"), (&gain, "gain")] {
            subscriptions.push(cx.subscribe(
                field,
                move |this: &mut Showcase, _, e: &NumberFieldEvent, cx| {
                    this.controls.number_log = format!("{which}: {e:?}").into();
                    cx.notify();
                },
            ));
        }
        Self {
            name,
            empty,
            locked,
            notes: crate::multiline_demo::notes(cx),
            time,
            gain,
            frozen,
            rate: 1,
            snap: true,
            text_log: "Type, select, copy, paste; Enter submits, Escape cancels.".into(),
            number_log: "Drag sideways to scrub, click to type.".into(),
            _subscriptions: subscriptions,
        }
    }
}

fn ib(
    id: &'static str,
    g: char,
    color: Option<gpui::Rgba>,
    enabled: bool,
    name: &'static str,
) -> AnyElement {
    labelled(
        icon_button(id, g, color, enabled).hoverable_tooltip(tip(name)),
        name,
    )
    .into_any_element()
}

pub fn toolbar() -> AnyElement {
    let p = palette();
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
        ("arrows out", glyph::ARROWS_OUT_HORIZONTAL),
        ("zoom in", glyph::ZOOM_IN),
        ("zoom out", glyph::ZOOM_OUT),
        ("trash", glyph::TRASH),
        ("shield", glyph::SHIELD),
        ("chart line", glyph::CHART_LINE),
        ("list", glyph::LIST),
    ];
    let glyphs = all
        .iter()
        .enumerate()
        .map(|(i, &(name, g))| {
            labelled_item(
                name,
                labelled(
                    icon_button(("ib-all", i), g, None, true).hoverable_tooltip(tip(name)),
                    name,
                ),
            )
            .w(px(96.0))
            .into_any_element()
        })
        .collect();
    let states = wrap_row(vec![
        labelled_item("default", ib("st-default", glyph::PLAY, None, true, "Play"))
            .into_any_element(),
        labelled_item(
            "danger (record)",
            ib("st-record", glyph::RECORD, Some(p.danger), true, "Record"),
        )
        .into_any_element(),
        labelled_item(
            "danger_text (muted)",
            ib(
                "st-muted",
                glyph::SPEAKER_MUTED,
                Some(p.danger_text),
                true,
                "Unmute",
            ),
        )
        .into_any_element(),
        labelled_item(
            "accent (snapping on)",
            ib("st-snap", glyph::MAGNET, Some(p.accent), true, "Snapping"),
        )
        .into_any_element(),
        labelled_item(
            "success (solo)",
            ib("st-solo", glyph::HEADPHONES, Some(p.success), true, "Solo"),
        )
        .into_any_element(),
        labelled_item(
            "disabled",
            ib("st-off", glyph::SCISSORS, None, false, "Cut"),
        )
        .into_any_element(),
    ]);
    page(
        "Toolbar and icon buttons",
        "Icon buttons are the height of every other control and always carry a tooltip.",
    )
    .child(block(
        "Icon buttons in a toolbar",
        Some("widgets::icon_button, widgets::divider; Redo disabled"),
        toolbar,
    ))
    .child(block(
        "Colours and states",
        Some("the glyph takes the button's text colour unless one is passed"),
        states,
    ))
    .child(block(
        "Every glyph",
        Some("ui_kit_gpui::glyph"),
        wrap_row(glyphs),
    ))
    .into_any_element()
}

pub fn toggles(view: &Showcase, cx: &mut Context<Showcase>) -> AnyElement {
    let d = &view.controls;
    let mut radios = radio_group("rates", "Sample rate")
        .flex()
        .flex_col()
        .gap(px(4.0));
    for (i, rate) in RATES.into_iter().enumerate() {
        radios = radios.child(on_select(
            radio(format!("rate-{i}"), rate, d.rate == i),
            cx.listener(move |this, _: &SelectRadio, _, cx| {
                this.controls.rate = i;
                cx.notify();
            }),
        ));
    }
    let snap = checkbox("snap", "Snap to zero crossings", d.snap).on_click(cx.listener(
        |this, _: &ClickEvent, _, cx| {
            this.controls.snap = !this.controls.snap;
            cx.notify();
        },
    ));
    let enabled = div()
        .flex()
        .gap(px(48.0))
        .child(labelled_item(
            "dialog::radio in dialog::radio_group; arrows move and select",
            radios,
        ))
        .child(labelled_item("dialog::checkbox; click or Space", snap));
    let disabled = div()
        .flex()
        .gap(px(48.0))
        .child(labelled_item(
            "radio_enabled(.., false)",
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(radio_enabled("off-r1", "Mono", true, false))
                .child(radio_enabled("off-r2", "Stereo", false, false)),
        ))
        .child(labelled_item(
            "checkbox_enabled(.., false)",
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(checkbox_enabled(
                    "off-c1",
                    "Keep the original file",
                    true,
                    false,
                ))
                .child(checkbox_enabled(
                    "off-c2",
                    "Normalise on export",
                    false,
                    false,
                )),
        ));
    page(
        "Checkbox and radio",
        "A 1 px text_dim edge on the mark; hover lifts it, a press fills it select. Tab reaches each one.",
    )
    .child(block("Enabled", Some("the row is the hit target and carries the focus ring"), enabled))
    .child(block("Disabled", Some("no hover, no press, no Tab stop"), disabled))
    .into_any_element()
}

pub fn fields(view: &Showcase) -> AnyElement {
    let d = &view.controls;
    let field = |label: &'static str, width: f32, el: AnyElement| {
        labelled_item(label, div().w(px(width)).child(el))
    };
    let texts = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .gap(px(20.0))
                .child(field("with text", 240.0, d.name.clone().into_any_element()))
                .child(field(
                    "empty, placeholder",
                    240.0,
                    d.empty.clone().into_any_element(),
                ))
                .child(field(
                    "disabled",
                    240.0,
                    d.locked.clone().into_any_element(),
                )),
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
                .child(field(
                    "time, m:ss.mmm, 0.01 s per point",
                    110.0,
                    d.time.clone().into_any_element(),
                ))
                .child(field(
                    "gain, -60 to +12 dB, 0.1 per point",
                    110.0,
                    d.gain.clone().into_any_element(),
                ))
                .child(field(
                    "disabled",
                    110.0,
                    d.frozen.clone().into_any_element(),
                )),
        )
        .child(caption(d.number_log.clone()));
    page(
        "Text and number fields",
        "A 1 px line edge at rest; hover and focus raise it to text_dim. A focused text field shows the ring.",
    )
    .child(block("Text field", Some("text_field::TextField; TextField::disabled(true) on the right"), texts))
    .child(crate::multiline_demo::notes_block(&d.notes))
    .child(block(
        "Number field",
        Some("number_field::NumberField; emits Changed, EditStarted, EditEnded; NumberField::disabled(true, cx)"),
        numbers,
    ))
    .into_any_element()
}
