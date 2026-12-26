use gpui::{AnyElement, ClickEvent, Context, Div, ElementId, Role, Window, div, prelude::*, px};
use ui_kit_gpui::theme::{self, palette, radius};
use ui_kit_gpui::widgets::{labelled, tip, tip_above};
use ui_kit_gpui::{glyph, icons, snapshot};

use super::lines::{HEADER_HEIGHT, ROW_PAD, SIDE_MARGIN};
use super::model::{Section, SectionKey};
use super::row::{Look, ring, with_menu};
use super::tree::dragging::{Landing, receiving, source_of_group};
use super::{Sidebar, SidebarEvent, Spot, state_slot};

const ABOVE: f32 = 8.0;
const GAP: f32 = 10.0;
const FOLDER: f32 = 16.0;
const GROUP: &str = "sidebar-section";
const SLOT: f32 = 20.0;
const PLUS: f32 = 14.0;

fn id_of(key: &SectionKey) -> ElementId {
    match key {
        SectionKey::Group(group) => ("group-section", group.0).into(),
        SectionKey::Folder(folder) => {
            ElementId::Name(format!("folder-section {}", folder.display()).into())
        }
        SectionKey::Settled => "settled-section".into(),
    }
}

fn end_slot(section: &Section, at: usize, cx: &mut Context<Sidebar>) -> Div {
    let p = palette();
    let count = section.collapsed.then(|| section.rows.len().to_string());
    let slot = div()
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_end()
        .h(px(SLOT))
        .min_w(px(SLOT))
        .text_size(px(theme::text::SMALL))
        .text_color(p.text_dim);
    let key = section.key.clone();
    let told = format!("New thread in {}", section.name);
    let plus = labelled(div().id(("section-new-thread", at)), told.clone())
        .absolute()
        .top_0()
        .right_0()
        .size(px(SLOT))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius::ROW))
        .invisible()
        .group_hover(GROUP, |s| s.visible())
        .hover(move |s| s.bg(p.control_active))
        .children(snapshot::control("new thread", &told, true))
        .child(icons::glyph(glyph::PLUS, PLUS, p.icon, cx))
        .tooltip(tip(told))
        .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
            cx.stop_propagation();
            cx.emit(match &key {
                SectionKey::Group(group) => SidebarEvent::NewThreadInGroup(*group),
                SectionKey::Folder(folder) => SidebarEvent::NewThreadIn(folder.clone()),
                SectionKey::Settled => return,
            });
        }));
    let count = count.map(|count| div().group_hover(GROUP, |s| s.invisible()).child(count));
    slot.children(count).child(plus)
}

pub(super) fn header(
    section: &Section,
    at: usize,
    look: &Look,
    landing: Landing,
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
        .relative()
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
        .child(end_slot(section, at, cx))
        .child(chevron)
        .when(is_current && look.has_ring, |d| {
            d.child(ring(radius::BUTTON))
        });
    let content = receiving(content, radius::BUTTON, landing, cx);
    let row = div()
        .id(id_of(&key))
        .group(GROUP)
        .w_full()
        .h(px(HEADER_HEIGHT))
        .pt(px(ABOVE))
        .px(px(SIDE_MARGIN))
        .child(content);
    let row = match key {
        SectionKey::Group(group) => source_of_group(row, group, section.name.clone(), cx),
        SectionKey::Folder(_) | SectionKey::Settled => row,
    };
    with_menu(row, Spot::Header(key.clone()), cx)
        .relative()
        .children(snapshot::control("section", &label, true))
        .role(Role::TreeItem)
        .aria_label(label)
        .aria_level(1)
        .aria_selected(is_current)
        .aria_expanded(!section.collapsed)
        .cursor_pointer()
        .when(!cx.has_active_drag(), |row| tip_above(row, told))
        .on_click(cx.listener(move |sidebar, event: &ClickEvent, _, cx| {
            if event.click_count() == 1 {
                sidebar.toggle(key.clone(), cx);
            }
        }))
        .into_any_element()
}
