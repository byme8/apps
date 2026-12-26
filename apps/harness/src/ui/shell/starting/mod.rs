mod default_mode;

use std::path::{Path, PathBuf};

use gpui::{Bounds, Context, PathPromptOptions, Pixels, Window};

use super::Shell;
use super::threads::TO_BE_CHOSEN;
use crate::store::record::GroupId;
use crate::store::tree::Place;
use crate::thread::ThreadId;
use crate::ui::new_thread::{FolderEvent, Offered};
use crate::ui::sidebar::model::{folder_choices, folder_name};

#[derive(Clone, Copy)]
pub enum Target {
    New(Place),
    Draft(ThreadId),
}

impl Shell {
    fn current_folder(&self) -> Option<PathBuf> {
        let record = self.store.thread(self.active?)?;
        Some(record.folder.clone())
    }

    pub(super) fn ask_for_thread(
        &mut self,
        place: Place,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog.is_some() || !self.store.is_listed() {
            return;
        }
        let saved = self.store.saved();
        let filtered = saved.filtered_folders();
        let known = saved.known_folders();
        let offered = if filtered.is_empty() { known } else { filtered };
        let only = match offered.as_slice() {
            [] => self.current_folder(),
            [only] => Some(only.to_path_buf()),
            _ => return self.pick_folder(Target::New(place), None, window, cx),
        };
        match only {
            Some(folder) => self.start_at(&folder, place, window, cx),
            None => Self::choose_folder(Target::New(place), window, cx),
        }
    }

    pub(super) fn start_in_group(
        &mut self,
        group: GroupId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let place = Place::Group(group);
        match self.store.saved().folder_of_group(group) {
            Some(folder) => self.start_at(&folder, place, window, cx),
            None => self.ask_for_thread(place, window, cx),
        }
    }

    pub(super) fn start_here(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_some() || !self.store.is_listed() {
            return;
        }
        let saved = self.store.saved();
        let latest = || saved.known_folders().first().map(|f| f.to_path_buf());
        match self.current_folder().or_else(latest) {
            Some(folder) => self.start_in(&folder, window, cx),
            None => Self::choose_folder(Target::New(Place::Folder), window, cx),
        }
    }

    pub(super) fn offered_folders(&self, target: Target) -> Vec<Offered> {
        let current = match target {
            Target::New(_) => self.current_folder(),
            Target::Draft(draft) => self.store.thread(draft).map(|r| r.folder.clone()),
        };
        let mut offered: Vec<Offered> = folder_choices(self.store.saved())
            .into_iter()
            .map(|choice| Offered {
                is_current: false,
                path: choice.path,
                name: choice.name,
            })
            .collect();
        let Some(current) = current else {
            return offered;
        };
        let at = offered.iter().position(|offered| offered.path == current);
        let mut first = at.map_or_else(
            || Offered {
                name: folder_name(&current),
                path: current.clone(),
                is_current: false,
            },
            |at| offered.remove(at),
        );
        first.is_current = matches!(target, Target::Draft(_));
        offered.insert(0, first);
        offered
    }

    pub(super) fn pick_folder_for(
        &mut self,
        draft: ThreadId,
        near: Option<Bounds<Pixels>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.pick_folder(Target::Draft(draft), near, window, cx);
    }

    pub(super) fn folder_event(
        &mut self,
        target: Target,
        event: &FolderEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            FolderEvent::Picked(folder) => self.use_folder(target, folder, window, cx),
            FolderEvent::Add => Self::choose_folder(target, window, cx),
            FolderEvent::Cancelled => {}
        }
    }

    pub(super) fn choose_folder(target: Target, window: &Window, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Add folder".into()),
        });
        cx.spawn_in(window, async move |shell, cx| {
            let Ok(Ok(Some(paths))) = picked.await else {
                return;
            };
            let Some(folder) = paths.into_iter().next() else {
                return;
            };
            let _ = shell.update_in(cx, |shell, window, cx| {
                shell.regroup(cx, |saved| saved.add_folder(folder.clone()));
                shell.use_folder(target, &folder, window, cx);
            });
        })
        .detach();
    }

    fn use_folder(
        &mut self,
        target: Target,
        folder: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match target {
            Target::New(place) => self.start_at(folder, place, window, cx),
            Target::Draft(draft) => self.move_draft(draft, folder, cx),
        }
    }

    pub(super) fn start_in(&mut self, folder: &Path, window: &mut Window, cx: &mut Context<Self>) {
        self.start_at(folder, Place::Folder, window, cx);
    }

    pub(super) fn start_at(
        &mut self,
        folder: &Path,
        place: Place,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_fitting = |id: &ThreadId| {
            let record = self.store.thread(*id);
            record.is_some_and(|record| record.folder == folder) && self.is_blank(*id, cx)
        };
        if let Some(blank) = self.active.filter(is_fitting) {
            self.place(blank, place, cx);
            self.show_section_of(blank, cx);
            self.unfold_above(blank, cx);
            self.refresh(cx);
            self.focus_message(window, cx);
        } else {
            let agent = self.agent_to_start();
            self.add_draft(&agent, folder, place, window, cx);
        }
        self.close_threads(window, cx);
    }

    fn agent_to_start(&self) -> String {
        let last = self.store.saved().last_harness.as_ref();
        let ready = self.harnesses.iter().filter(|harness| harness.is_ready());
        let mut offered = ready.chain(&self.harnesses);
        let chosen = offered
            .clone()
            .find(|harness| harness.is_ready() && Some(&harness.id) == last)
            .or_else(|| offered.next());
        chosen.map_or_else(|| TO_BE_CHOSEN.to_string(), |harness| harness.id.clone())
    }

    fn move_draft(&mut self, draft: ThreadId, folder: &Path, cx: &mut Context<Self>) {
        let record = self.store.thread(draft);
        if record.is_none_or(|record| record.started || record.folder == folder) {
            return;
        }
        self.store.edit(cx, draft, |record| {
            record.folder = folder.to_path_buf();
            record.session = None;
        });
        if let Some(pane) = self.panes.get(&draft) {
            pane.update(cx, |pane, cx| pane.move_to(folder.to_path_buf(), cx));
        }
        self.terminal.end(draft, cx);
        self.refresh(cx);
    }
}
