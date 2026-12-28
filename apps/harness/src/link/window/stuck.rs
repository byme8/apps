use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use block2::RcBlock;
use objc2::msg_send;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSError, NSString};
use objc2_web_kit::WKWebView;
use tauri::webview::PlatformWebview;
use tauri::{AppHandle, Manager};

use crate::desk::{WindowName, aside};

const BETWEEN_ASKS: Duration = Duration::from_secs(3);
const LONGEST_ANSWER: Duration = Duration::from_secs(15);

fn ask(shown: &PlatformWebview, answered: flume::Sender<()>) {
    let told = RcBlock::new(move |_: *mut AnyObject, _: *mut NSError| {
        let _ = answered.send(());
    });
    // SAFETY: Tauri hands out the live WKWebView on the main thread, and the block may be called
    // at any time after this.
    unsafe {
        let view: &WKWebView = &*shown.inner().cast();
        view.evaluateJavaScript_completionHandler(&NSString::from_str("1"), Some(&told));
    }
}

fn end(shown: &PlatformWebview) {
    // SAFETY: Tauri hands out the live WKWebView on the main thread. The method takes nothing and
    // returns a pid_t.
    let pid: libc::pid_t = unsafe {
        let view: &WKWebView = &*shown.inner().cast();
        msg_send![view, _webProcessIdentifier]
    };
    if pid > 1 {
        // SAFETY: a signal to the process that WebKit runs for this view alone.
        unsafe { libc::kill(pid, libc::SIGKILL) };
    }
}

fn look(app: &AppHandle, is_stuck: &Arc<AtomicBool>) {
    let Some(window) = app.get_webview_window(WindowName::Main.label()) else {
        return;
    };
    let (asks, asked) = flume::bounded(1);
    let (answers, answered) = flume::bounded(1);
    let sent = window.with_webview(move |view| {
        ask(&view, answers);
        let _ = asks.send(());
    });
    if sent.is_err() || asked.recv().is_err() {
        return;
    }
    if answered.recv_timeout(LONGEST_ANSWER) != Err(flume::RecvTimeoutError::Timeout) {
        return;
    }
    let is_stuck = is_stuck.clone();
    let _ = window.with_webview(move |view| {
        if answered.is_empty() {
            is_stuck.store(true, Ordering::SeqCst);
            end(&view);
        }
    });
}

pub fn watch(app: AppHandle, is_stuck: Arc<AtomicBool>) {
    aside("harness-stuck", move || {
        loop {
            std::thread::sleep(BETWEEN_ASKS);
            look(&app, &is_stuck);
        }
    });
}
