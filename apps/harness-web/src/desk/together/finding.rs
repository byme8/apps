use crate::desk::{Desk, WindowName};
use crate::list::moving::Standing;
use crate::thread::ThreadId;

#[derive(Default, PartialEq, Eq)]
pub struct View {
    pub is_settled: bool,
    pub search: String,
}

impl Desk {
    pub(super) fn search(&mut self, name: WindowName, text: String) {
        if let Some(window) = self.window_mut(name) {
            window.together.search = text;
        }
    }

    pub(super) fn show_settled(&mut self, name: WindowName, is_shown: bool) {
        if let Some(window) = self.window_mut(name)
            && window.together.is_settled != is_shown
        {
            window.together.is_settled = is_shown;
            window.together.search.clear();
        }
    }

    pub(super) fn standing(&self, thread: ThreadId) -> Option<Standing<'_>> {
        Standing::of(self.listing.list_with(thread), thread)
    }

    pub(super) fn weigh(&mut self, name: WindowName, thread: Option<ThreadId>) {
        self.refresh_list();
        if let Some(window) = self.window_mut(name) {
            window.together.weighed = thread;
        }
        self.weigh_again();
    }

    fn weigh_again(&mut self) {
        for at in 0..self.windows.len() {
            let weighed = self.windows[at].together.weighed;
            let standing = weighed.and_then(|thread| self.standing(thread));
            let groups = &self.store.saved().groups;
            let reach = standing.map(|standing| standing.reach(groups));
            self.windows[at].together.reach = reach;
        }
    }

    pub(in crate::desk) fn follow_list(&mut self) {
        self.weigh_again();
        self.tell_notes_editors();
    }

    pub(in crate::desk) fn count_settled(&self) -> usize {
        self.listing.count_settled()
    }

    pub(in crate::desk) fn view_of(&self, name: WindowName) -> View {
        let window = self.window(name).map(|window| &window.together);
        window.map_or_else(View::default, |window| View {
            is_settled: window.is_settled,
            search: window.search.clone(),
        })
    }
}
