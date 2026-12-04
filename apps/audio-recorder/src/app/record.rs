use super::{App, stamp};
use crate::project::{RECORDINGS_DIR, Track};
use crate::recorder::{Part, Recording};

impl App {
    pub(super) fn toggle_record(&mut self) {
        if let Some(rec) = &self.recording {
            rec.stop();
            return;
        }
        self.stop_playback();
        if crate::fixture::requested() {
            self.status = "Recording is off in the fixture.".into();
            return;
        }
        let ranked = self.settings.ranked_ids();
        if ranked.is_empty() {
            self.status =
                "No microphone is enabled. Open the microphone settings to enable one.".into();
            return;
        }
        let dir = match &self.project.dir {
            Some(dir) => dir.join(RECORDINGS_DIR),
            None => self.staging.clone(),
        };
        match Recording::start(ranked, dir, format!("take-{}", stamp())) {
            Ok(r) => {
                self.log.clear();
                self.fresh_takes.clear();
                self.recording = Some(r);
            }
            Err(e) => self.status = e,
        }
    }

    pub(super) fn finish_recording(&mut self, parts: Vec<Part>) {
        if parts.is_empty() {
            self.status = "Nothing was recorded.".into();
            return;
        }
        self.snapshot();
        let n = self
            .project
            .tracks
            .iter()
            .filter(|t| t.name.starts_with("Take "))
            .count()
            + 1;
        let mut offset = self.cursor;
        let mut takes = Vec::new();
        for (i, part) in parts.iter().enumerate() {
            let name = if parts.len() == 1 {
                format!("Take {n}")
            } else {
                format!("Take {n}.{}", i + 1)
            };
            let mut track = Track::new(
                name,
                "Recordings".into(),
                part.path.clone(),
                part.rate,
                part.frames,
            );
            track.notes = format!("Recorded with {}", part.device);
            track.offset = offset;
            offset += part.frames as f64 / part.rate as f64;
            takes.push(self.project.add_track(track, None));
        }
        self.selected = takes.last().copied();
        self.fresh_takes = takes;
        self.reveal_take = true;
        if self.project.dir.is_some() {
            self.write();
        } else {
            self.status =
                "Recorded. Save the project to give the recording a permanent folder.".into();
        }
    }
}
