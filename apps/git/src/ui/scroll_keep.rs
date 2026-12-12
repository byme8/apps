use std::collections::HashMap;
use std::hash::Hash;

use gpui::{ListOffset, ListState, px};
use ui_kit_gpui::columns::ROW_HEIGHT;

const MAX_KEYS: usize = 256;

pub struct ScrollKeep<K> {
    top: ListOffset,
    keys: Vec<K>,
}

impl<K: Eq + Hash> ScrollKeep<K> {
    pub fn of(list: &ListState, key_at: impl Fn(usize) -> Option<K>) -> Self {
        let top = list.logical_scroll_top();
        let keys = if top == ListOffset::default() {
            Vec::new()
        } else {
            (top.item_ix..).map_while(key_at).take(MAX_KEYS).collect()
        };
        ScrollKeep { top, keys }
    }

    pub fn top_key(&self) -> Option<&K> {
        self.keys.first()
    }

    pub fn restore(&self, list: &ListState, rows: impl ExactSizeIterator<Item = K>) {
        list.reset_with_uniform_height(rows.len(), px(ROW_HEIGHT));
        let at: HashMap<K, usize> = rows.enumerate().map(|(i, key)| (key, i)).collect();
        let found = self
            .keys
            .iter()
            .enumerate()
            .find_map(|(n, key)| at.get(key).map(|&i| (n, i)));
        list.scroll_to(match found {
            Some((0, item_ix)) => ListOffset {
                item_ix,
                offset_in_item: self.top.offset_in_item,
            },
            Some((_, item_ix)) => ListOffset {
                item_ix,
                offset_in_item: px(0.),
            },
            None => self.top,
        });
    }
}
