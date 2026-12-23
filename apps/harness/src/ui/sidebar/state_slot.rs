use gpui::{AnyElement, Context, Div, FontWeight, Rgba, Window, div, prelude::*, px};
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::theme::{palette, text};
use ui_kit_gpui::widgets::tip;
use ui_kit_gpui::{glyph, icons};

use super::Sidebar;
use super::age::age;
use super::model::{Mark, Row};
use super::row::{Look, TITLE_LINE};

const MARK_SIZE: f32 = 14.0;
const DISC_TEXT: f32 = 9.0;
const DISC_SIZE: f32 = 13.0;
const WORD_GAP: f32 = 4.0;

struct Sign {
    glyph: Option<char>,
    disc: Option<&'static str>,
    word: &'static str,
    color: Rgba,
}

fn sign_of(mark: Mark) -> Option<Sign> {
    let p = palette();
    let (glyph, disc, word, color) = match mark {
        Mark::None => return None,
        Mark::Finished => (None, Some("✓"), "Finished", p.success),
        Mark::Working => (None, None, "Working", p.accent),
        Mark::Failed => (None, Some("!"), "Failed", p.danger_text),
        Mark::Asking => (None, Some("?"), "Question", p.asking),
        Mark::Waiting => (Some(glyph::SHIELD), None, "Permission", p.modified),
    };
    Some(Sign {
        glyph,
        disc,
        word,
        color,
    })
}

fn disc(sign: &Sign, mark: &'static str) -> Div {
    let ink = palette().sidebar;
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(DISC_SIZE))
        .rounded_full()
        .bg(sign.color)
        .text_color(ink)
        .text_size(px(DISC_TEXT))
        .line_height(px(DISC_SIZE))
        .font_weight(FontWeight::BOLD)
        .child(mark)
}

fn symbol(sign: &Sign, now: f64, window: &mut Window, cx: &mut Context<Sidebar>) -> AnyElement {
    if let Some(mark) = sign.disc {
        return disc(sign, mark).into_any_element();
    }
    match sign.glyph {
        Some(code) => icons::glyph(code, MARK_SIZE, sign.color, cx).into_any_element(),
        None => {
            window.request_animation_frame();
            spinner(now, MARK_SIZE, sign.color).into_any_element()
        }
    }
}

fn slot() -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(WORD_GAP))
        .text_size(px(text::SMALL))
        .line_height(px(TITLE_LINE))
}

pub(super) fn of_section(
    at: usize,
    mark: Mark,
    look: &Look,
    window: &mut Window,
    cx: &mut Context<Sidebar>,
) -> Option<AnyElement> {
    let (sign, label) = (sign_of(mark)?, mark.label()?);
    let slot = slot()
        .id(("section-mark", at))
        .tooltip(tip(label))
        .child(symbol(&sign, look.now, window, cx));
    Some(slot.into_any_element())
}

pub(super) fn of_thread(
    row: &Row,
    look: &Look,
    window: &mut Window,
    cx: &mut Context<Sidebar>,
) -> Option<AnyElement> {
    let Some((sign, label)) = sign_of(row.mark).zip(row.mark.label()) else {
        let age = age(row.used, look.clock)?;
        let slot = slot().text_color(palette().text_dim).child(age);
        return Some(slot.into_any_element());
    };
    let slot = slot()
        .id(("thread-mark", row.id.0))
        .text_color(sign.color)
        .tooltip(tip(label))
        .child(symbol(&sign, look.now, window, cx))
        .child(sign.word);
    Some(slot.into_any_element())
}
