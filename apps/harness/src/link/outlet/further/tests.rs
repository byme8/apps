use serde_json::Value;

use super::{Further, Shows};
use crate::link::beside::console::LogEntry;
use crate::link::beside::settings::Settings;
use crate::link::change::{Appearance, Batch};
use crate::link::outlet::console::Console;

const LIGHT: Appearance = Appearance::Light;

fn outlet() -> (Further, flume::Receiver<Batch>) {
    let (changes, batches) = flume::unbounded();
    let send = Box::new(move |batch| changes.send(batch).is_ok());
    (Further::new(send), batches)
}

fn kinds(batch: &Batch) -> Vec<String> {
    let written = serde_json::to_value(&batch.changes).expect("a batch");
    let changes = written.as_array().into_iter().flatten();
    let kinds = changes.map(|change| {
        let of = |value: &Value| value["kind"].as_str().unwrap_or_default().to_string();
        match change.get("change") {
            Some(inner) => format!("{} {}", of(change), of(inner)),
            None => of(change),
        }
    });
    kinds.collect()
}

fn line(number: u32) -> LogEntry {
    LogEntry {
        number,
        at: 0,
        line: "Said".to_string(),
        citations: Vec::new(),
        text: String::new(),
        images: 0,
    }
}

#[test]
fn settings_are_sent_when_they_differ() {
    let (mut outlet, batches) = outlet();
    let mut settings = Settings::default();
    outlet.show(LIGHT, &None, &Shows::Settings(&settings));
    outlet.show(LIGHT, &None, &Shows::Settings(&settings));
    settings.is_checking = true;
    outlet.show(LIGHT, &None, &Shows::Settings(&settings));

    let sent: Vec<Batch> = batches.try_iter().collect();
    let numbers: Vec<(u32, bool)> = sent.iter().map(|one| (one.number, one.whole)).collect();
    assert_eq!(numbers, [(1, true), (2, false)]);
    assert_eq!(kinds(&sent[0]), ["appearance", "device", "settings"]);
    assert_eq!(kinds(&sent[1]), ["settings"]);
}

#[test]
fn the_console_gets_its_log_whole_and_then_only_new_lines() {
    let (mut outlet, batches) = outlet();
    let mut console = Console::default();
    console.log.push(line(1));
    outlet.show(LIGHT, &None, &Shows::Console(&console));
    console.log.push(line(2));
    outlet.show(LIGHT, &None, &Shows::Console(&console));
    console.state.thread = Some(4);
    outlet.show(LIGHT, &None, &Shows::Console(&console));

    let sent: Vec<Vec<String>> = batches.try_iter().map(|batch| kinds(&batch)).collect();
    let whole = [
        "appearance",
        "device",
        "console kinds",
        "console scenarios",
        "console state",
        "console log",
    ];
    assert_eq!(sent[0], whole);
    assert_eq!(sent[1], ["console logged"]);
    assert_eq!(sent[2], ["console state", "console log"]);
}
