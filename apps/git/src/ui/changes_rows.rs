use gpui::{AnyElement, ClickEvent, Context, Div, Stateful, Window, div, prelude::*, px};
use ui_kit_gpui::columns::ROW_HEIGHT;
use ui_kit_gpui::file_icons::{file_icon, icon};
use ui_kit_gpui::glyph;
use ui_kit_gpui::icons::{ICON_BOX, led};
use ui_kit_gpui::selection::{BLURRED_SELECT, Highlight, row_fill_mark};
use ui_kit_gpui::status_cell::StatusCell;
use ui_kit_gpui::table::{
    CELL_PAD_X, Disclosure, INDENT, NAME_MIN_WIDTH, RowMark, SectionRow, section_row_glided,
};
use ui_kit_gpui::theme::{self, fonts, palette, radius, space, text};
use ui_kit_gpui::widgets::tip;

use super::changes::{ChangeRow, Group, RowKey};
use super::file_menu::on_right_press;
use super::path_tree::leaf_name;
use super::row_look::{self, change_status};
use super::shell::Shell;
use crate::git::status::Entry;

const ACTION_SIZE: f32 = 22.0;

pub(super) fn row_action(id: impl Into<gpui::ElementId>, mark: Div, hint: &str) -> Stateful<Div> {
    let p = palette();
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(ACTION_SIZE))
        .rounded(px(radius::ROW))
        .text_color(p.text)
        .cursor_pointer()
        .hover(move |s| s.bg(p.control_active).text_color(p.text_strong))
        .active(move |s| s.bg(p.control_line))
        .hoverable_tooltip(tip(hint.to_string()))
        .child(mark)
}

pub(super) fn text_mark(label: &str) -> Div {
    div()
        .text_size(px(text::BODY))
        .font_weight(theme::STRONG)
        .child(label.to_string())
}

pub(super) fn icon_mark(glyph: char, family: gpui::SharedString) -> Div {
    div()
        .font_family(family)
        .text_size(px(text::BODY))
        .child(glyph.to_string())
}

fn strip() -> Div {
    div().flex().flex_none().items_center().gap(px(2.0))
}

pub(super) fn hover_strip(group_name: &'static str, mark: RowMark) -> Div {
    let p = palette();
    let fill = match mark {
        RowMark::Focused => p.select,
        RowMark::Selected => theme::tint(p.select, BLURRED_SELECT),
        RowMark::Plain | RowMark::Cursor => p.control_hover,
    };
    let shown = matches!(mark, RowMark::Focused | RowMark::Selected);
    strip()
        .absolute()
        .right(px(space::ITEM_X))
        .top_0()
        .bottom_0()
        .pl(px(space::ITEM_X))
        .bg(fill)
        .when(!shown, |d| d.invisible())
        .group_hover(group_name, |s| s.visible())
}

impl Shell {
    pub fn change_row(
        &mut self,
        i: usize,
        focused: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let glide = row_look::highlight(&mut self.changes.glide, focused, i, window);
        let row = self.changes.rows.get(i).cloned();
        let selected = row.as_ref().map(|r| r.key()) == self.changes.sel;
        let mark = row_look::mark(selected, self.changes.focus.is_focused(window));
        match row {
            Some(ChangeRow::Header(group, n)) => self.change_header(group, n, mark, glide, cx),
            Some(folder @ ChangeRow::Folder { .. }) => {
                self.change_folder(i, folder, mark, glide, cx)
            }
            Some(ChangeRow::File(group, e, depth)) => {
                self.change_file(i, group, e, depth, glide, window, cx)
            }
            None => div().into_any_element(),
        }
    }

    fn change_header(
        &mut self,
        group: Group,
        n: usize,
        row_mark: RowMark,
        glide: Highlight,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let this = cx.entity().downgrade();
        let toggle = move |_: &mut Window, cx: &mut gpui::App| {
            let _ = this.update(cx, |shell, cx| shell.toggle_group(group, cx));
        };
        let disclosure = if self.changes.collapsed.contains(&group) {
            Disclosure::Collapsed
        } else {
            Disclosure::Expanded
        };
        let row = SectionRow {
            name: group.title().into(),
            count: n.to_string().into(),
            count_color: None,
            disclosure,
            selected: false,
            name_min_width: NAME_MIN_WIDTH,
        };
        let (mark, hint) = match group {
            Group::Staged => ("−", "Unstage all"),
            Group::Conflicts => ("+", "Stage all (mark resolved)"),
            _ => ("+", "Stage all"),
        };
        let action = row_action(("group-action", group as usize), text_mark(mark), hint).on_click(
            cx.listener(move |shell, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                shell.stage_group(group, cx);
            }),
        );
        section_row_glided(
            ("change-group", group as usize),
            row,
            row_mark,
            glide,
            toggle,
        )
        .relative()
        .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
            window.focus(&shell.changes.focus, cx);
            shell.select_change(ChangeRow::Header(group, 0).key(), cx);
            shell.toggle_group(group, cx)
        }))
        .child(hover_strip("table-section", row_mark).child(action))
        .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn change_file(
        &mut self,
        i: usize,
        group: Group,
        e: Entry,
        depth: usize,
        glide: Highlight,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = RowKey {
            group,
            path: e.path.clone(),
        };
        let selected = self.changes.sel.as_ref() == Some(&key);
        let row_mark = row_look::mark(selected, self.changes.focus.is_focused(window));
        let name = leaf_name(&e.path).to_string();
        let cell = StatusCell::new(change_status(group, &e), name.clone()).strong(selected);
        let tooltip = match &e.old_path {
            Some(old) if group == Group::Staged => format!("{old} → {}", e.path),
            _ => e.path.clone(),
        };
        let mut actions = if selected {
            strip()
        } else {
            hover_strip("change-row", RowMark::Plain)
        };
        if matches!(group, Group::Changes | Group::Untracked) {
            let k = key.clone();
            let hint = if group == Group::Untracked {
                "Delete file"
            } else {
                "Discard changes"
            };
            actions = actions.child(
                row_action(
                    ("discard", i),
                    icon_mark(glyph::UNDO, fonts(cx).icons.clone()),
                    hint,
                )
                .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
                    cx.stop_propagation();
                    shell.discard_change(&k, window, cx);
                })),
            );
        }
        let (mark, hint) = if group == Group::Staged {
            ("−", "Unstage")
        } else {
            ("+", "Stage")
        };
        let k = key.clone();
        actions = actions.child(row_action(("stage", i), text_mark(mark), hint).on_click(
            cx.listener(move |shell, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                shell.toggle_stage(&k, cx);
            }),
        ));
        let base = div()
            .flex()
            .items_center()
            .gap(px(space::ITEM_X))
            .size_full()
            .pl(px(CELL_PAD_X + depth as f32 * INDENT + ICON_BOX))
            .pr(px(space::ITEM_X))
            .rounded(px(radius::ROW));
        let named = led(icon(file_icon(&name)), cell);
        let inner = row_fill_mark(base, row_mark, glide, "change-row")
            .child(named)
            .child(actions);
        let (path, pressed) = (key.path.clone(), key.clone());
        let row = div()
            .id(("change", i))
            .group("change-row")
            .flex_none()
            .w_full()
            .h(px(ROW_HEIGHT))
            .px(px(space::ROW_INSET_X))
            .py(px(space::ROW_INSET_Y))
            .hoverable_tooltip(tip(tooltip))
            .on_click(cx.listener(move |shell, ev: &ClickEvent, window, cx| {
                window.focus(&shell.changes.focus, cx);
                shell.select_change(key.clone(), cx);
                if ev.click_count() == 2 {
                    shell.keep_tab(&super::tabs::TabKey::Diff(key.clone()), cx);
                    shell.toggle_stage(&key, cx);
                }
            }))
            .child(inner);
        on_right_press(row, path, cx, move |shell, window, cx| {
            window.focus(&shell.changes.focus, cx);
            shell.changes.sel = Some(pressed.clone());
        })
        .into_any_element()
    }
}
