use std::path::PathBuf;

use crate::desk::note::{Added, AddedFrom};
use crate::desk::{Desk, Note, WindowName};
use crate::thread::ThreadId;

impl Desk {
    pub(in crate::desk) fn bytes_came(
        &mut self,
        _: WindowName,
        upload: (ThreadId, u32),
        bytes: Vec<u8>,
    ) {
        let (thread, number) = upload;
        self.with_thread(thread, |talk| talk.bytes_came(number, bytes));
    }

    pub(in crate::desk) fn images_added(
        &mut self,
        thread: ThreadId,
        source: AddedFrom,
        added: Vec<Added>,
    ) {
        let is_leaving = self.leaving.is_some();
        let is_open = self.is_open(thread);
        let Some(talk) = self.opened(thread) else {
            let files: Vec<_> = added.iter().filter_map(Added::file).cloned().collect();
            self.store.discard_images(&files);
            return;
        };
        talk.images_added(source, added);
        if !is_open {
            talk.let_go_inserts();
        }
        if !is_leaving {
            talk.send_parked();
        }
    }

    pub(super) fn paste_files(&mut self, thread: ThreadId) {
        let inbox = self.inbox.clone();
        self.host.copied_files(Box::new(move |files| {
            let _ = inbox.send(Note::Copied { thread, files });
        }));
    }

    pub(in crate::desk) fn files_copied(&mut self, thread: ThreadId, files: Vec<PathBuf>) {
        if let Some(talk) = self.opened(thread) {
            talk.attach(files);
        }
    }

    pub(super) fn attach(&mut self, thread: ThreadId, files: Vec<PathBuf>) {
        if self.leaving.is_none() {
            self.files_copied(thread, files);
        }
    }
}
