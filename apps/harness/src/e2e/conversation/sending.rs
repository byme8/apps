use std::time::Duration;

use gpui::{TestAppContext, point, px};

use crate::e2e::app::{App, SECONDARY, launch};
use crate::e2e::fixture::{Folder, ended, saved, text};
use crate::server::command::Command;
use crate::store::images;
use crate::thread::ThreadId;
use crate::thread::message::Message;
use crate::thread::transcript::Content;
use crate::ui::shell::Shell;

const LONGEST: Duration = Duration::from_secs(20);
const INTO_THE_TEXT: f32 = 40.0;
const BETWEEN_LINES: f32 = 6.0;

fn select_in_the_reply(app: &mut App) {
    let row = app.find("thread \"Thread 1, Fake agent\"");
    let left = row.expect("the sidebar").bounds.right() + px(INTO_THE_TEXT);
    let title = app.find("title \"Thread 1\"").expect("the title").bounds;
    let field = app.place("text field \"Message\" = \"half\"");
    let mut at = point(left, title.bottom());
    while !app.shown().contains("\"Cite\"") {
        at.y += px(BETWEEN_LINES);
        assert!(at.y < field.y, "no reply to select in\n{}", app.shown());
        app.click_at(at, 1);
        app.click_at(at, 2);
    }
}

#[gpui::test]
fn a_message_and_its_picture_are_in_the_database_before_the_agent_gets_them(
    cx: &mut TestAppContext,
) {
    // TEST_POINT: R3, what an agent was asked must survive a crash right after it
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);
    app.wake();
    let picture = image::RgbaImage::new(4, 4);
    let mut bytes = std::io::Cursor::new(Vec::new());
    picture
        .write_to(&mut bytes, image::ImageFormat::Png)
        .expect("an encoded picture");
    let file = images::keep(&folder.data(), ThreadId(1), bytes.get_ref()).expect("a picture");
    let shown = images::folder_in(&folder.data()).join(&file.0);
    let commands = app.hand.commands();
    let conversations = app.shell(|shell| shell.conversations());
    let work = folder.work();
    let at_the_agent = std::thread::spawn(move || {
        loop {
            let command = commands.recv_timeout(LONGEST).expect("a prompt");
            if let Command::Prompt { .. } = command {
                let reading = conversations.read(ThreadId(1), "fake", &work);
                let kept = reading.recv_timeout(LONGEST).expect("an answer");
                return (kept.expect("a conversation"), shown.exists());
            }
        }
    });

    let message = Message {
        text: "look".to_string(),
        images: vec![file.clone()],
        ..Message::default()
    };
    app.cx.update(|window, cx| {
        let shell = window.root::<Shell>().flatten().expect("Harness's window");
        let pane = shell.read(cx).pane_of(ThreadId(1)).cloned();
        let pane = pane.expect("an open thread");
        pane.update(cx, |pane, cx| assert!(pane.submit(message, cx)));
    });

    let (kept, has_picture) = at_the_agent.join().expect("the agent's side");
    let Some(Content::Text(sent)) = kept.entries.first().map(|entry| &entry.content) else {
        panic!("the message is not in the database");
    };
    assert_eq!(sent.text, "look");
    assert_eq!(sent.files, [file]);
    assert!(has_picture);
}

#[gpui::test]
fn text_that_comes_back_a_citation_and_focus_start_no_agent(cx: &mut TestAppContext) {
    // TEST_POINT: R2, only typing is a sign that a message will follow
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);
    app.starts_turn("go");
    app.update(1, text("Rows are measured before they are drawn."));
    app.update(1, ended("endTurn"));
    app.type_text("half");

    let mut app = app.restart(cx, &folder);
    assert_eq!(app.message(), "half");
    app.click("text field \"Message\" = \"half\"");

    select_in_the_reply(&mut app);
    app.press(&format!("{SECONDARY}-k"));
    app.press("enter");

    app.settle();
    let cited = app.cx.update(|window, cx| {
        let shell = window.root::<Shell>().flatten().expect("Harness's window");
        let pane = shell.read(cx).pane_of(ThreadId(1)).expect("an open thread");
        pane.read(cx).unsent(cx).citations.len()
    });
    assert_eq!(cited, 1, "{}", app.shown());
    assert!(app.told("create", "thread").is_empty());
    assert!(app.told("resume", "thread").is_empty());
}
