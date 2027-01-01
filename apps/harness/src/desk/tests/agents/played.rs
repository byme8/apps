use std::fs;
use std::path::Path;

use serde_json::Value;

use super::kept::{Agent, Played, Row, Step, after, told};
use crate::desk::tests::Room;
use crate::desk::tests::hand::App;
use crate::server::command::Command;
use crate::server::event::Event;
use crate::store::record::Saved;
use crate::store::tests::support::Scratch;
use crate::thread::ThreadId;
use crate::thread::opening::offer::Offer;

const PLAYED: &str = include_str!("scenarios.json");
const DEMO: &str = "/tmp/harness-demo";
const HOME: &str = "/home/of-the-user";
const AT_ONCE: usize = 8;
const MANY: [usize; 2] = [16_001, 16_000];

fn many(count: usize) -> String {
    format!("{{{count} times n}}")
}

fn in_folder(demo: &str) -> Played {
    let home = std::env::home_dir().expect("a home folder");
    let text = PLAYED.replace(DEMO, demo);
    let text = text.replace(HOME, &home.display().to_string());
    let text = MANY.iter().fold(text, |text, count| {
        text.replace(&many(*count), &"n".repeat(*count))
    });
    serde_json::from_str(&text).expect("the scenarios as the old app played them")
}

fn prepared(scratch: Scratch, played: &Played, row: &Row, demo: &str) -> App {
    let room = Room::keeping(scratch, Saved::from(&played.stores[&row.store]));
    let conversations = room.desk.store.conversations();
    for Agent { harness, options } in &played.agents {
        for folder in [demo.to_string(), format!("{demo}-other")] {
            let options = options.clone();
            let commands = Vec::new();
            let offer = Offer { options, commands };
            conversations.keep_offer(&harness.id, Path::new(&folder), offer);
        }
    }
    let mut app = App::of(room);
    let offers = played.agents.iter();
    let offers = offers.map(|agent| (agent.harness.id.clone(), agent.options.clone()));
    app.hand.offers = offers.collect();
    let count = if row.has_second { 2 } else { 1 };
    let ready = played.agents[..count].iter();
    let ready = ready.map(|agent| agent.harness.clone()).collect();
    app.say(Event::Harnesses(ready));
    app
}

fn play(app: &mut App, steps: &[Step]) -> Vec<Value> {
    app.starts_turn("go");
    let answers = steps.iter().filter_map(|step| match step {
        Step::Call(what) => Some(app.call(what)),
        Step::Update { thread, update } => {
            app.update(*thread, update.clone());
            None
        }
    });
    answers.collect()
}

fn saved_now(app: &mut App) -> Value {
    let desk = &mut app.room.desk;
    let open: Vec<ThreadId> = desk.talks.keys().copied().collect();
    for thread in open {
        desk.save_unsent(thread);
    }
    after(desk.store.saved())
}

fn is_beside(command: &Command) -> bool {
    matches!(
        command,
        Command::Called { .. } | Command::Limits { .. } | Command::Offer { .. }
    )
}

fn ends_as_in_the_old_app(played: &Played, row: &Row, demo: &str) {
    let mut app = prepared(Scratch::new(), played, row, demo);
    let answers = play(&mut app, &row.steps);
    assert_eq!(answers, row.answers, "the answers of {}", row.name);
    let heard = app.hand.heard.iter().filter(|command| !is_beside(command));
    let heard: Vec<Value> = heard.map(told).collect();
    assert_eq!(heard, row.told, "what the agents were told in {}", row.name);
    assert_eq!(saved_now(&mut app), row.after, "the store of {}", row.name);
}

#[test]
fn every_scenario_that_calls_a_tool_ends_as_in_the_old_app() {
    let names = Scratch::new();
    let demo = names.file("demo").display().to_string();
    fs::create_dir_all(&demo).expect("a folder for the threads");
    fs::create_dir_all(format!("{demo}-other")).expect("a second folder");
    let played = in_folder(&demo);
    let each = played.rows.len().div_ceil(AT_ONCE);
    std::thread::scope(|scope| {
        for rows in played.rows.chunks(each) {
            let (played, demo) = (&played, &demo);
            scope.spawn(move || {
                for row in rows {
                    ends_as_in_the_old_app(played, row, demo);
                }
            });
        }
    });
}
