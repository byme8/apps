use std::path::{Path, PathBuf};

use gpui::Context;

use super::flow_files::FlowFile;
use super::{App, Dialog};
use crate::flow::file::{self, Content, Problem, file_name, stem};
use crate::flow::{Changes, Filter, Flow, Link};

const EXTENSIONS: [&str; 2] = ["yaml", "yml"];
const BUILT_IN: [&str; 2] = ["Plain", "Voice"];

pub struct Listed {
    pub path: PathBuf,
    pub name: String,
    pub place: Option<String>,
    pub is_missing: bool,
}

fn tail(path: &Path, count: usize) -> PathBuf {
    let parts: Vec<_> = path.components().collect();
    parts[parts.len().saturating_sub(count)..].iter().collect()
}

fn shortest_place(path: &Path, others: &[&Path]) -> String {
    let count = (1..path.components().count())
        .find(|count| {
            let own = tail(path, *count);
            others.iter().all(|other| tail(other, *count) != own)
        })
        .unwrap_or(usize::MAX);
    tail(path, count).display().to_string()
}

fn tell_apart(files: &mut [Listed]) {
    let places: Vec<Option<String>> = files
        .iter()
        .map(|file| {
            let others: Vec<&Path> = files
                .iter()
                .filter(|other| other.path != file.path && other.name == file.name)
                .map(|other| other.path.as_path())
                .collect();
            let is_alone = others.is_empty() && !BUILT_IN.contains(&file.name.as_str());
            (!is_alone).then(|| shortest_place(&file.path, &others))
        })
        .collect();
    for (file, place) in files.iter_mut().zip(places) {
        file.place = place;
    }
}

fn file_dialog() -> rfd::AsyncFileDialog {
    rfd::AsyncFileDialog::new().add_filter("Flow", &EXTENSIONS)
}

impl App {
    pub fn list_flow_files(&mut self, id: u64) -> Vec<Listed> {
        let mut paths = self.settings.flows.clone();
        let track = self.project.track(id);
        let linked = track.and_then(|track| self.linked_file(&track.flow));
        paths.extend(linked.filter(|path| !self.settings.flows.contains(path)));
        let mut files: Vec<Listed> = paths
            .into_iter()
            .map(|path| {
                self.flow_files.check(&path);
                let file = self.flow_files.get(&path);
                let is_missing = file.is_some_and(FlowFile::is_missing);
                let name = file.filter(|_| !is_missing).and_then(FlowFile::name);
                Listed {
                    name: name.map_or_else(|| file_name(&path), str::to_owned),
                    path,
                    place: None,
                    is_missing,
                }
            })
            .collect();
        tell_apart(&mut files);
        files
    }

    fn usable(&mut self, path: &Path) -> bool {
        self.flow_files.check(path);
        let file = self.flow_files.get(path);
        match file.and_then(|file| file.problem(path)) {
            Some(problem) => {
                self.status = problem;
                false
            }
            None => true,
        }
    }

    fn link_to_file(&mut self, id: u64, path: &Path) {
        let flow = Flow::file(self.project.reference(path));
        if self.project.track(id).is_some_and(|t| t.flow != flow) {
            self.with_track(id, |t| t.flow = flow);
        }
    }

    pub(super) fn choose_flow_file(&mut self, id: u64, path: &Path) {
        let track = self.project.track(id);
        let linked = track.and_then(|track| self.linked_file(&track.flow));
        if self.usable(path) && linked.as_deref() != Some(path) {
            self.link_to_file(id, path);
        }
    }

    pub(crate) fn import_flow(&mut self, id: u64, path: &Path) {
        let path = self.flow_path(path);
        if self.project.track(id).is_none() || !self.usable(&path) {
            return;
        }
        self.link_to_file(id, &path);
        self.status = format!("Imported {}", file_name(&path));
        self.settings.remember_flow(path);
    }

    pub(super) fn ask_flow_to_import(&mut self, id: u64, cx: &mut Context<Self>) {
        self.prompt(file_dialog().pick_file(), cx, move |app, file| {
            if let Some(file) = file {
                app.import_flow(id, file.path());
            }
        });
    }

    pub(super) fn ask_where_to_save_flow(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(track) = self.project.track(id) else {
            return;
        };
        let name = match track.flow.link {
            Link::Voice { .. } => "My voice.yaml",
            _ => "My flow.yaml",
        };
        let mut dialog = file_dialog().set_file_name(name);
        if self.project.dir.is_some() {
            dialog = dialog.set_directory(self.flow_path(Path::new("")));
        }
        self.prompt(dialog.save_file(), cx, move |app, file| {
            if let Some(file) = file {
                app.save_flow_as(id, file.path());
            }
        });
    }

    pub(crate) fn save_flow_as(&mut self, id: u64, path: &Path) {
        let Some(track) = self.project.track(id) else {
            return;
        };
        let filters = self.filters_of(track).to_vec();
        let path = self.flow_path(path);
        if self.write_flow(&path, stem(&path), filters) {
            self.link_to_file(id, &path);
            self.settings.remember_flow(path);
        }
    }

    fn write_flow(&mut self, path: &Path, name: String, filters: Vec<Filter>) -> bool {
        match file::write(path, &name, &filters) {
            Ok(text) => {
                let file = FlowFile::written(Content { name, filters }, text);
                self.flow_files.put(path.to_path_buf(), file);
                self.status = format!("Saved {}", file_name(path));
                true
            }
            Err(reason) => {
                self.status = reason;
                false
            }
        }
    }

    fn changed_file(&self, id: u64) -> Option<(PathBuf, Changes)> {
        let flow = &self.project.track(id)?.flow;
        Some((self.linked_file(flow)?, flow.changes.clone()?))
    }

    pub(super) fn apply_flow(&mut self, id: u64) {
        let Some((path, Changes { filters, base })) = self.changed_file(id) else {
            return;
        };
        let on_disk = file::read(&path).map(|text| file::parse(&text, &path));
        let is_expected = match on_disk {
            Err(Problem::Missing) => true,
            Ok(Ok(content)) => content.filters == base || content.filters == filters,
            _ => false,
        };
        if is_expected {
            self.overwrite_flow(id);
        } else {
            self.dialog = Some(Dialog::OverwriteFlow(id, file_name(&path)));
        }
    }

    fn name_to_keep(&self, path: &Path) -> String {
        let loaded = || {
            let file = self.flow_files.get(path);
            file.and_then(FlowFile::name).map(str::to_owned)
        };
        let name = match file::read(path) {
            Ok(text) => match file::parse(&text, path) {
                Ok(content) => Some(content.name),
                Err(_) => file::name_in(&text).or_else(loaded),
            },
            Err(_) => loaded(),
        };
        name.unwrap_or_else(|| stem(path))
    }

    pub(super) fn overwrite_flow(&mut self, id: u64) {
        let Some((path, Changes { filters, .. })) = self.changed_file(id) else {
            return;
        };
        if self.write_flow(&path, self.name_to_keep(&path), filters) {
            self.with_track(id, |t| t.flow.changes = None);
        }
    }
}
