use gpui::{
    App, Context, Div, ElementId, Entity, SharedString, Stateful, Window, div, prelude::*, px,
};
use ui_kit_gpui::text_field::TextField;
use ui_kit_gpui::theme::{self, palette, space, text};
use ui_kit_gpui::widgets::{DisabledFill, button, labelled, primary_button, quiet_button, tip};

use super::Console;

const AREA_LINES: usize = 6;

pub type Field = Entity<TextField>;
pub type Why = Option<&'static str>;

pub enum Look {
    Primary,
    Plain,
    Quiet,
}

pub fn line(label: &'static str, text: &'static str, cx: &mut Context<Console>) -> Field {
    cx.new(|cx| TextField::new(cx).with_label(label).with_text(text))
}

pub fn area(
    label: &'static str,
    text: impl Into<SharedString>,
    cx: &mut Context<Console>,
) -> Field {
    let text = text.into();
    cx.new(|cx| {
        TextField::new(cx)
            .multiline(1, AREA_LINES)
            .with_label(label)
            .with_text(text)
    })
}

pub fn text_of(field: &Field, cx: &App) -> String {
    field.read(cx).text().to_string()
}

pub fn small(line: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .text_color(palette().text_dim)
        .child(line.into())
}

pub fn problem(line: impl Into<SharedString>) -> Div {
    small(line).text_color(palette().danger_text)
}

pub fn strong(line: impl Into<SharedString>) -> Div {
    div()
        .font_weight(theme::MEDIUM)
        .text_color(palette().text_strong)
        .child(line.into())
}

pub fn heading(line: &'static str) -> Div {
    div()
        .font_weight(theme::STRONG)
        .text_color(palette().text_strong)
        .child(line)
}

pub fn named(label: &'static str, field: impl IntoElement) -> Div {
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(space::MENU_MARGIN))
        .child(small(label))
        .child(field)
}

pub fn wrapping_row() -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(space::ITEM_X))
}

pub fn gated(
    element: Stateful<Div>,
    why: Why,
    cx: &Context<Console>,
    press: impl Fn(&mut Console, &mut Window, &mut Context<Console>) + 'static,
) -> Stateful<Div> {
    match why {
        Some(why) => element.hoverable_tooltip(tip(why)),
        None => {
            let pressed = cx.listener(move |console, _, window, cx| press(console, window, cx));
            element.on_click(pressed)
        }
    }
}

pub fn plain(id: impl Into<ElementId>, label: &'static str, enabled: bool) -> Stateful<Div> {
    button(id, label, enabled).when(!enabled, |b| {
        let off = DisabledFill::of(palette());
        b.border_color(off.edge).text_color(off.label)
    })
}

pub fn press(
    look: Look,
    id: impl Into<ElementId>,
    label: &'static str,
    why: Why,
    cx: &Context<Console>,
    pressed: impl Fn(&mut Console, &mut Window, &mut Context<Console>) + 'static,
) -> Stateful<Div> {
    let enabled = why.is_none();
    let made = match look {
        Look::Primary => primary_button(id, label, palette().primary, enabled),
        Look::Plain => plain(id, label, enabled),
        Look::Quiet => quiet_button(id, label, enabled),
    };
    gated(labelled(made, label), why, cx, pressed)
}

pub fn chosen<F>(
    cx: &Context<Console>,
    choose: F,
) -> impl Fn(usize, &mut Window, &mut App) + 'static + use<F>
where
    F: Fn(&mut Console, usize) + 'static,
{
    let console = cx.entity().downgrade();
    move |at, _, cx| {
        let _ = console.update(cx, |console, cx| {
            choose(console, at);
            cx.notify();
        });
    }
}
