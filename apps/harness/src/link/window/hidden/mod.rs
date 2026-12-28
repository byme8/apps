mod driving;
mod host;

use std::io::BufRead;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send, sel};
use tauri::utils::config::BackgroundThrottlingPolicy;
use tauri::{AppHandle, Manager, WebviewWindowBuilder, Wry};

use super::host::WindowHost;
use crate::desk::{Host, WindowName, aside};
use driving::on_main;
use host::{Asking, HiddenHost};

const IN: &str = "in ";

pub fn kept_out_of_sight(
    window: WebviewWindowBuilder<'_, Wry, AppHandle>,
) -> WebviewWindowBuilder<'_, Wry, AppHandle> {
    window
        .visible(false)
        .focused(false)
        .background_throttling(BackgroundThrottlingPolicy::Disabled)
}

pub fn follow(app: &AppHandle, host: WindowHost) -> Box<dyn Host> {
    let asking = Asking::default();
    let hidden = HiddenHost {
        host,
        asking: asking.clone(),
    };
    let app = app.clone();
    aside("harness-input", move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            match line.split_once(' ').unwrap_or((&line, "")) {
                ("folder", path) => asking.folder_chosen(path),
                ("answer", words) => asking.answered(words),
                _ => obey(&app, &line),
            }
        }
        app.exit(0);
    });
    Box::new(hidden)
}

fn obey(app: &AppHandle, line: &str) {
    let to = line.strip_prefix(IN).and_then(|rest| rest.split_once(' '));
    let (name, line) = to.unwrap_or((WindowName::Main.label(), line));
    let (order, rest) = line.split_once(' ').unwrap_or((line, ""));
    let Some(window) = app.get_webview_window(name) else {
        println!("no window {name}");
        return;
    };
    match order {
        "eval" => {
            let _ = window.eval_with_callback(rest, |answer| println!("eval {answer}"));
        }
        "terminate" => terminate(),
        "key" | "close" | "menu" | "pid" | "place" | "least" | "state" => {
            let (order, rest) = (order.to_string(), rest.to_string());
            let _ = window.with_webview(move |view| on_main(&view, &order, &rest));
        }
        _ => println!("unknown order {order}"),
    }
}

fn terminate() {
    let nothing = None::<&AnyObject>;
    // SAFETY: the app exists since before the window, `performSelectorOnMainThread:` may be sent
    // from any thread, and `terminate:` takes one object that may be nil.
    unsafe {
        let app: Retained<AnyObject> = msg_send![class!(NSApplication), sharedApplication];
        let _: () = msg_send![
            &*app,
            performSelectorOnMainThread: sel!(terminate:),
            withObject: nothing,
            waitUntilDone: false,
        ];
    }
}
