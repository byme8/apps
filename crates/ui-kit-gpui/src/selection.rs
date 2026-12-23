use std::collections::HashSet;
use std::hash::Hash;

use gpui::{App, KeyBinding, Modifiers, actions};

pub use crate::selection_glide::{
    BLURRED_SELECT, GLIDE, Glide, Highlight, row_fill, row_fill_lit, row_fill_mark,
    row_fill_strength,
};

pub const KEY_CONTEXT: &str = "UiKitTableSelection";

actions!(
    ui_kit_table_selection,
    [
        ExtendUp,
        ExtendDown,
        ExtendHome,
        ExtendEnd,
        SelectAll,
        ToggleFocused
    ]
);

pub fn bind_keys(cx: &mut App) {
    let ctx = Some(KEY_CONTEXT);
    let all = if cfg!(target_os = "macos") {
        "cmd-a"
    } else {
        "ctrl-a"
    };
    let toggle = "ctrl-space";
    cx.bind_keys([
        KeyBinding::new("shift-up", ExtendUp, ctx),
        KeyBinding::new("shift-down", ExtendDown, ctx),
        KeyBinding::new("shift-home", ExtendHome, ctx),
        KeyBinding::new("shift-end", ExtendEnd, ctx),
        KeyBinding::new(all, SelectAll, ctx),
        KeyBinding::new(toggle, ToggleFocused, ctx),
    ]);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gesture {
    Focus,
    Extend,
    Toggle,
}

impl Gesture {
    pub fn from_click(m: &Modifiers) -> Gesture {
        let toggle = if cfg!(target_os = "macos") {
            m.platform
        } else {
            m.control
        };
        if m.shift {
            Gesture::Extend
        } else if toggle {
            Gesture::Toggle
        } else {
            Gesture::Focus
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RowMark {
    #[default]
    Plain,
    Selected,
    Focused,
    Cursor,
}

#[derive(Clone, Debug)]
pub struct Selection<K> {
    focus: Option<K>,
    anchor: Option<K>,
    selected: HashSet<K>,
}

impl<K> Default for Selection<K> {
    fn default() -> Self {
        Selection {
            focus: None,
            anchor: None,
            selected: HashSet::new(),
        }
    }
}

impl<K: Clone + Eq + Hash> Selection<K> {
    pub fn focus(&self) -> Option<&K> {
        self.focus.as_ref()
    }

    pub fn anchor(&self) -> Option<&K> {
        self.anchor.as_ref()
    }

    pub fn contains(&self, key: &K) -> bool {
        self.selected.contains(key)
    }

    pub fn len(&self) -> usize {
        self.selected.len()
    }

    pub fn is_empty(&self) -> bool {
        self.selected.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &K> {
        self.selected.iter()
    }

    pub fn mark(&self, key: &K) -> RowMark {
        match (self.focus.as_ref() == Some(key), self.contains(key)) {
            (true, true) => RowMark::Focused,
            (true, false) => RowMark::Cursor,
            (false, true) => RowMark::Selected,
            (false, false) => RowMark::Plain,
        }
    }

    pub fn set_focus(&mut self, key: K) {
        self.selected.clear();
        self.selected.insert(key.clone());
        self.anchor = Some(key.clone());
        self.focus = Some(key);
    }

    pub fn place_focus(&mut self, key: K) {
        if self.anchor.is_none() {
            self.anchor = Some(key.clone());
        }
        self.focus = Some(key);
    }

    pub fn retain(&mut self, keep: impl Fn(&K) -> bool) {
        self.selected.retain(|k| keep(k));
    }

    pub fn clear(&mut self) {
        *self = Selection::default();
    }

    pub fn extend_to(&mut self, keys: &[K], target: &K) -> bool {
        let Some(to) = keys.iter().position(|k| k == target) else {
            return false;
        };
        let from = self
            .anchor
            .as_ref()
            .and_then(|a| keys.iter().position(|k| k == a))
            .unwrap_or(to);
        self.anchor = Some(keys[from].clone());
        self.focus = Some(target.clone());
        self.selected = keys[from.min(to)..=from.max(to)].iter().cloned().collect();
        true
    }

    pub fn extend_by(&mut self, keys: &[K], delta: isize) -> bool {
        let at = self
            .focus
            .as_ref()
            .and_then(|f| keys.iter().position(|k| k == f));
        let to = match at {
            Some(i) => (i as isize + delta).clamp(0, keys.len() as isize - 1) as usize,
            None if keys.is_empty() => return false,
            None if delta > 0 => 0,
            None => keys.len() - 1,
        };
        let target = keys[to].clone();
        self.extend_to(keys, &target)
    }

    pub fn toggle(&mut self, keys: &[K], key: &K) -> bool {
        if !keys.contains(key) {
            return false;
        }
        if !self.selected.remove(key) {
            self.selected.insert(key.clone());
        }
        self.anchor = Some(key.clone());
        self.focus = Some(key.clone());
        true
    }

    pub fn select_all(&mut self, keys: &[K]) -> bool {
        let Some(first) = keys.first() else {
            return false;
        };
        self.selected = keys.iter().cloned().collect();
        if !self.focus.as_ref().is_some_and(|f| keys.contains(f)) {
            self.focus = Some(first.clone());
        }
        if !self.anchor.as_ref().is_some_and(|a| keys.contains(a)) {
            self.anchor = Some(first.clone());
        }
        true
    }

    pub fn prune(
        &mut self,
        keep: impl Fn(&K) -> bool,
        focusable: impl Fn(&K) -> bool,
        replacement: impl FnOnce(&K) -> Option<K>,
    ) {
        let single = self
            .focus
            .as_ref()
            .is_none_or(|f| self.selected.iter().all(|k| k == f));
        self.selected.retain(|k| keep(k));
        if self.anchor.as_ref().is_some_and(|a| !keep(a)) {
            self.anchor = None;
        }
        let Some(focus) = self.focus.clone() else {
            return;
        };
        if focusable(&focus) {
            return;
        }
        match (replacement(&focus), single) {
            (Some(next), true) => self.set_focus(next),
            (None, true) => self.clear(),
            (next, false) => {
                if self.anchor.is_none() || self.anchor.as_ref() == Some(&focus) {
                    self.anchor.clone_from(&next);
                }
                self.focus = next;
            }
        }
    }
}
