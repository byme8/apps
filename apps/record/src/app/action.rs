use std::mem::discriminant;
use std::path::PathBuf;

use gpui::{Context, Window};

use super::App;
use crate::edit;
use crate::encode::Format;
use crate::flow::Flow;
use crate::project::Track;

#[derive(Clone, Copy, PartialEq)]
pub enum Target {
    Mix,
    Track(u64),
}

pub enum Dialog {
    Rename(u64),
    NewGroup,
    Export(Target, Format),
    Discard(Next),
    Mics,
    OverwriteFlow(u64, String),
}

#[derive(Clone, Copy)]
pub enum Next {
    New,
    Open,
    Quit,
}

#[derive(Clone)]
pub enum Action {
    New,
    Open,
    Save,
    Import,
    Export(Target),
    ExportAs(Target, Format),
    BeginRename(u64),
    BeginGroup,
    Mics,
    Select(u64),
    ToggleRecord,
    TogglePlay,
    PlayFrom(f64),
    PlayTrack(u64),
    Cut,
    Trim,
    Split,
    Undo,
    Redo,
    RemoveTrack(u64),
    MoveTrack(u64, String),
    RenameTrack(u64, String),
    AddGroup(String),
    Mute(u64),
    Solo(u64),
    RemoveMod(u64, usize),
    SetFlow(u64, Flow),
    UpdateVoice(u64),
    ChooseFlowFile(u64, PathBuf),
    ImportFlow(u64),
    SaveFlowAs(u64),
    ApplyFlow(u64),
    OverwriteFlow(u64),
    ToggleOriginal(u64),
    MoveMic(usize, isize),
    ToggleMic(usize),
    Reveal(u64),
    Go(Next),
}

impl App {
    pub fn apply(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            Action::New | Action::Open if self.dirty => {
                let next = if matches!(action, Action::New) {
                    Next::New
                } else {
                    Next::Open
                };
                self.dialog = Some(Dialog::Discard(next));
            }
            Action::New => self.go(Next::New, window, cx),
            Action::Open => self.go(Next::Open, window, cx),
            Action::Go(next) => self.go(next, window, cx),
            Action::Save => self.save(cx),
            Action::Import => self.import(cx),
            Action::Export(target) => self.begin_export(target),
            Action::ExportAs(target, format) => self.export(target, format, cx),
            Action::BeginRename(id) => {
                let name = self
                    .project
                    .track(id)
                    .map(|t| t.name.clone())
                    .unwrap_or_default();
                self.dialog = Some(Dialog::Rename(id));
                self.ui.name_field(name, "Track name", window, cx);
            }
            Action::BeginGroup => {
                self.dialog = Some(Dialog::NewGroup);
                self.ui.name_field(String::new(), "Group name", window, cx);
            }
            Action::Mics => self.dialog = Some(Dialog::Mics),
            Action::Select(id) => self.select(id),
            Action::ToggleRecord => self.toggle_record(),
            Action::TogglePlay => self.play(None, None),
            Action::PlayFrom(t) => self.play(Some(t), self.playing_track()),
            Action::PlayTrack(id) => self.play(None, Some(id)),
            Action::Cut => self.change_track(|track, a, b| {
                if a >= b {
                    return Err("Select a range on the track to cut.".into());
                }
                let cuts = edit::cuts(&track.keep(), a, b);
                track.mods.extend(cuts);
                Ok(())
            }),
            Action::Trim => self.change_track(|track, a, b| {
                if a >= b {
                    return Err("Select the range of the track to keep.".into());
                }
                let trim =
                    edit::trim(&track.keep(), a, b).ok_or("The selection is outside the track.")?;
                track.mods.push(trim);
                track.offset += a as f64 / track.rate as f64;
                Ok(())
            }),
            Action::Split => self.split(),
            Action::Undo => self.restore(true),
            Action::Redo => self.restore(false),
            Action::RemoveTrack(id) => {
                self.snapshot();
                self.project.tracks.retain(|t| t.id != id);
                if self.selected == Some(id) {
                    self.selected = None;
                }
            }
            Action::MoveTrack(id, group) => self.with_track(id, |t| t.group = group),
            Action::RenameTrack(_, name) if name.is_empty() => {}
            Action::RenameTrack(id, name) => self.with_track(id, |t| t.name = name),
            Action::AddGroup(name) => {
                if !name.is_empty() && !self.project.groups.contains(&name) {
                    self.snapshot();
                    self.project.groups.push(name);
                }
            }
            Action::Mute(id) => self.with_track(id, |t| t.muted = !t.muted),
            Action::Solo(id) => self.with_track(id, |t| t.solo = !t.solo),
            Action::RemoveMod(id, index) => self.with_track(id, |t| {
                if index < t.mods.len() {
                    t.mods.remove(index);
                }
            }),
            Action::SetFlow(id, flow) => {
                let same = |t: &Track| discriminant(&t.flow.link) == discriminant(&flow.link);
                if self.project.track(id).is_some_and(|t| !same(t)) {
                    self.with_track(id, |t| t.flow = flow);
                }
            }
            Action::UpdateVoice(id) => {
                if self.project.track(id).is_some_and(|t| t.flow.outdated()) {
                    self.with_track(id, |t| t.flow = Flow::voice());
                }
            }
            Action::ChooseFlowFile(id, path) => self.choose_flow_file(id, &path),
            Action::ImportFlow(id) => self.ask_flow_to_import(id, cx),
            Action::SaveFlowAs(id) => self.ask_where_to_save_flow(id, cx),
            Action::ApplyFlow(id) => self.apply_flow(id),
            Action::OverwriteFlow(id) => self.overwrite_flow(id),
            Action::ToggleOriginal(id) => self.toggle_original(id),
            Action::MoveMic(i, by) => {
                let j = i as isize + by;
                if j >= 0 && (j as usize) < self.settings.priority.len() {
                    self.settings.priority.swap(i, j as usize);
                    let _ = self.settings.save();
                }
            }
            Action::ToggleMic(i) => {
                if let Some(m) = self.settings.priority.get_mut(i) {
                    m.enabled = !m.enabled;
                    let _ = self.settings.save();
                }
            }
            Action::Reveal(id) => {
                if let Some(t) = self.project.track(id) {
                    let path = self.project.resolve(&t.source);
                    #[cfg(target_os = "windows")]
                    let _ = std::process::Command::new("explorer")
                        .arg("/select,")
                        .arg(&path)
                        .spawn();
                    #[cfg(target_os = "macos")]
                    let _ = std::process::Command::new("open")
                        .arg("-R")
                        .arg(&path)
                        .spawn();
                    #[cfg(all(unix, not(target_os = "macos")))]
                    let _ = std::process::Command::new("xdg-open")
                        .arg(path.parent().unwrap_or(&path))
                        .spawn();
                }
            }
        }
    }
}
