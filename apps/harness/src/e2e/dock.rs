use std::cell::RefCell;
use std::sync::Once;

use gpui::TestAppContext;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, NSObject};
use objc2::{AnyThread, DefinedClass, define_class, msg_send};
use serde_json::json;

use super::app::{App, launch};
use super::fixture::{Folder, ended, saved};
use crate::macos::quit_check;
use crate::thread::ThreadId;

const NOW: usize = 1;
const LATER: usize = 2;
const STOP_AND_QUIT: &str = "primary button \"Stop and quit\"";
const UNSENT: &str = "not sent yet";

define_class!(
    // SAFETY: NSObject has no rules for its subclasses, and the class has no `Drop`.
    #[unsafe(super(NSObject))]
    #[name = "HarnessEndToEndApplication"]
    #[ivars = RefCell<Vec<bool>>]
    struct Application;

    impl Application {
        #[unsafe(method(replyToApplicationShouldTerminate:))]
        fn reply(&self, may_quit: bool) {
            self.ivars().borrow_mut().push(may_quit);
        }

        #[unsafe(method(unhide:))]
        fn unhide(&self, _: Option<&AnyObject>) {}
    }
);

struct Dock {
    delegate: Retained<AnyObject>,
    application: Retained<Application>,
}

impl Dock {
    fn new() -> Self {
        static ONCE: Once = Once::new();
        ONCE.call_once(quit_check::install);
        let class = AnyClass::get(c"GPUIApplicationDelegate").expect("gpui's delegate");
        let application = Application::alloc().set_ivars(RefCell::default());
        // SAFETY: `new` and `init` are NSObject's own, and both results are owned objects.
        unsafe {
            Self {
                delegate: msg_send![class, new],
                application: msg_send![super(application), init],
            }
        }
    }

    fn asks(&self) -> usize {
        // SAFETY: `quit_check::install` has added this method with these types, and the object
        // answers the two messages Harness sends to the application that asked.
        unsafe { msg_send![&*self.delegate, applicationShouldTerminate: &*self.application] }
    }

    fn replies(&self) -> Vec<bool> {
        self.application.ivars().borrow().clone()
    }
}

fn has_stopped(app: &mut App) -> bool {
    app.settle();
    !app.hand.heard("shutdown").is_empty()
}

#[gpui::test]
fn the_dock_may_quit_at_once_when_nothing_works(cx: &mut TestAppContext) {
    // TEST_POINT: R17, a logout must not be held up by a Harness with nothing to lose
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);
    let dock = Dock::new();

    assert_eq!(dock.asks(), NOW);
    assert!(!app.shows(STOP_AND_QUIT));
}

#[gpui::test]
fn the_dock_waits_for_the_answer_about_a_working_thread(cx: &mut TestAppContext) {
    // TEST_POINT: R17, macOS must hear No after Cancel and Yes only after the threads have stopped
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);
    let dock = Dock::new();
    app.starts_turn("go");
    app.type_text(UNSENT);

    assert_eq!(dock.asks(), LATER);
    assert!(app.shows(STOP_AND_QUIT));
    assert!(dock.replies().is_empty());
    app.click("button \"Cancel\"");
    assert_eq!(dock.replies(), [false]);
    assert!(app.told("interrupt", "thread").is_empty());
    assert!(!has_stopped(&mut app));

    assert_eq!(dock.asks(), LATER);
    app.click(STOP_AND_QUIT);
    assert_eq!(app.told("interrupt", "thread"), [json!(1)]);
    assert_eq!(dock.replies(), [false]);
    app.update(1, ended("cancelled"));

    assert_eq!(dock.replies(), [false, true]);
    assert!(has_stopped(&mut app));
    let saved = folder.saved();
    let thread = saved.threads.iter().find(|record| record.id == ThreadId(1));
    assert_eq!(
        thread.map(|record| record.unsent.text.as_str()),
        Some(UNSENT)
    );
}
