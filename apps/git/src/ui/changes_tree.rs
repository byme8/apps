use gpui::{AnyElement, App, ClickEvent, Context, Div, Window, prelude::*};
use ui_kit_gpui::file_icons::{folder_icon, icon};
use ui_kit_gpui::glyph;
use ui_kit_gpui::selection::{Glide, Highlight};
use ui_kit_gpui::table::{
    Disclosure, NAME_MIN_WIDTH, RowExtras, RowLook, RowMark, TreeRow, tree_row_led,
};
use ui_kit_gpui::theme::{fonts, palette};

use super::changes::{ChangeRow, Changes, Group};
use super::changes_rows::{hover_strip, icon_mark, row_action, text_mark};
use super::file_menu::on_right_press;
use super::path_tree::{Node, flatten};
use super::scroll_keep::ScrollKeep;
use super::shell::Shell;

fn key_prefix(group: Group) -> String {
    format!("{group:?}:")
}

pub fn dir_path(key: &str) -> &str {
    key.split_once(':').map_or(key, |(_, path)| path)
}

impl Changes {
    fn group_rows(&self, group: Group, rows: &mut Vec<ChangeRow>) {
        let members = self.in_group(group);
        if members.is_empty() {
            return;
        }
        rows.push(ChangeRow::Header(group, members.len()));
        if self.collapsed.contains(&group) {
            return;
        }
        let paths: Vec<&str> = members.iter().map(|e| e.path.as_str()).collect();
        for node in flatten(&paths, &key_prefix(group), &self.collapsed_dirs) {
            rows.push(match node {
                Node::Folder {
                    key,
                    name,
                    depth,
                    open,
                } => ChangeRow::Folder {
                    group,
                    key,
                    name,
                    depth,
                    open,
                },
                Node::Leaf { index, depth } => {
                    ChangeRow::File(group, members[index].clone(), depth)
                }
            });
        }
    }

    pub(super) fn rebuild(&mut self) {
        let mut rows = Vec::new();
        for group in Group::ALL {
            self.group_rows(group, &mut rows);
        }
        let keep = ScrollKeep::of(&self.list, |i| self.rows.get(i).map(ChangeRow::key));
        self.rows = rows;
        keep.restore(&self.list, self.rows.iter().map(ChangeRow::key));
        self.glide = Glide::default();
    }
}

impl Shell {
    pub(super) fn change_folder(
        &mut self,
        i: usize,
        folder: ChangeRow,
        mark: RowMark,
        glide: Highlight,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let row_key = folder.key();
        let ChangeRow::Folder {
            group,
            key,
            name,
            depth,
            open,
        } = folder
        else {
            return gpui::div().into_any_element();
        };
        let this = cx.entity().downgrade();
        let toggle_key = key.clone();
        let toggle = move |_: &mut Window, cx: &mut App| {
            let _ = this.update(cx, |shell, cx| {
                shell.toggle_change_dir(toggle_key.clone(), cx)
            });
        };
        let path = dir_path(&key).to_string();
        let lead =
            icon(folder_icon(name.rsplit('/').next().unwrap_or(&name), open)).into_any_element();
        let row = TreeRow {
            name: name.into(),
            depth,
            disclosure: if open {
                Disclosure::Expanded
            } else {
                Disclosure::Collapsed
            },
            cells: Vec::new(),
            selected: false,
            tooltip: path.trim_end_matches('/').to_string().into(),
            name_min_width: NAME_MIN_WIDTH,
        };
        let pressed = row_key.clone();
        let actions = self.change_folder_actions(i, group, &path, mark, cx);
        let look = RowLook {
            mark,
            name_color: palette().text,
            highlight: glide,
        };
        let extras = RowExtras::default();
        let row = tree_row_led(("change-folder", i), row, lead, extras, look, toggle)
            .relative()
            .child(actions)
            .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
                window.focus(&shell.changes.focus, cx);
                shell.select_change(row_key.clone(), cx);
                shell.toggle_change_dir(key.clone(), cx)
            }));
        on_right_press(row, path, cx, move |shell, window, cx| {
            window.focus(&shell.changes.focus, cx);
            shell.changes.sel = Some(pressed.clone());
        })
        .into_any_element()
    }

    fn change_folder_actions(
        &self,
        i: usize,
        group: Group,
        dir: &str,
        mark: RowMark,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut strip = hover_strip("table-row", mark);
        if matches!(group, Group::Changes | Group::Untracked) {
            let hint = if group == Group::Untracked {
                "Delete the folder's untracked files"
            } else {
                "Discard the folder's changes"
            };
            let dir = dir.to_string();
            strip = strip.child(
                row_action(
                    ("folder-discard", i),
                    icon_mark(glyph::UNDO, fonts(cx).icons.clone()),
                    hint,
                )
                .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
                    cx.stop_propagation();
                    shell.discard_folder(group, &dir, window, cx);
                })),
            );
        }
        let (mark, hint) = match group {
            Group::Staged => ("−", "Unstage folder"),
            Group::Conflicts => ("+", "Stage folder (mark resolved)"),
            _ => ("+", "Stage folder"),
        };
        let dir = dir.to_string();
        strip.child(
            row_action(("folder-stage", i), text_mark(mark), hint).on_click(cx.listener(
                move |shell, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    shell.stage_folder(group, &dir, cx);
                },
            )),
        )
    }

    pub fn toggle_change_dir(&mut self, key: String, cx: &mut Context<Self>) {
        if !self.changes.collapsed_dirs.remove(&key) {
            self.changes.collapsed_dirs.insert(key);
        }
        self.changes.rebuild();
        cx.notify();
    }
}
