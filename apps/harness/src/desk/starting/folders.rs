use std::path::{Path, PathBuf};

use crate::desk::composing::Choosing;
use crate::desk::starting::StartAt;
use crate::desk::windows::Next;
use crate::desk::{Desk, Note, WindowName};
use crate::link::intent::{AtFolder, FolderAct};
use crate::list::items::section_of;
use crate::list::model::SectionKey;
use crate::store::record::Record;
use crate::thread::ThreadId;

impl Desk {
    pub(in crate::desk) fn choose_folder(&mut self, window: WindowName) {
        if !self.is_asking(window) && self.store.is_listed() {
            self.ask_for_folder(window, Choosing::Sidebar);
        }
    }

    pub(in crate::desk) fn choose_folder_of(&mut self, window: WindowName, draft: ThreadId) {
        self.ask_for_folder(window, Choosing::Draft(draft));
    }

    fn ask_for_folder(&mut self, window: WindowName, what: Choosing) {
        let Some(asking) = self.window_mut(window) else {
            return;
        };
        if asking.composing.choosing.is_some() {
            return;
        }
        asking.composing.choosing = Some(what);
        let inbox = self.inbox.clone();
        self.host.choose_folder(
            window,
            Box::new(move |folder| {
                let _ = inbox.send(Note::FolderChosen { window, folder });
            }),
        );
    }

    pub(in crate::desk) fn folder_chosen(&mut self, name: WindowName, folder: Option<PathBuf>) {
        let place = self.awaited_place(name);
        let window = self.window_mut(name);
        let what = window.and_then(|window| window.composing.choosing.take());
        let Some(folder) = folder.filter(|_| self.leaving.is_none()) else {
            return;
        };
        self.store.change(|saved| saved.add_folder(folder.clone()));
        match what {
            Some(Choosing::Draft(draft)) => self.move_draft_to(draft, &folder),
            Some(Choosing::Sidebar) | None => {
                self.flush(name, Next::Draft(StartAt { folder, place }));
            }
        }
    }

    pub(in crate::desk) fn move_draft_to(&mut self, draft: ThreadId, folder: &Path) {
        let record = self.store.thread(draft);
        let Some(record) = record.filter(|r| !r.started && r.folder != folder) else {
            return;
        };
        let default = self.store.saved().default_modes.get(&record.harness);
        let default = default.cloned();
        self.store.edit(draft, |record| {
            record.folder = folder.to_path_buf();
            record.session = None;
            record.begin_in(default.as_deref());
        });
        let picked = self.store.thread(draft).map(Record::picked);
        self.with_thread(draft, |talk| {
            talk.move_to(folder.to_path_buf(), picked.unwrap_or_default());
        });
        self.end_terminal(draft);
        self.forget_side_panel(draft);
        self.show_folder(folder);
        self.list_is_old();
    }

    pub(in crate::desk) fn act_on_folder(&mut self, at: &AtFolder) {
        let folder = Path::new(&at.folder);
        self.store.change(|saved| match at.act {
            FolderAct::Remove => saved.remove_folder(folder),
            FolderAct::Symbols { is_on } => saved.switch_symbols(folder, is_on),
        });
    }

    pub(in crate::desk) fn filter(&mut self, folders: Vec<String>) {
        let folders = folders.into_iter().map(PathBuf::from).collect();
        self.store.change(|saved| saved.folder_filter = folders);
    }

    pub(in crate::desk) fn toggle(&mut self, section: &str) {
        let key = section_of(section);
        self.store.change(|saved| match key {
            Some(SectionKey::Group(id)) => {
                if let Some(group) = saved.groups.iter_mut().find(|group| group.id == id) {
                    group.collapsed = !group.collapsed;
                }
            }
            Some(SectionKey::Folder(folder)) => {
                let collapsed = &mut saved.collapsed_folders;
                match collapsed.iter().position(|shut| *shut == folder) {
                    Some(at) => {
                        collapsed.remove(at);
                    }
                    None => collapsed.push(folder),
                }
            }
            Some(SectionKey::Settled) | None => {}
        });
    }

    pub(super) fn show_folder(&mut self, folder: &Path) {
        self.store
            .change(|saved| saved.collapsed_folders.retain(|shut| shut != folder));
    }
}
