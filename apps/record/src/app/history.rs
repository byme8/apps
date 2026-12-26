use super::App;
use crate::edit;
use crate::project::{Modification, Track};

impl App {
    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    pub fn begin_edit(&mut self) {
        if !self.editing {
            self.snapshot();
            self.editing = true;
        }
    }

    pub fn end_edit(&mut self) {
        self.editing = false;
    }

    pub(super) fn snapshot(&mut self) {
        self.history
            .push((self.project.tracks.clone(), self.project.groups.clone()));
        self.future.clear();
        self.dirty = true;
    }

    pub(super) fn restore(&mut self, undo: bool) {
        let (from, to) = if undo {
            (&mut self.history, &mut self.future)
        } else {
            (&mut self.future, &mut self.history)
        };
        let Some((tracks, groups)) = from.pop() else {
            return;
        };
        let tracks = std::mem::replace(&mut self.project.tracks, tracks);
        let groups = std::mem::replace(&mut self.project.groups, groups);
        to.push((tracks, groups));
        self.editing = false;
        if self.track().is_none() {
            self.selected = self.project.tracks.first().map(|t| t.id);
        }
        self.selection = None;
        self.dirty = true;
        self.stop_playback();
    }

    pub fn select(&mut self, id: u64) {
        if self.selected != Some(id) {
            self.selected = Some(id);
            self.selection = None;
        }
    }

    pub(super) fn change_track(
        &mut self,
        f: impl FnOnce(&mut Track, u64, u64) -> Result<(), String>,
    ) {
        let Some(track) = self.track() else {
            self.status = "Select a track first.".into();
            return;
        };
        let (a, b) = self.selection.unwrap_or((self.cursor, self.cursor));
        let (la, lb) = (track.local(a), track.local(b));
        let mut changed = track.clone();
        match f(&mut changed, la, lb) {
            Ok(()) => {
                self.snapshot();
                self.stop_playback();
                self.selection = None;
                if let Some(t) = self.project.track_mut(changed.id) {
                    *t = changed;
                }
            }
            Err(e) => self.status = e,
        }
    }

    pub(super) fn split(&mut self) {
        let Some(track) = self.track().cloned() else {
            return;
        };
        let keep = track.keep();
        let t = track.local(self.cursor);
        let at = edit::source_at(&keep, t).filter(|_| t > 0);
        let Some(at) = at else {
            self.status = "Place the cursor inside the selected track to split it.".into();
            return;
        };
        self.snapshot();
        let mut second = track.clone();
        second.name = format!("{} (2)", track.name);
        second.offset = track.offset + t as f64 / track.rate as f64;
        second.mods.push(Modification::Trim {
            start: at,
            end: track.frames,
        });
        if let Some(first) = self.project.track_mut(track.id) {
            first.mods.push(Modification::Trim { start: 0, end: at });
        }
        second.source = self.project.resolve(&track.source);
        let id = self.project.add_track(second, Some(track.id));
        self.renders.carry_shown(track.id, id);
        if self.originals.contains(&track.id) {
            self.originals.insert(id);
        }
        self.divide_playing(track.id, id);
        self.selected = Some(id);
        self.status = format!("Split {} into two tracks.", track.name);
    }

    pub(super) fn with_track(&mut self, id: u64, f: impl FnOnce(&mut Track)) {
        self.snapshot();
        if let Some(t) = self.project.track_mut(id) {
            f(t);
        }
    }
}
