use gpui::{AnyElement, ClickEvent, Context, Role, Window, div, prelude::*, px};
use ui_kit_gpui::theme::{self, palette, radius};
use ui_kit_gpui::widgets::tip;
use ui_kit_gpui::{glyph, icons, snapshot};

use super::lines::{HEADER_HEIGHT, ROW_PAD, SIDE_MARGIN};
use super::model::Section;
use super::row::{Look, with_menu};
use super::{Sidebar, Spot, state_slot};

const ABOVE: f32 = 8.0;
const GAP: f32 = 10.0;
const FOLDER: f32 = 16.0;

pub(super) fn header(
    section: &Section,
    at: usize,
    look: &Look,
    window: &mut Window,
    cx: &mut Context<Sidebar>,
) -> AnyElement {
    let p = palette();
    let key = section.key.clone();
    let is_current = look.current == Some(Spot::Header(key.clone()));
    let count = section.rows.len();
    let mark = section.mark();
    let sign = section
        .collapsed
        .then(|| state_slot::of_section(at, mark, look, window, cx))
        .flatten();
    let told = section.tooltip.clone().unwrap_or(section.name.clone());
    let label = match mark.label().filter(|_| section.collapsed) {
        Some(mark) => format!("{}, {count}, {mark}", section.name),
        None => format!("{}, {count}", section.name),
    };
    let name = div()
        .flex_1()
        .min_w_0()
        .truncate()
        .font_weight(theme::MEDIUM)
        .text_size(px(theme::text::READING))
        .line_height(px(20.0))
        .child(section.name.clone());
    let chevron = if section.collapsed {
        icons::chevron(p.icon)
    } else {
        icons::chevron_down(p.icon)
    };
    let content = div()
        .size_full()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(GAP))
        .px(px(ROW_PAD))
        .rounded(px(radius::BUTTON))
        .text_color(if is_current { p.text_strong } else { p.text })
        .when(is_current, |d| d.bg(p.select))
        .when(!is_current, |d| d.hover(move |s| s.bg(p.control_hover)))
        .child(icons::glyph(glyph::FOLDER, FOLDER, p.icon_dim, cx))
        .child(name)
        .children(sign)
        .child(chevron);
    let row = div()
        .id(("section", at))
        .w_full()
        .h(px(HEADER_HEIGHT))
        .pt(px(ABOVE))
        .px(px(SIDE_MARGIN))
        .child(content);
    with_menu(row, Spot::Header(key.clone()), cx)
        .relative()
        .children(snapshot::control("section", &label, true))
        .role(Role::TreeItem)
        .aria_label(label)
        .aria_selected(is_current)
        .aria_expanded(!section.collapsed)
        .cursor_pointer()
        .tooltip(tip(told))
        .on_click(cx.listener(move |sidebar, event: &ClickEvent, _, cx| {
            if event.click_count() == 1 {
                sidebar.toggle(key.clone(), cx);
            }
        }))
        .into_any_element()
}
