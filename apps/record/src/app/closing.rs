use gpui::Window;

use super::{App, Dialog, Next};

pub(super) const FINISHING: &str = "Finishing the export, then closing.";

#[derive(Default)]
pub(super) struct Closing {
    pub after_recording: bool,
    pub after_export: bool,
    failed: Option<String>,
}

impl Closing {
    fn requested(&self) -> bool {
        self.after_recording || self.after_export
    }

    pub fn note_failure(&mut self, reason: &str) {
        if self.requested() {
            self.failed.get_or_insert_with(|| reason.to_owned());
        }
    }
}

impl App {
    pub(super) fn finish_closing(&mut self, window: &mut Window) {
        if !self.closing.requested() || self.recording.is_some() {
            return;
        }
        if !self.exports.is_empty() {
            self.status = FINISHING.into();
            return;
        }
        let closing = std::mem::take(&mut self.closing);
        if let Some(e) = closing.failed {
            self.status = e;
        } else if self.dirty && !closing.after_recording {
            self.dialog = Some(Dialog::Discard(Next::Quit));
        } else {
            window.remove_window();
        }
    }
}
