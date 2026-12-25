use gpui::{Context, Div, FontWeight, Role, Stateful, div, prelude::*, px};
use ui_kit_gpui::theme::{self, palette, radius, space, text};
use ui_kit_gpui::widgets::{keycap, labelled_as, tip};
use ui_kit_gpui::{icons, snapshot};

use super::agents::Shown;
use super::keys::shortcut;
use super::{Pane, Side};

pub const ROW_HEIGHT: f32 = 32.0;
const ROW_LINE: f32 = 19.25;
const LIT_ALPHA: f32 = 0.09;

pub fn heading(name: &str) -> Div {
    div()
        .flex_none()
        .px(px(space::ITEM_X))
        .pt(px(space::ITEM_Y))
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .text_color(palette().text_dim)
        .truncate()
        .child(name.to_string())
}

pub fn agent(name: &str, is_first: bool) -> Div {
    div()
        .relative()
        .flex_none()
        .px(px(space::ITEM_X))
        .when(!is_first, |agent| agent.pt(px(space::INSET_PAD)))
        .pb(px(space::MENU_MARGIN))
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .font_weight(FontWeight::MEDIUM)
        .text_color(palette().text)
        .truncate()
        .children(snapshot::tag(format!("agent \"{name}\"")))
        .child(name.to_string())
}

pub fn blocked(reason: &str) -> Div {
    div()
        .flex_none()
        .px(px(space::ITEM_X))
        .pb(px(space::MENU_MARGIN))
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .text_color(palette().text_dim)
        .child(reason.to_string())
}

pub fn row(
    side: Side,
    line: usize,
    shown: &Shown,
    is_lit: bool,
    reason: Option<&str>,
    cx: &mut Context<Pane>,
) -> Stateful<Div> {
    let p = palette();
    let is_current = shown.is_current;
    let reason = reason.filter(|_| shown.is_blocked).map(str::to_string);
    let (kind, id, check) = match side {
        Side::Models => ("model", "options-model", p.text_dim),
        Side::Effort => ("effort", "options-level", p.text_strong),
    };
    let checked = if is_current { " checked" } else { "" };
    let lit = if is_lit { " selected" } else { "" };
    let disabled = if shown.is_blocked { " disabled" } else { "" };
    let tag = snapshot::tag(format!("{kind} \"{}\"{checked}{lit}{disabled}", shown.name));
    let label = match shown.agent {
        Some(agent) => format!("{}, {agent}", shown.name),
        None => shown.name.to_string(),
    };
    let name = div().min_w_0().truncate().child(shown.name.to_string());
    let check = is_current.then(|| icons::check(check));
    let keys = match side {
        Side::Models => shown.number.and_then(shortcut),
        Side::Effort => None,
    };
    let lit_fill = theme::tint(p.text, LIT_ALPHA);
    let space_between = div().flex_1();
    let choice = shown.choice.clone();
    let row = labelled_as(div().id((id, line)), Role::ListBoxOption, label)
        .aria_selected(is_current)
        .when(is_lit, |row| row.aria_active_descendant())
        .when_some(keys.as_ref(), |row, keys| {
            row.aria_keyshortcuts(keys.spoken.clone())
        })
        .relative()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(space::ITEM_X))
        .h(px(ROW_HEIGHT))
        .px(px(space::ITEM_X))
        .rounded(px(radius::MARK))
        .text_size(px(text::READING))
        .line_height(px(ROW_LINE))
        .when(is_lit, |row| row.bg(lit_fill))
        .children(tag)
        .child(name);
    let row = match side {
        Side::Models => row.children(check).child(space_between),
        Side::Effort => row.child(space_between).children(check),
    };
    let row = row.children(keys.map(|keys| keycap(keys.drawn)));
    if let Some(reason) = reason {
        return row
            .opacity(theme::DISABLED_ALPHA)
            .aria_description(reason.clone())
            .tooltip(tip(reason));
    }
    row.cursor_pointer()
        .hover(move |s| s.bg(lit_fill))
        .active(move |s| s.bg(p.control_active))
        .on_click(cx.listener(move |pane, _, window, cx| {
            pane.pick_value(side, choice.clone(), window, cx);
        }))
        .when_some(shown.about.map(str::to_string), |row, about| {
            row.tooltip(tip(about))
        })
}
