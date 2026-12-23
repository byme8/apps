mod idle;
mod options;
mod reading;
mod sending;
mod waiting;

use super::app::App;
use crate::thread::ThreadId;
use crate::thread::transcript::Content;
use crate::ui::pane::Pane;
use crate::ui::shell::Shell;

fn pane<R>(app: &mut App, thread: u64, f: impl FnOnce(&Pane) -> R) -> Option<R> {
    app.settle();
    app.cx.update(|window, cx| {
        let shell = window.root::<Shell>().flatten().expect("Harness's window");
        let pane = shell.read(cx).pane_of(ThreadId(thread));
        pane.map(|pane| f(pane.read(cx)))
    })
}

fn contents(app: &mut App, thread: u64) -> Vec<Content> {
    let contents = pane(app, thread, |pane| {
        let entries = pane.thread().transcript().entries();
        entries.iter().map(|entry| entry.content.clone()).collect()
    });
    contents.expect("an open thread")
}

fn said(app: &mut App, thread: u64) -> Vec<String> {
    let contents = contents(app, thread);
    let texts = contents.into_iter().filter_map(|content| match content {
        Content::Text(text) => Some(text.text),
        Content::Tool(_) | Content::Plan(_) => None,
    });
    texts.collect()
}

fn queued(app: &mut App, thread: u64) -> Vec<String> {
    let queued = pane(app, thread, |pane| {
        let messages = pane.thread().queue().messages();
        messages.map(|message| message.text.clone()).collect()
    });
    queued.expect("an open thread")
}
