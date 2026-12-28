use std::cell::Cell;
use std::path::PathBuf;

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSModalResponse, NSModalResponseOK, NSOpenPanel, NSWindow};
use objc2_foundation::ns_string;

pub type Then = Box<dyn FnOnce(Option<PathBuf>) + Send>;

pub fn choose_folder(window: &NSWindow, then: Then) {
    let Some(main) = MainThreadMarker::new() else {
        then(None);
        return;
    };
    let panel = NSOpenPanel::openPanel(main);
    panel.setCanChooseFiles(false);
    panel.setCanChooseDirectories(true);
    panel.setAllowsMultipleSelection(false);
    panel.setCanCreateDirectories(true);
    panel.setPrompt(Some(ns_string!("Add folder")));
    let then = Cell::new(Some(then));
    let chosen = panel.clone();
    let answered = RcBlock::new(move |response: NSModalResponse| {
        let is_chosen = response == NSModalResponseOK;
        let folder = is_chosen.then(|| chosen.URL()?.to_file_path()).flatten();
        if let Some(then) = then.take() {
            then(folder);
        }
    });
    panel.beginSheetModalForWindow_completionHandler(window, &answered);
}
