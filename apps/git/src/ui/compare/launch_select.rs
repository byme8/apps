use gpui::Context;

use super::tree::Row;
use super::view::CompareView;

impl CompareView {
    pub fn select_path(&mut self, path: &str, cx: &mut Context<Self>) -> bool {
        let Some(group) = self.rows.iter().find_map(|r| match r {
            Row::File { group, path: p, .. } if p == path => Some(*group),
            _ => None,
        }) else {
            return false;
        };
        self.select(group, path.to_string(), cx);
        true
    }
}
