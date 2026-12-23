use gpui::{
    AnyElement, ClickEvent, Context, Div, MouseButton, MouseDownEvent, Stateful, Window, div, list,
    prelude::*,
};
use ui_kit_gpui::columns::{ROW_HEIGHT, empty_note};
use ui_kit_gpui::file_icons::{file_icon, folder_icon, icon};
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::selection::{Highlight, RowMark};
use ui_kit_gpui::table::{Disclosure, RowExtras, RowLook, TreeRow, tree_row_led};
use ui_kit_gpui::theme::palette;

use super::changes::LeftMode;
use super::file_menu::on_right_press;
use super::keys::{
    Collapse, DeletePermanently, DiscardSelected, Down, End, Expand, Home, Open, PageDown, PageUp,
    Up,
};
use super::shell::Shell;
use super::tabs::TabKey;
use crate::git::file_changes::Change;

const NAME_MIN_WIDTH: f32 = 96.0;

fn file_press(row: Stateful<Div>, rel: String, cx: &mut Context<Shell>) -> AnyElement {
    on_right_press(row, rel.clone(), cx, move |s, window, cx| {
        window.focus(&s.files.focus, cx);
        s.files.sel = Some(rel.clone());
    })
    .into_any_element()
}

impl Shell {
    pub fn files_pane(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.ensure_files(cx);
        let p = palette();
        let list_state = self.files.list.clone();
        let rows = list(
            list_state.clone(),
            cx.processor(|shell: &mut Shell, i: usize, window, cx| shell.browse_row(i, window, cx)),
        )
        .flex_1()
        .min_h_0();
        let empty = (self.files.rows.is_empty() && self.files.dirs.contains_key(""))
            .then(|| empty_note("This folder is empty."));
        let current = self.changes.mode == LeftMode::Files;
        let on_list = |s: &Shell, w: &Window| {
            s.changes.mode == LeftMode::Files && s.files.focus.is_focused(w)
        };
        macro_rules! key {
            ($action:ty, $run:expr) => {
                cx.listener(move |s: &mut Shell, _: &$action, w, cx| {
                    if on_list(s, w) {
                        $run(s, cx)
                    } else {
                        cx.propagate()
                    }
                })
            };
        }
        div()
            .track_focus(&self.files.focus.clone().tab_stop(current))
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(p.sidebar)
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|s, e: &MouseDownEvent, window, cx| {
                    if !window.default_prevented() {
                        window.prevent_default();
                        window.focus(&s.files.focus, cx);
                        s.open_files_blank_menu(e.position, window, cx);
                    }
                }),
            )
            .on_action(key!(Up, |s: &mut Shell, cx| s.files_step(-1, cx)))
            .on_action(key!(Down, |s: &mut Shell, cx| s.files_step(1, cx)))
            .on_action(key!(Home, |s: &mut Shell, cx| s.files_step(isize::MIN / 2, cx)))
            .on_action(key!(End, |s: &mut Shell, cx| s.files_step(isize::MAX / 2, cx)))
            .on_action(key!(PageUp, |s: &mut Shell, cx| s
                .files_step(-s.files_page(), cx)))
            .on_action(key!(PageDown, |s: &mut Shell, cx| s
                .files_step(s.files_page(), cx)))
            .on_action(key!(Expand, |s: &mut Shell, cx| s
                .files_open_focused(Some(true), cx)))
            .on_action(key!(Collapse, |s: &mut Shell, cx| s
                .files_open_focused(Some(false), cx)))
            .on_action(key!(Open, |s: &mut Shell, cx| s.files_open_focused(None, cx)))
            .on_action(cx.listener(move |s, _: &DiscardSelected, w, cx| {
                if on_list(s, w) {
                    s.delete_selected_file(false, w, cx)
                } else {
                    cx.propagate()
                }
            }))
            .on_action(cx.listener(move |s, _: &DeletePermanently, w, cx| {
                if on_list(s, w) {
                    s.delete_selected_file(true, w, cx)
                } else {
                    cx.propagate()
                }
            }))
            .children(empty)
            .child(rows)
            .child(scrollbar("files-bar", list_state))
            .into_any_element()
    }

    fn browse_row(&mut self, i: usize, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(row) = self.files.rows.get(i) else {
            return div().into_any_element();
        };
        let p = palette();
        let e = row.entry.clone();
        let open = self.files.open.contains(&e.rel);
        let disclosure = match (e.is_dir, open) {
            (false, _) => Disclosure::Leaf,
            (true, true) => Disclosure::Expanded,
            (true, false) => Disclosure::Collapsed,
        };
        let mark = match (
            self.files.sel.as_deref() == Some(e.rel.as_str()),
            self.files.focus.is_focused(window),
        ) {
            (true, true) => RowMark::Focused,
            (true, false) => RowMark::Selected,
            _ => RowMark::Plain,
        };
        let tree_row = TreeRow {
            name: e.name.clone().into(),
            depth: row.depth,
            disclosure,
            cells: Vec::new(),
            selected: false,
            tooltip: e.rel.clone().into(),
            name_min_width: NAME_MIN_WIDTH,
        };
        let color = match (e.ignored, self.files.changes.get(&e.rel)) {
            (true, _) => p.text_dim,
            (false, Some(Change::Modified)) => p.modified,
            (false, Some(Change::Added)) => p.success,
            (false, Some(Change::Deleted)) => p.danger_text,
            (false, None) => p.text,
        };
        let look = RowLook {
            mark,
            name_color: color,
            highlight: Highlight::default(),
        };
        let lead = if e.is_dir {
            folder_icon(&e.name, open)
        } else {
            file_icon(&e.name)
        };
        let lead = icon(lead).into_any_element();
        if let Some(nested) = self.nested_repo(&e.rel, e.is_dir) {
            let row = TreeRow {
                disclosure: Disclosure::Leaf,
                tooltip: "A repository of its own: click to open it".into(),
                ..tree_row
            };
            let extras = RowExtras {
                tag: Some("repository".into()),
                trail: None,
            };
            let row = tree_row_led(("file", i), row, lead, extras, look, |_, _| {}).on_click(
                cx.listener(move |s, _: &ClickEvent, window, cx| {
                    s.enter_repo(nested.clone(), None, None, window, cx)
                }),
            );
            return file_press(row, e.rel, cx);
        }
        let this = cx.entity().downgrade();
        let toggled = e.rel.clone();
        let toggle = move |_: &mut Window, cx: &mut gpui::App| {
            let _ = this.update(cx, |s, cx| s.set_dir_open(&toggled, !open, cx));
        };
        let rel = e.rel.clone();
        let extras = RowExtras::default();
        let row = tree_row_led(("file", i), tree_row, lead, extras, look, toggle).on_click(
            cx.listener(move |s, ev: &ClickEvent, window, cx| {
                window.focus(&s.files.focus, cx);
                s.select_file_row(e.rel.clone(), cx);
                if e.is_dir && ev.click_count() == 1 {
                    s.set_dir_open(&e.rel, !s.files.open.contains(&e.rel), cx);
                }
                if !e.is_dir && ev.click_count() == 2 {
                    s.keep_tab(&TabKey::File(e.rel.clone()), cx);
                }
            }),
        );
        file_press(row, rel, cx)
    }

    fn nested_repo(&self, rel: &str, is_dir: bool) -> Option<std::path::PathBuf> {
        let ws = self.workspace.as_ref().filter(|_| is_dir)?;
        ws.find(&self.absolute_path(rel)?).map(|r| r.path.clone())
    }

    fn files_page(&self) -> isize {
        let height = f32::from(self.files.list.viewport_bounds().size.height);
        ((height / ROW_HEIGHT).floor() as isize).max(1)
    }

    fn files_step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let len = self.files.rows.len() as isize;
        if len == 0 {
            return;
        }
        let at = self.files.sel.as_deref().and_then(|s| self.files.row_of(s));
        let target = match at {
            Some(i) => (i as isize).saturating_add(delta).clamp(0, len - 1),
            None => 0,
        };
        let rel = self.files.rows[target as usize].entry.rel.clone();
        self.select_file_row(rel, cx);
    }

    fn files_open_focused(&mut self, open: Option<bool>, cx: &mut Context<Self>) {
        let Some(row) = self.files.selected() else {
            return;
        };
        let (rel, is_dir, depth) = (row.entry.rel.clone(), row.entry.is_dir, row.depth);
        let is_open = self.files.open.contains(&rel);
        match (open, is_dir) {
            (Some(false), _) if !is_open && depth > 0 => {
                let parent = rel.rsplit_once('/').map(|(p, _)| p.to_string());
                if let Some(parent) = parent {
                    self.select_file_row(parent, cx);
                }
            }
            (Some(want), true) => self.set_dir_open(&rel, want, cx),
            (None, true) => self.set_dir_open(&rel, !is_open, cx),
            (None, false) => self.keep_tab(&TabKey::File(rel), cx),
            _ => {}
        }
    }
}
