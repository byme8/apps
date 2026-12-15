use super::{Action, AppState, Nav, Screen, WelcomeChoice};

impl AppState {
    pub fn nav(&mut self, nav: Nav) {
        if self.keys_blocked() {
            return;
        }
        if self.current_screen() == Screen::Welcome {
            let last = self.drives.len();
            self.welcome_focus = match nav {
                Nav::Home => 0,
                Nav::End => last,
                Nav::Up => self.welcome_focus.saturating_sub(1),
                Nav::Down => (self.welcome_focus + 1).min(last),
                Nav::PageUp | Nav::PageDown => self.welcome_focus,
            };
            return;
        }
        if self.tree.is_none() {
            return;
        }
        let col = self.focus_col();
        let siblings = self.children(self.column_parent(col));
        if siblings.is_empty() {
            return;
        }
        let last = siblings.len() - 1;
        let rows = self.page_rows.max(1);
        let new = match (
            siblings.iter().position(|&s| Some(s) == self.focused()),
            nav,
        ) {
            (None, _) | (Some(_), Nav::Home) => 0,
            (Some(_), Nav::End) => last,
            (Some(i), Nav::PageUp) => i.saturating_sub(rows),
            (Some(i), Nav::PageDown) => (i + rows).min(last),
            (Some(i), Nav::Up) => i.saturating_sub(1),
            (Some(i), Nav::Down) => (i + 1).min(last),
        };
        let id = siblings[new];
        self.apply(Action::Select { col, id });
    }

    pub fn enter_folder(&mut self) {
        if self.keys_blocked() || self.tree.is_none() {
            return;
        }
        if let Some(f) = self.focused()
            && let Some(&first) = self.children(f).first()
        {
            let col = self.selection.len();
            self.apply(Action::Select { col, id: first });
        }
    }

    pub fn back(&mut self) {
        if self.keys_blocked() || self.tree.is_none() {
            return;
        }
        if self.selection.len() > 1 {
            self.selection.pop();
            self.scroll_to_focus = true;
        }
    }

    pub fn up_root(&mut self) {
        if self.keys_blocked() {
            return;
        }
        if let Some(tree) = &self.tree
            && tree.get(self.view_root).parent.is_some()
        {
            self.apply(Action::GoTo(self.view_root));
        }
    }

    pub fn toggle_mark_focused(&mut self) {
        if !self.keys_blocked()
            && let Some(f) = self.focused()
        {
            self.apply(Action::ToggleMark(f));
        }
    }

    pub fn reveal_focused(&mut self) {
        if !self.keys_blocked()
            && let Some(f) = self.focused()
        {
            self.apply(Action::Reveal(f));
        }
    }

    pub fn delete_focused(&mut self, permanent: bool) {
        if !self.keys_blocked()
            && !self.busy()
            && let Some(f) = self.focused()
        {
            self.apply(Action::Delete(vec![f], permanent));
        }
    }

    pub fn cycle_sort_focused(&mut self) {
        if self.keys_blocked() || self.tree.is_none() {
            return;
        }
        let folder = self.column_parent(self.focus_col());
        self.apply(Action::CycleSort {
            folder,
            reveal_focus: true,
        });
    }

    pub fn welcome_accept(&self) -> Option<WelcomeChoice> {
        if self.current_screen() != Screen::Welcome {
            return None;
        }
        Some(match self.drives.get(self.welcome_focus) {
            Some(drive) => WelcomeChoice::Drive(drive.mount.clone()),
            None => WelcomeChoice::PickFolder,
        })
    }

    pub fn escape(&mut self) {
        if self.pending_delete.is_some() {
            self.pending_delete = None;
        } else if self.show_errors {
            self.show_errors = false;
        }
    }
}
