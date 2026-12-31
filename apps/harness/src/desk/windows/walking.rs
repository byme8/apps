use crate::desk::{Desk, WindowName};
use crate::link::intent::Walk;
use crate::link::threads::ListItem;
use crate::thread::ThreadId;

impl Desk {
    pub(in crate::desk) fn walk(&mut self, name: WindowName, to: Walk) {
        if self.is_asking(name) {
            return;
        }
        let to = match to {
            Walk::Earlier => self.earlier(name),
            Walk::Next => self.neighbour(name, 1),
            Walk::Previous => self.neighbour(name, -1),
        };
        if let Some(thread) = to.filter(|thread| self.open_in(name) != Some(*thread)) {
            self.open(name, thread);
        }
    }

    fn earlier(&self, name: WindowName) -> Option<ThreadId> {
        let window = self.window(name)?;
        let is_other =
            |thread: &ThreadId| !window.shows(*thread) && self.store.thread(*thread).is_some();
        window.visited.iter().copied().find(is_other)
    }

    fn neighbour(&mut self, name: WindowName, by: isize) -> Option<ThreadId> {
        self.refresh_list();
        let items = self.listing.items.iter();
        let rows: Vec<_> = items
            .filter_map(|entry| match &entry.item {
                ListItem::Thread(row) => Some(row),
                ListItem::Section { .. } | ListItem::Group(_) | ListItem::Run(_) => None,
            })
            .collect();
        let count = rows.len() as isize;
        let open = self.open_in(name);
        let at = rows.iter().position(|row| Some(ThreadId(row.id)) == open);
        let from = match at {
            Some(at) => at as isize,
            None if by > 0 => -1,
            None => count,
        };
        let mut on_the_way = (1..=count).map(|step| (from + step * by).rem_euclid(count));
        on_the_way.find_map(|at| {
            let row = rows.get(at as usize)?;
            row.unavailable.is_none().then_some(ThreadId(row.id))
        })
    }
}
