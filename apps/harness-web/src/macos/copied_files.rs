use std::path::PathBuf;

use objc2::ClassType;
use objc2_app_kit::NSPasteboard;
use objc2_foundation::{NSArray, NSURL};

fn on(board: &NSPasteboard) -> Vec<PathBuf> {
    let wanted = NSArray::from_slice(&[NSURL::class()]);
    // SAFETY: the array holds a class that AppKit can read from a pasteboard, and no options
    // are given.
    let read = unsafe { board.readObjectsForClasses_options(&wanted, None) };
    let addresses = read.into_iter().flatten();
    addresses
        .filter_map(|found| found.downcast::<NSURL>().ok())
        .filter(|address| address.isFileURL())
        .filter_map(|address| Some(address.filePathURL()?.path()?.to_string().into()))
        .collect()
}

pub fn now() -> Vec<PathBuf> {
    on(&NSPasteboard::generalPasteboard())
}

#[cfg(test)]
mod tests {
    use objc2::msg_send;
    use objc2::runtime::ProtocolObject;
    use objc2_app_kit::NSPasteboardTypeString;
    use objc2_foundation::{NSString, ns_string};

    use super::*;

    #[test]
    fn copied_files_are_read_by_their_paths_and_nothing_else_is() {
        let board = NSPasteboard::pasteboardWithUniqueName();
        let paths = ["/tmp", "/tmp/no such file \u{0457}.txt"].map(PathBuf::from);
        board.clearContents();
        let address = |path: &PathBuf| {
            let address = NSURL::from_file_path(path).expect("a whole path");
            ProtocolObject::from_retained(address)
        };
        let written: Vec<_> = paths.iter().map(address).collect();
        assert!(board.writeObjects(&NSArray::from_retained_slice(&written)));
        assert_eq!(on(&board), paths);

        board.clearContents();
        // SAFETY: the name of the type is a constant of AppKit that lives as long as the process.
        let plain = unsafe { NSPasteboardTypeString };
        board.setString_forType(&NSString::from_str("file:///tmp"), plain);
        assert_eq!(on(&board), Vec::<PathBuf>::new());
        let web = NSURL::URLWithString(ns_string!("https://example.com/a.txt"));
        let web = ProtocolObject::from_retained(web.expect("an address"));
        board.clearContents();
        board.writeObjects(&NSArray::from_retained_slice(&[web]));
        assert_eq!(on(&board), Vec::<PathBuf>::new());
        // SAFETY: the method takes and returns nothing, and the pasteboard is this test's own.
        let () = unsafe { msg_send![&board, releaseGlobally] };
    }
}
