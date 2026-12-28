use std::cell::{Cell, RefCell};

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSAlertStyle, NSModalResponse, NSWindow};
use objc2_foundation::{NSString, ns_string};

use crate::desk::Question;

pub type Then = Box<dyn FnOnce(bool) + Send>;

thread_local! {
    static OPEN: RefCell<Option<(Retained<NSWindow>, Retained<NSAlert>)>> = const { RefCell::new(None) };
}

pub fn alert(main: MainThreadMarker, question: &Question) -> Retained<NSAlert> {
    let alert = NSAlert::new(main);
    alert.setAlertStyle(NSAlertStyle::Critical);
    alert.setMessageText(&NSString::from_str(&question.title));
    alert.setInformativeText(&NSString::from_str(&question.text));
    let confirm = alert.addButtonWithTitle(&NSString::from_str(&question.confirm));
    confirm.setHasDestructiveAction(true);
    confirm.setKeyEquivalent(ns_string!(""));
    alert.addButtonWithTitle(ns_string!("Cancel"));
    alert
}

pub fn ask(window: Retained<NSWindow>, question: &Question, then: Then) {
    let Some(main) = MainThreadMarker::new() else {
        then(false);
        return;
    };
    let alert = alert(main, question);
    let then = Cell::new(Some(then));
    let answered = RcBlock::new(move |response: NSModalResponse| {
        OPEN.set(None);
        if let Some(then) = then.take() {
            then(response == NSAlertFirstButtonReturn);
        }
    });
    alert.beginSheetModalForWindow_completionHandler(&window, Some(&answered));
    OPEN.set(Some((window, alert)));
}

pub fn stop_asking() {
    if let Some((window, alert)) = OPEN.take() {
        window.endSheet(&alert.window());
    }
}
