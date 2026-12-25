use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{Context, Task, prelude::*};

use super::picker::Row;
use crate::files::list::{Listing, list};
use crate::files::rank::rank;
use crate::thread::mention;
use crate::ui::pane::Pane;

const FRESH_FOR: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct Files {
    listing: Option<Arc<Listing>>,
    read_at: Option<Instant>,
    reading: Option<Task<()>>,
    ranking: Option<Task<()>>,
}

impl Files {
    fn is_stale(&self) -> bool {
        let is_fresh = self.read_at.is_some_and(|at| at.elapsed() < FRESH_FOR);
        self.reading.is_none() && !is_fresh
    }

    pub fn is_read(&self) -> bool {
        self.listing.is_some()
    }

    pub fn is_capped(&self) -> bool {
        self.listing.as_ref().is_some_and(|listing| listing.capped)
    }
}

fn row(path: &str) -> Row {
    let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
    Row {
        name: name.to_string().into(),
        detail: folder.to_string().into(),
        written: mention::write(path).into(),
    }
}

fn ranked(listing: &Listing, typed: &str) -> Vec<Row> {
    rank(&listing.files, typed)
        .into_iter()
        .filter_map(|at| listing.files.get(at))
        .map(|path| row(path))
        .collect()
}

impl Pane {
    pub(super) fn search_files(&mut self, cx: &mut Context<Self>) {
        if self.composer.picker.files.is_stale() {
            self.read_files(cx);
        }
        self.rank_files(cx);
    }

    pub(in crate::ui::pane) fn forget_files(&mut self) {
        self.composer.picker.files = Files::default();
    }

    fn read_files(&mut self, cx: &mut Context<Self>) {
        let folder = self.folder.clone();
        let reading = cx.background_spawn(async move { list(&folder) });
        self.composer.picker.files.reading = Some(cx.spawn(async move |pane, cx| {
            let listing = reading.await;
            let _ = pane.update(cx, |pane, cx| {
                let files = &mut pane.composer.picker.files;
                files.listing = Some(Arc::new(listing));
                files.read_at = Some(Instant::now());
                files.reading = None;
                pane.rank_files(cx);
            });
        }));
    }

    fn rank_files(&mut self, cx: &mut Context<Self>) {
        let picker = &mut self.composer.picker;
        let Some(typed) = picker.path_typed() else {
            return;
        };
        let Some(listing) = picker.files.listing.clone() else {
            return;
        };
        let ranking = cx.background_spawn(async move { ranked(&listing, &typed) });
        picker.files.ranking = Some(cx.spawn(async move |pane, cx| {
            let rows = ranking.await;
            let _ = pane.update(cx, |pane, cx| {
                pane.composer.picker.answer(rows);
                cx.notify();
            });
        }));
    }
}
