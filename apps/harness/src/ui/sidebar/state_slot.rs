use gpui::{
    AnyElement, ClickEvent, Context, Div, MouseButton, Rgba, Stateful, Window, div, prelude::*, px,
};
use ui_kit_gpui::theme::{DISABLED_ALPHA, palette, radius, text};
use ui_kit_gpui::widgets::{labelled, tip};
use ui_kit_gpui::{glyph, icons, snapshot};

use super::age::age;
use super::model::{Mark, Row};
use super::row::{Look, TITLE_LINE};
use super::{Sidebar, drafts};
use crate::ui::sign;

pub(super) const ROW_GROUP: &str = "sidebar-thread";
pub(super) const STILL_ACTIVE: &str = "Can be settled when its agent has finished.";
const WORD_GAP: f32 = 4.0;
const BUTTON: f32 = 20.0;
const BUTTON_GLYPH: f32 = 14.0;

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
        Mark::Held => (Some(glyph::CHAT), None, "Message", p.modified),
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

fn symbol(sign: &Sign, now: f64, window: &mut Window, cx: &mut Context<Sidebar>) -> AnyElement {
    if let Some(mark) = sign.disc {
        return sign::disc(mark, sign.color, palette().sidebar).into_any_element();
    }
    match sign.glyph {
        Some(code) => icons::glyph(code, sign::SIZE, sign.color, cx).into_any_element(),
        None => sign::working(now, sign.color, window).into_any_element(),
    }
}

pub(super) fn slot() -> Div {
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

pub(super) fn hover_button(
    row: &Row,
    kind: &'static str,
    code: char,
    does: &'static str,
    refused: Option<&'static str>,
    cx: &Context<Sidebar>,
) -> Stateful<Div> {
    let p = palette();
    let is_offered = refused.is_none();
    let label = format!("{does} {}", row.title);
    labelled(div().id((kind, row.id.0)), label.clone())
        .absolute()
        .top_0()
        .right_0()
        .size(px(BUTTON))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius::ROW))
        .invisible()
        .group_hover(ROW_GROUP, |s| s.visible())
        .map(|b| {
            if is_offered {
                b.hover(move |s| s.bg(p.control_active))
            } else {
                b.opacity(DISABLED_ALPHA)
            }
        })
        .children(snapshot::control(kind, &label, is_offered))
        .child(icons::glyph(code, BUTTON_GLYPH, p.icon, cx))
        .tooltip(tip(refused.unwrap_or(does)))
        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
}

fn aside_button(row: &Row, look: &Look, cx: &mut Context<Sidebar>) -> Stateful<Div> {
    let id = row.id;
    let button = if look.is_settled {
        hover_button(row, "bring back", glyph::UNDO, "Bring back", None, cx)
    } else {
        let refused = row.mark.is_active().then_some(STILL_ACTIVE);
        hover_button(row, "settle", glyph::CHECK_CIRCLE, "Settle", refused, cx)
    };
    button.on_click(cx.listener(move |sidebar, event: &ClickEvent, _, cx| {
        cx.stop_propagation();
        if event.click_count() == 1 {
            sidebar.turn_aside(id, cx);
        }
    }))
}

pub(super) fn ending(
    row: &Row,
    look: &Look,
    window: &mut Window,
    cx: &mut Context<Sidebar>,
) -> Div {
    let is_dragging = cx.has_active_drag();
    let state = of_thread(row, look, window, cx).map(|state| {
        div()
            .flex()
            .flex_shrink_1()
            .justify_end()
            .min_w(px(sign::SIZE))
            .when(!is_dragging, |d| {
                d.group_hover(ROW_GROUP, |s| s.invisible())
            })
            .child(state)
    });
    let button = (!is_dragging).then(|| {
        if row.is_draft {
            drafts::discard_button(row, cx)
        } else {
            aside_button(row, look, cx)
        }
    });
    div()
        .relative()
        .flex()
        .flex_shrink_1()
        .items_center()
        .justify_end()
        .h(px(TITLE_LINE))
        .min_w(px(BUTTON))
        .children(state)
        .children(button)
}

fn of_thread(
    row: &Row,
    look: &Look,
    window: &mut Window,
    cx: &mut Context<Sidebar>,
) -> Option<AnyElement> {
    let mark = row.shown_mark();
    let Some((sign, label)) = sign_of(mark).zip(mark.label()) else {
        if row.is_draft {
            return Some(drafts::word());
        }
        let age = age(row.used, look.clock)?;
        let slot = slot().text_color(palette().text_dim).child(age);
        return Some(slot.into_any_element());
    };
    let shown = div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(TITLE_LINE))
        .child(symbol(&sign, look.now, window, cx));
    let word = div().flex_none().whitespace_nowrap().child(sign.word);
    let slot = div()
        .id(("thread-mark", row.id.0))
        .flex()
        .flex_shrink_1()
        .flex_wrap()
        .content_start()
        .justify_end()
        .gap(px(WORD_GAP))
        .h(px(TITLE_LINE))
        .min_w(px(sign::SIZE))
        .overflow_hidden()
        .text_size(px(text::SMALL))
        .line_height(px(TITLE_LINE))
        .text_color(sign.color)
        .tooltip(tip(label))
        .child(shown)
        .child(word);
    Some(slot.into_any_element())
}
