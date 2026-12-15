use super::{Action, AppState, SortMode};

impl AppState {
    pub fn apply(&mut self, action: Action) {
        if self.busy() && action.needs_idle() {
            return;
        }
        if self.pending_delete.is_some() && !action.is_dialog() {
            return;
        }
        match action {
            Action::Scan(path) => return self.start_scan(path, None),
            Action::CancelScan => return self.cancel_scan(),
            Action::ShowErrors(show) => return self.show_errors = show,
            Action::ClearErrors => {
                self.errors.clear();
                self.show_errors = false;
                return;
            }
            Action::CancelDelete => return self.pending_delete = None,
            Action::SetPermanent(on) => {
                if let Some(p) = &mut self.pending_delete {
                    p.permanent = on;
                }
                return;
            }
            Action::SetConfirmRisky(on) => {
                if let Some(p) = &mut self.pending_delete {
                    p.confirm_risky = on;
                }
                return;
            }
            Action::ConfirmDelete => {
                if self.can_confirm()
                    && let Some(p) = self.pending_delete.take()
                {
                    self.start_delete(p.items, p.permanent);
                }
                return;
            }
            _ => {}
        }
        let Some(tree) = &self.tree else { return };
        if !action.node_ids().all(|id| tree.is_alive(id)) {
            return;
        }
        match action {
            Action::Select { col, id } => {
                self.selection.truncate(col);
                self.selection.push(id);
                self.scroll_to_focus = true;
            }
            Action::Open(id) => self.ops.open(&tree.path(id)),
            Action::Reveal(id) => self.ops.reveal(&tree.path(id)),
            Action::CopyPath(id) => {
                let text = tree.path(id).display().to_string();
                self.status = format!("Copied {text}");
                self.copy_request = Some(text);
            }
            Action::ToggleMark(id) => {
                if id != tree.root {
                    if !self.marked.remove(&id) {
                        self.marked.insert(id);
                    }
                    self.mark_times.insert(id, self.now);
                }
            }
            Action::ClearMarked => self.marked.clear(),
            Action::FocusHere(id) => {
                if tree.get(id).is_dir {
                    self.view_root = id;
                    self.selection.clear();
                    self.scroll_to_focus = true;
                }
            }
            Action::GoTo(id) => {
                if !tree.is_ancestor_or_self(self.view_root, id) || id == self.view_root {
                    self.view_root = tree.get(id).parent.unwrap_or(tree.root);
                }
                let chain = tree.ancestry(id);
                let start = chain.iter().position(|&n| n == self.view_root).unwrap() + 1;
                self.selection = chain[start..].to_vec();
                self.scroll_to_focus = true;
            }
            Action::Rescan(id) => {
                let path = tree.path(id);
                let target = if id == tree.root { None } else { Some(id) };
                if tree.get(id).is_dir {
                    self.start_scan(path, target);
                }
            }
            Action::RescanAll => {
                let path = tree.root_path.clone();
                self.start_scan(path, None);
            }
            Action::Delete(items, permanent) => self.request_delete(items, permanent),
            Action::CycleSort {
                folder,
                reveal_focus,
            } => {
                match self.sort_mode(folder).next() {
                    SortMode::Size => self.sort.remove(&folder),
                    mode => self.sort.insert(folder, mode),
                };
                self.scroll_to_focus |= reveal_focus;
            }
            _ => {}
        }
    }
}
