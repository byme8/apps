use serde_json::{Value, json};

use super::{AtConsole, filled};
use crate::link::beside::console::{AskedQuestion, Filled, Kind, KindForm, PlannedStep};
use crate::link::change::StepProgress;
use crate::server::manual::Finish;

fn at_turn() -> AtConsole {
    AtConsole::live(&json!({ "inTurn": true }))
}

fn as_it_stands(form: &KindForm) -> Filled {
    let texts: Vec<&str> = form
        .fields
        .iter()
        .map(|field| field.text.as_str())
        .collect();
    Filled {
        asks: form.asks == Some(true),
        questions: vec![asked("Which?", "One")],
        steps: vec![step("Read", StepProgress::Pending)],
        ..filled(form.kind, &texts)
    }
}

fn asked(text: &str, choices: &str) -> AskedQuestion {
    AskedQuestion {
        header: " Width ".to_string(),
        text: text.to_string(),
        choices: choices.to_string(),
        is_multiple: true,
    }
}

fn step(text: &str, progress: StepProgress) -> PlannedStep {
    PlannedStep {
        text: text.to_string(),
        progress,
    }
}

fn acts_of(filled: Filled) -> Value {
    let mut at = at_turn();
    assert_eq!(at.uses(filled), None);
    at.act()
}

#[test]
fn every_form_can_be_used_as_it_stands() {
    let mut at = at_turn();
    let kinds = at.room.desk.console_shown().kinds.clone();
    let mut done = Vec::new();
    for form in &kinds {
        at.room.to_agents();
        assert_eq!(at.uses(as_it_stands(form)), None, "{}", form.label);
        let act = at.act();
        done.push((form.label.as_str(), act["do"].as_str().map(str::to_string)));
    }
    let expected = [
        ("Think", "think"),
        ("Read", "tool"),
        ("Edit", "ask"),
        ("Create", "ask"),
        ("Command", "ask"),
        ("Search", "tool"),
        ("Fetch", "tool"),
        ("Other tool", "tool"),
        ("Question", "question"),
        ("Plan", "plan"),
        ("Page", "page"),
        ("Blocked page", "page"),
        ("Page from a file", "page"),
        ("Change its source", "changeFile"),
    ];
    let expected = expected.map(|(label, act)| (label, Some(act.to_string())));
    assert_eq!(done, expected);
}

#[test]
fn the_tools_are_named_after_what_they_do() {
    for (kind, texts, title, tool, input) in [
        (
            Kind::Read,
            ["a.ts", "text", ""],
            "Read a.ts",
            "read",
            Value::Null,
        ),
        (
            Kind::Search,
            ["rows", "a.ts", ""],
            "Search for \u{201C}rows\u{201D}",
            "search",
            json!([{ "kind": "fields", "value": "{\n  \"pattern\": \"rows\"\n}" }]),
        ),
        (
            Kind::Fetch,
            ["https://a.b", "text", ""],
            "Fetch https://a.b",
            "fetch",
            json!([{ "kind": "fields", "value": "{\n  \"url\": \"https://a.b\"\n}" }]),
        ),
        (
            Kind::Command,
            [" ls ", "List", "a.ts"],
            "ls",
            "execute",
            json!([{ "kind": "command", "value": "ls" }]),
        ),
        (
            Kind::Other,
            ["Calendar", "{}", "Monday"],
            "Calendar",
            "other",
            json!([{ "kind": "fields", "value": "{}" }]),
        ),
    ] {
        let act = acts_of(filled(kind, &texts));
        assert_eq!(act["do"], "tool");
        assert_eq!(act["finish"], "completed");
        assert_eq!(act["tool"]["title"], title);
        assert_eq!(act["tool"]["kind"], tool);
        assert_eq!(act["tool"]["input"], input);
    }
}

#[test]
fn an_edit_that_fails_says_so_after_its_change() {
    let edit = Filled {
        asks: true,
        finish: Finish::Failed,
        ..filled(Kind::Edit, &["a.ts", "one", "two"])
    };
    let act = acts_of(edit);
    let diff = json!({ "kind": "diff", "value": { "path": "a.ts", "old": "one", "new": "two" } });
    assert_eq!(
        (&act["do"], &act["finish"]),
        (&json!("ask"), &json!("failed"))
    );
    assert_eq!(act["tool"]["title"], "Edit a.ts");
    assert_eq!(act["tool"]["path"], "a.ts");
    assert_eq!(act["tool"]["before"], json!([diff]));
    let since = json!({ "kind": "text", "value": "The file has changed since it was read." });
    assert_eq!(act["tool"]["after"], json!([diff, since]));

    let created = acts_of(filled(Kind::Create, &["b.ts", "new"]));
    assert_eq!(created["tool"]["title"], "Write b.ts");
    let value = &created["tool"]["after"][0]["value"];
    assert_eq!(
        (&value["old"], &value["new"]),
        (&Value::Null, &json!("new"))
    );
}

#[test]
fn questions_and_plans_leave_out_empty_lines() {
    let question = Filled {
        questions: vec![asked(" Which? ", "One\n\n  Two "), asked("When?", "Now")],
        ..filled(Kind::Question, &[])
    };
    let act = acts_of(question);
    let first = &act["questions"][0];
    assert_eq!(first["text"], "Which?");
    assert_eq!(
        (&first["header"], &first["multiple"]),
        (&json!("Width"), &json!(true))
    );
    let labels = [&first["choices"][0]["label"], &first["choices"][1]["label"]];
    assert_eq!(labels, ["One", "Two"]);
    assert_eq!(act["questions"].as_array().map(Vec::len), Some(2));

    let plan = Filled {
        steps: vec![
            step(" Read ", StepProgress::Completed),
            step(" ", StepProgress::Pending),
            step("Write", StepProgress::InProgress),
        ],
        ..filled(Kind::Plan, &[])
    };
    let steps = json!([
        { "text": "Read", "progress": "completed" },
        { "text": "Write", "progress": "inProgress" },
    ]);
    assert_eq!(acts_of(plan), json!({ "do": "plan", "steps": steps }));
}

#[test]
fn pages_carry_a_name_of_a_file_only_when_they_come_from_one() {
    let page = json!({ "do": "page", "title": "Times", "html": "<p>1</p>" });
    assert_eq!(acts_of(filled(Kind::Page, &["Times", "<p>1</p>"])), page);
    assert_eq!(
        acts_of(filled(Kind::PageFile, &["Times", "chart", "<p>1</p>"])),
        json!({ "do": "page", "title": "Times", "html": "<p>1</p>", "file": "chart" })
    );
    assert_eq!(
        acts_of(filled(Kind::ChangeSource, &["chart", "<p>2</p>"])),
        json!({ "do": "changeFile", "file": "chart", "html": "<p>2</p>" })
    );
}

#[test]
fn the_page_that_changes_its_source_has_other_colours() {
    let at = at_turn();
    let kinds = &at.room.desk.console_shown().kinds;
    let text = |kind: Kind, at: usize| {
        let form = kinds.iter().find(|form| form.kind == kind);
        form.expect("a form").fields[at].text.clone()
    };
    let (first, changed) = (text(Kind::PageFile, 2), text(Kind::ChangeSource, 1));
    assert_ne!(first, changed);
    assert_eq!(text(Kind::PageFile, 1), text(Kind::ChangeSource, 0));
    let blocked = text(Kind::BlockedPage, 1);
    assert!(blocked.contains("example.com") && blocked.contains("api.github.com"));
}

#[test]
fn what_is_missing_is_said_in_the_form() {
    let no_choice = Filled {
        questions: vec![asked("Which?", " \n")],
        ..filled(Kind::Question, &[])
    };
    let name = "Name the file with small letters, digits and dashes only.";
    for (form, problem) in [
        (filled(Kind::Think, &[" "]), "Write the thought first."),
        (
            filled(Kind::Read, &[" "]),
            "Fill in \u{201C}File\u{201D} first.",
        ),
        (
            filled(Kind::Search, &[""]),
            "Fill in \u{201C}Search for\u{201D} first.",
        ),
        (filled(Kind::Question, &[]), "Write the question first."),
        (no_choice, "Write at least one choice first."),
        (filled(Kind::Plan, &[]), "Write at least one step first."),
        (
            filled(Kind::Page, &["", "x"]),
            "Fill in \u{201C}Title\u{201D} first.",
        ),
        (
            filled(Kind::Page, &["Times", " "]),
            "Fill in \u{201C}Page\u{201D} first.",
        ),
        (filled(Kind::PageFile, &["Times", "../chart", "x"]), name),
        (filled(Kind::ChangeSource, &["Chart", "x"]), name),
    ] {
        let mut at = at_turn();
        assert_eq!(at.uses(form).as_deref(), Some(problem));
        assert!(at.acts().is_empty());
    }
}
