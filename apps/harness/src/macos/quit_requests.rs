use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use flume::{Receiver, Sender};
use gpui::{App, Window};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{Message, msg_send};

use super::native_window::NativeWindow;

const BETWEEN_REPLIES: Duration = Duration::from_millis(50);

thread_local! {
    static CURRENT: RefCell<Option<QuitRequests>> = const { RefCell::new(None) };
}

struct Requests {
    is_held: Cell<bool>,
    is_over: Cell<bool>,
    waiting: RefCell<Vec<Retained<AnyObject>>>,
    arrived: Sender<()>,
    arrivals: Receiver<()>,
}

#[derive(Clone)]
pub struct QuitRequests(Rc<Requests>);

pub(super) fn must_wait(app: &AnyObject) -> bool {
    let Some(QuitRequests(requests)) = CURRENT.with_borrow(Clone::clone) else {
        return false;
    };
    if !requests.is_held.get() {
        return false;
    }
    requests.waiting.borrow_mut().push(app.retain());
    let _ = requests.arrived.send(());
    true
}

impl QuitRequests {
    pub fn open() -> Self {
        let (arrived, arrivals) = flume::unbounded();
        let requests = Self(Rc::new(Requests {
            is_held: Cell::new(false),
            is_over: Cell::new(false),
            waiting: RefCell::default(),
            arrived,
            arrivals,
        }));
        CURRENT.set(Some(requests.clone()));
        requests
    }

    pub async fn next(&self) {
        let _ = self.0.arrivals.recv_async().await;
    }

    pub fn hold(&self, is_held: bool) {
        self.0.is_held.set(is_held && !self.0.is_over.get());
    }

    pub fn are_waiting(&self) -> bool {
        !self.0.waiting.borrow().is_empty()
    }

    pub fn refuse(&self, cx: &App) {
        self.reply(false, cx);
    }

    pub fn let_go(&self, cx: &App) {
        self.0.is_over.set(true);
        self.0.is_held.set(false);
        self.reply(true, cx);
    }

    fn reply(&self, may_quit: bool, cx: &App) {
        let waiting = self.0.waiting.take();
        if waiting.is_empty() {
            return;
        }
        cx.spawn(async move |cx| {
            for app in waiting {
                // SAFETY: this is the NSApplication that asked, retained, and gpui's foreground
                // tasks run on the main thread, outside any borrow of `App`.
                let _: () =
                    unsafe { msg_send![&*app, replyToApplicationShouldTerminate: may_quit] };
                cx.background_executor().timer(BETWEEN_REPLIES).await;
            }
        })
        .detach();
    }

    pub fn bring_up(&self, window: &Window, cx: &App) {
        let Some(app) = self.0.waiting.borrow().last().cloned() else {
            return;
        };
        let native = NativeWindow::of(window);
        cx.spawn(async move |_| {
            // SAFETY: this is the NSApplication that asked, retained, and gpui's foreground
            // tasks run on the main thread, outside any borrow of `App`.
            let _: () = unsafe { msg_send![&*app, unhide: None::<&AnyObject>] };
            if let Some(native) = native {
                native.restore();
            }
        })
        .detach();
        window.activate_window();
    }
}
