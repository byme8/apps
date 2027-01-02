mod content;
mod noted;
mod pinned;
mod reading;
mod trail;

use std::collections::BTreeMap;
use std::path::Path;

use super::windows::Window;
use super::{Desk, WindowName};
use crate::files::roots::Roots;
use crate::link::around::side_panel::{SidePanel, SidePanelAct, SideText};
use crate::thread::ThreadId;
use content::Content;
use pinned::Looking;
use reading::Following;
pub use reading::Heard;
use reading::Told;
use trail::{PinName, Step, Trail, What};

#[derive(Default)]
struct Panel {
    is_open: bool,
    trail: Trail,
    content: Option<Content>,
}

#[derive(Default)]
pub struct SidePanels(BTreeMap<ThreadId, Panel>);

fn name_of(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

impl Desk {
    pub(super) fn act_in_side_panel(&mut self, thread: ThreadId, act: SidePanelAct) {
        match act {
            SidePanelAct::ShowFile { path } => {
                if let Some(folder) = self.folder_of(thread) {
                    let path = Roots::of(&folder).placed(Path::new(&path));
                    self.open_in_side_panel(thread, What::File { path });
                }
            }
            SidePanelAct::ShowContext { scope, entry } => {
                if scope.thread == thread.0 && self.store.thread(thread).is_some() {
                    self.open_in_side_panel(thread, What::Context { scope, entry });
                }
            }
            SidePanelAct::ShowPage { name } => {
                if self.store.thread(thread).is_some() {
                    let name = PinName(name);
                    self.open_in_side_panel(thread, What::Page { name });
                }
            }
            SidePanelAct::ShowNote { name } => {
                if self.store.thread(thread).is_some() {
                    let name = PinName(name);
                    self.open_in_side_panel(thread, What::Note { name });
                }
            }
            SidePanelAct::PinPage { entry } => self.pin_by_user(thread, entry),
            SidePanelAct::PinNote { entry, name } => {
                self.pin_note_by_user(thread, entry, &name);
            }
            SidePanelAct::Unpin { name, entry } => self.unpin_by_user(thread, &name, entry),
            SidePanelAct::Back => self.with_side_panel(thread, |panel| panel.trail.go_back()),
            SidePanelAct::Forward => {
                self.with_side_panel(thread, |panel| panel.trail.go_forward());
            }
            SidePanelAct::Close => self.with_side_panel(thread, |panel| {
                panel.is_open = false;
                panel.content = None;
            }),
        }
    }

    fn open_in_side_panel(&mut self, thread: ThreadId, what: What) {
        let number = self.count();
        let panel = self.side_panels.0.entry(thread).or_default();
        panel.trail.open(Step { number, what });
        panel.is_open = true;
    }

    fn with_side_panel(&mut self, thread: ThreadId, act: impl FnOnce(&mut Panel)) {
        if let Some(panel) = self.side_panels.0.get_mut(&thread) {
            act(panel);
        }
    }

    pub(super) fn follow_side_panels(&mut self) {
        let seen = self.open_in(WindowName::Main);
        for (thread, panel) in &mut self.side_panels.0 {
            if seen != Some(*thread)
                && let Some(content) = &mut panel.content
            {
                content.rest();
            }
        }
        if let Some(thread) = seen {
            self.follow_side_panel(thread);
        }
    }

    fn follow_side_panel(&mut self, thread: ThreadId) {
        let folder = self.folder_of(thread).unwrap_or_default();
        let pinned = self.pinned_page(thread);
        let panel = self.side_panels.0.get_mut(&thread);
        let Some(panel) = panel.filter(|panel| panel.is_open) else {
            return;
        };
        let Some(step) = panel.trail.shown() else {
            return;
        };
        let content = panel.content.take();
        let content = content.filter(|content| content.step == step.number);
        let mut content = content.unwrap_or_else(|| Content::new(step, &folder));
        match &step.what {
            What::File { path } => {
                if content.following.is_none() {
                    self.counted += 1;
                    let place = (thread, self.counted);
                    let following = Following::start(path, place, self.inbox.clone());
                    content.following = Some(following);
                }
            }
            What::Context { scope, entry } => {
                let talk = self.talks.get(&thread).filter(|talk| talk.is_read());
                if let Some(talk) = talk {
                    let entry = talk.entry_in(scope.sub_agent.as_deref(), *entry);
                    self.counted += 1;
                    content.follow_entry(entry, self.counted);
                }
            }
            What::Page { .. } => {
                self.counted += 1;
                let looking = Looking {
                    place: (thread, self.counted),
                    folder,
                    shelf: self.shelf.clone(),
                    inbox: self.inbox.clone(),
                };
                content.follow_pin(pinned, looking);
            }
            What::Note { name } => {
                let talk = self.talks.get(&thread).filter(|talk| talk.is_read());
                if let Some(talk) = talk {
                    self.counted += 1;
                    let pin = talk.thread.pins().named(&name.0);
                    content.follow_note(pin, self.counted);
                }
            }
        }
        panel.content = Some(content);
    }

    pub(super) fn side_panel_heard(&mut self, heard: Heard) {
        let revision = self.count();
        let panel = self.side_panels.0.get_mut(&heard.thread);
        let content = panel.and_then(|panel| panel.content.as_mut());
        let Some(content) = content else {
            return;
        };
        match heard.found {
            Told::Text(found) => {
                let following = content.following.as_ref();
                if following.is_some_and(|following| following.round == heard.round) {
                    content.hear(found, revision);
                }
            }
            Told::Page(found) => content.hear_page(heard.round, found),
        }
    }

    pub(super) fn side_panel_of(&self, window: &Window) -> (Option<SidePanel>, Option<SideText>) {
        let thread = window.thread();
        let panel = thread.and_then(|thread| self.side_panels.0.get(&thread));
        let content = panel.and_then(|panel| panel.content.as_ref());
        let (Some(thread), Some(panel), Some(content)) = (thread, panel, content) else {
            return (None, None);
        };
        let shown = SidePanel {
            thread: thread.0,
            step: content.step,
            can_go_back: panel.trail.can_go_back(),
            can_go_forward: panel.trail.can_go_forward(),
            shown: content.shown.clone(),
            view: content.view.clone(),
        };
        (Some(shown), content.text.clone())
    }

    pub(super) fn forget_side_panel(&mut self, thread: ThreadId) {
        self.side_panels.0.remove(&thread);
    }
}
