use super::Talk;
use crate::store::record::Record;
use crate::thread::ending::line_of;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Written {
    pub line: String,
    pub is_back: bool,
}

impl Written {
    pub fn kept(record: &Record, is_returned: bool) -> Self {
        let unsent = &record.unsent;
        let has_unsent = !unsent.text.trim().is_empty() || !unsent.images.is_empty();
        if !is_returned || !has_unsent {
            return Self::default();
        }
        Self {
            line: line_of(&unsent.text),
            is_back: true,
        }
    }
}

impl Talk {
    pub(super) fn note_written(&mut self, text: &str) {
        self.written = Written {
            line: line_of(text),
            is_back: false,
        };
    }

    pub fn recall_written(&mut self, written: Written) {
        self.written = written;
    }

    pub(super) fn note_back(&mut self, text: &str) {
        self.written = Written {
            line: line_of(text),
            is_back: true,
        };
    }

    pub(super) fn forget_returned(&mut self) {
        self.written.is_back = false;
    }

    pub(super) fn forget_emptied(&mut self) {
        if !self.holds_written() {
            self.written.is_back = false;
        }
    }

    fn holds_written(&self) -> bool {
        !self.unsent_text().trim().is_empty() || !self.in_box.kept().is_empty()
    }

    pub fn written(&self) -> Written {
        Written {
            line: self.written.line.clone(),
            is_back: self.written.is_back && self.holds_written(),
        }
    }
}
