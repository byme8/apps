use gpui::{Context, Window};
use ui_kit_gpui::selection::{
    ExtendDown, ExtendEnd, ExtendHome, ExtendUp, SelectAll, ToggleFocused,
};

use crate::keys::{Collapse, Down, End, Expand, Home, NextSort, PageDown, PageUp, Up};
use crate::model::{Row, Section};
use crate::shell::Shell;
use crate::tree::Sort;

impl Shell {
    pub fn focus_table(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub fn group_header_locked(&self, i: usize) -> bool {
        self.restarting
            && matches!(
                self.model.rows.get(i),
                Some(Row::Header {
                    section: Section::Group(_),
                    ..
                })
            )
    }

    fn focus_locked(&self) -> bool {
        let i = self.model.selected_index();
        i.is_some_and(|i| self.group_header_locked(i))
    }

    fn page(&self) -> isize {
        let height = f32::from(self.list.viewport_bounds().size.height);
        ((height / ui_kit_gpui::columns::ROW_HEIGHT) as isize - 1).max(1)
    }

    fn navigate(&mut self, window: &Window, cx: &mut Context<Self>, step: impl FnOnce(&mut Shell)) {
        if !self.keys_live(window) {
            return;
        }
        step(self);
        self.reveal_selection();
        cx.notify();
    }

    fn step_device(&mut self, by: isize, window: &Window, cx: &mut Context<Self>) -> bool {
        if !self.performance_shown() {
            return false;
        }
        if self.focus.is_focused(window) && self.perf.step(by) {
            cx.notify();
        }
        true
    }

    pub fn on_up(&mut self, _: &Up, w: &mut Window, cx: &mut Context<Self>) {
        if !self.step_device(-1, w, cx) {
            self.navigate(w, cx, |s| s.model.move_by(-1));
        }
    }

    pub fn on_down(&mut self, _: &Down, w: &mut Window, cx: &mut Context<Self>) {
        if !self.step_device(1, w, cx) {
            self.navigate(w, cx, |s| s.model.move_by(1));
        }
    }

    pub fn on_home(&mut self, _: &Home, w: &mut Window, cx: &mut Context<Self>) {
        self.navigate(w, cx, |s| s.model.select_first());
    }

    pub fn on_end(&mut self, _: &End, w: &mut Window, cx: &mut Context<Self>) {
        self.navigate(w, cx, |s| s.model.select_last());
    }

    pub fn on_page_up(&mut self, _: &PageUp, w: &mut Window, cx: &mut Context<Self>) {
        let page = self.page();
        self.navigate(w, cx, |s| s.model.move_by(-page));
    }

    pub fn on_page_down(&mut self, _: &PageDown, w: &mut Window, cx: &mut Context<Self>) {
        let page = self.page();
        self.navigate(w, cx, |s| s.model.move_by(page));
    }

    pub fn on_extend_up(&mut self, _: &ExtendUp, w: &mut Window, cx: &mut Context<Self>) {
        self.navigate(w, cx, |s| s.model.extend_by(-1));
    }

    pub fn on_extend_down(&mut self, _: &ExtendDown, w: &mut Window, cx: &mut Context<Self>) {
        self.navigate(w, cx, |s| s.model.extend_by(1));
    }

    pub fn on_extend_home(&mut self, _: &ExtendHome, w: &mut Window, cx: &mut Context<Self>) {
        self.navigate(w, cx, |s| s.model.extend_to_edge(false));
    }

    pub fn on_extend_end(&mut self, _: &ExtendEnd, w: &mut Window, cx: &mut Context<Self>) {
        self.navigate(w, cx, |s| s.model.extend_to_edge(true));
    }

    pub fn on_select_all(&mut self, _: &SelectAll, w: &mut Window, cx: &mut Context<Self>) {
        self.navigate(w, cx, |s| s.model.select_all());
    }

    pub fn on_toggle_focused(&mut self, _: &ToggleFocused, w: &mut Window, cx: &mut Context<Self>) {
        self.navigate(w, cx, |s| s.model.toggle_focused());
    }

    fn legend_key(&mut self, open: bool, window: &Window, cx: &mut Context<Self>) -> bool {
        if !self.performance_shown() {
            return false;
        }
        if self.focus.is_focused(window) && self.perf.legend_key(open) {
            cx.notify();
        }
        true
    }

    pub fn on_expand(&mut self, _: &Expand, w: &mut Window, cx: &mut Context<Self>) {
        if self.legend_key(true, w, cx) {
            return;
        }
        self.navigate(w, cx, |s| {
            if s.focus_locked() {
                return;
            }
            if s.model.right() {
                s.save_groups();
            }
        });
    }

    pub fn on_collapse(&mut self, _: &Collapse, w: &mut Window, cx: &mut Context<Self>) {
        if self.legend_key(false, w, cx) {
            return;
        }
        self.navigate(w, cx, |s| {
            if s.focus_locked() {
                return;
            }
            if s.model.left() {
                s.save_groups();
            }
        });
    }

    pub fn on_next_sort(&mut self, _: &NextSort, w: &mut Window, cx: &mut Context<Self>) {
        if self.keys_live(w) {
            self.set_sort(Sort::by(self.model.sort.column.next()), cx);
        }
    }
}
