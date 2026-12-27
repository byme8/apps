mod looking;
mod recovering;
mod settling;
mod switching;
mod waiting;

use std::time::Duration;

use gpui::TestAppContext;
use serde_json::json;

use super::app::{App, launch};
use super::fixture::{Folder, ended, harnesses, saved, text};
use crate::server::event::{ConfigOption, Event};
use crate::store::Store;
use crate::thread::ThreadId;
use crate::thread::opening::offer::Offer;
use crate::thread::transcript::Content;
use crate::ui::pane::Pane;
use crate::ui::shell::Shell;

const SECOND: &str = "second";
const LONGEST: Duration = Duration::from_secs(20);

fn offer() -> Offer {
    let values = |names: &[&str]| {
        let values = names
            .iter()
            .map(|name| json!({ "value": name.to_lowercase(), "name": name }));
        values.collect::<Vec<_>>()
    };
    let options: Vec<ConfigOption> = serde_json::from_value(json!([
        { "id": "model", "name": "Model", "groups": [{ "values": values(&["Wide", "Narrow"]) }] },
        { "id": "effort", "name": "Effort", "groups": [{ "values": values(&["Light", "Deep"]) }] },
    ]))
    .expect("options in the server's shape");
    Offer {
        options,
        commands: Vec::new(),
    }
}

fn prepared() -> Folder {
    let start = saved(1, &[1]);
    let folder = Folder::new(&start);
    let mut store = Store::open(folder.data(), None);
    assert!(store.wait_for_list(LONGEST));
    let conversations = store.conversations();
    conversations.keep_offer(SECOND, &start.threads[0].folder, offer());
    assert!(store.end(), "an offer that is not written");
    folder
}

fn say_two_agents(app: &mut App) {
    let mut two = harnesses();
    let mut second = two[0].clone();
    second.id = SECOND.to_string();
    second.name = "Second agent".to_string();
    second.small_room = Some(240_000);
    two.push(second);
    app.hand.say(Event::Harnesses(two));
    app.settle();
}

fn two_agents(cx: &TestAppContext, folder: &Folder) -> App {
    let mut app = launch(cx, folder);
    say_two_agents(&mut app);
    app
}

fn turn(app: &mut App, message: &str, reply: &str) {
    app.starts_turn(message);
    app.update(1, text(reply));
    let mark = json!({ "event": "mark", "data": { "mark": reply } });
    app.update(1, mark);
    app.update(1, ended("endTurn"));
}

fn pane<R>(app: &mut App, f: impl FnOnce(&Pane, &gpui::App) -> R) -> R {
    app.settle();
    app.cx.update(|window, cx| {
        let shell = window.root::<Shell>().flatten().expect("Harness's window");
        let pane = shell.read(cx).pane_of(ThreadId(1)).expect("an open thread");
        f(pane.read(cx), cx)
    })
}

fn said(app: &mut App) -> Vec<String> {
    pane(app, |pane, _| {
        let entries = pane.thread().transcript().entries().iter();
        let texts = entries.filter_map(|entry| match &entry.content {
            Content::Text(text) => Some(text.text.clone()),
            Content::Tool(_) | Content::Plan(_) => None,
        });
        texts.collect()
    })
}
