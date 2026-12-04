use gpui::{Context, ListState, Window, px};
use ui_kit_gpui::columns::ROW_HEIGHT;

use crate::ui::nav_action::NavAction;

use super::tree::{CHANGES_KEY, CONFLICTS_KEY, Group, Row};
use super::view::{CompareView, Focus};

fn page(state: &ListState) -> usize {
    ((state.viewport_bounds().size.height / px(ROW_HEIGHT)) as usize).max(1)
}

fn step(action: NavAction, current: Option<usize>, len: usize, page: usize) -> Option<usize> {
    let last = len.checked_sub(1)?;
    let at = current.unwrap_or(0);
    Some(match (action, current) {
        (NavAction::Up | NavAction::Down, None) | (NavAction::Home, _) => 0,
        (NavAction::Up, _) => at.saturating_sub(1),
        (NavAction::Down, _) => (at + 1).min(last),
        (NavAction::PageUp, _) => at.saturating_sub(page),
        (NavAction::PageDown, _) => (at + page).min(last),
        (NavAction::End, _) => last,
        _ => return None,
    })
}

fn row_key(row: &Row) -> Option<(String, bool)> {
    match row {
        Row::Section {
            group: Group::Conflicts,
            open,
            ..
        } => Some((CONFLICTS_KEY.to_string(), *open)),
        Row::Section {
            group: Group::Changes,
            open,
            ..
        } => Some((CHANGES_KEY.to_string(), *open)),
        Row::Folder { key, open, .. } => Some((key.clone(), *open)),
        Row::File { .. } | Row::Note(_) => None,
    }
}

fn depth(row: &Row) -> Option<usize> {
    match row {
        Row::Folder { depth, .. } | Row::File { depth, .. } => Some(*depth),
        Row::Section { .. } | Row::Note(_) => None,
    }
}

impl CompareView {
    pub fn nav(&mut self, action: NavAction, _: &mut Window, cx: &mut Context<Self>) {
        match self.focus {
            Focus::A | Focus::B | Focus::Found => self.nav_commits(action, cx),
            Focus::CommitFiles => self.nav_commit_files(action, cx),
            Focus::Files if self.inspect.is_some() => self.nav_commit_files(action, cx),
            Focus::Files => self.nav_tree(action, cx),
        }
    }

    fn commit_list_state(&self, list: Focus) -> &ListState {
        match list {
            Focus::B => &self.b_list,
            Focus::Found => &self.search.list,
            _ => &self.a_list,
        }
    }

    fn nav_commits(&mut self, action: NavAction, cx: &mut Context<Self>) {
        let list = self.focus;
        if matches!(action, NavAction::Open | NavAction::Expand) {
            if self
                .inspect
                .as_ref()
                .and_then(|i| i.details.ready())
                .is_some_and(|d| !d.files.is_empty())
            {
                let at = self.inspect.as_ref().and_then(|i| i.selected).unwrap_or(0);
                self.select_commit_file(at, cx);
            }
            return;
        }
        let hashes = self.commit_hashes(list);
        let current = self
            .inspected()
            .and_then(|h| hashes.iter().position(|x| *x == h));
        let len = hashes.len();
        let state = self.commit_list_state(list);
        let Some(i) = step(action, current, len, page(state)) else {
            return;
        };
        state.scroll_to_reveal_item(i);
        self.inspect_commit(list, i, cx);
    }

    fn nav_commit_files(&mut self, action: NavAction, cx: &mut Context<Self>) {
        let Some(inspect) = &self.inspect else { return };
        let len = inspect.details.ready().map_or(0, |d| d.files.len());
        match action {
            NavAction::Collapse => {
                self.focus = [Focus::A, Focus::B, Focus::Found]
                    .into_iter()
                    .find(|&l| self.commit_hashes(l).contains(&inspect.hash.as_str()))
                    .unwrap_or(Focus::A);
                cx.notify();
            }
            NavAction::Open | NavAction::Expand => {
                if let Some(i) = inspect.selected.or((len > 0).then_some(0)) {
                    self.select_commit_file(i, cx);
                }
            }
            _ => {
                if let Some(i) = step(action, inspect.selected, len, page(&inspect.files)) {
                    self.select_commit_file(i, cx);
                }
            }
        }
    }

    fn nav_tree(&mut self, action: NavAction, cx: &mut Context<Self>) {
        let current = self.tree_cursor;
        let row = current.and_then(|i| self.rows.get(i)).cloned();
        match (action, row) {
            (NavAction::Expand, Some(r)) => match row_key(&r) {
                Some((key, false)) => self.toggle(key, cx),
                _ => self.move_cursor(current.map_or(0, |i| i + 1), cx),
            },
            (NavAction::Collapse, Some(r)) => match row_key(&r) {
                Some((key, true)) => self.toggle(key, cx),
                _ => {
                    let at = current.unwrap_or(0);
                    let mine = depth(&r);
                    let parent = self.rows[..at]
                        .iter()
                        .rposition(|p| matches!(p, Row::Section { .. }) || depth(p) < mine);
                    if let Some(p) = parent {
                        self.move_cursor(p, cx);
                    }
                }
            },
            (NavAction::Open, Some(r)) => match (row_key(&r), r) {
                (Some((key, _)), _) => self.toggle(key, cx),
                (None, Row::File { group, path, .. }) => self.select(group, path, cx),
                _ => {}
            },
            _ => {
                if let Some(i) = step(action, current, self.rows.len(), page(&self.file_list)) {
                    self.move_cursor(i, cx);
                }
            }
        }
    }

    pub fn cycle_list(&mut self, from_outside: bool, delta: isize, cx: &mut Context<Self>) -> bool {
        if self.refs.is_none() {
            return true;
        }
        let lists: &[Focus] = if self.search.active() {
            &[Focus::Found]
        } else {
            &[Focus::A, Focus::B]
        };
        let ring: Vec<Option<Focus>> = std::iter::once(None)
            .chain(lists.iter().copied().map(Some))
            .chain([Some(Focus::Files)])
            .collect();
        let here = match self.focus {
            Focus::CommitFiles => Focus::Files,
            focus => focus,
        };
        let at = match from_outside {
            true => 0,
            false => ring.iter().position(|f| *f == Some(here)).unwrap_or(0),
        };
        let next = ring[(at as isize + delta).rem_euclid(ring.len() as isize) as usize];
        if let Some(focus) = next {
            self.focus = focus;
            cx.notify();
        }
        next.is_none()
    }

    pub(super) fn click_folder(&mut self, i: usize, key: String, cx: &mut Context<Self>) {
        self.focus = Focus::Files;
        self.tree_cursor = Some(i);
        self.toggle(key, cx);
    }

    fn move_cursor(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(row) = self.rows.get(i).cloned() else {
            return;
        };
        self.tree_cursor = Some(i);
        self.file_list.scroll_to_reveal_item(i);
        if let Row::File { group, path, .. } = row {
            self.select(group, path, cx);
        }
        cx.notify();
    }
}
