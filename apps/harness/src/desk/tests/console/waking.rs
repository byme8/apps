use serde_json::json;

use super::{AtConsole, FAST};
use crate::link::beside::console::ConsoleAct;
use crate::link::threads::Mark;
use crate::server::command::Command;
use crate::server::event::{Event, Failure};
use crate::server::manual::Control;

fn played(commands: &[Command]) -> Option<(String, Option<u32>, bool)> {
    commands.iter().find_map(|command| match command {
        Command::Play {
            scenario,
            hold,
            opens_turn,
            ..
        } => Some((scenario.clone(), *hold, *opens_turn)),
        _ => None,
    })
}

#[test]
fn playing_opens_a_closed_thread_and_waits_until_it_is_open() {
    let mut at = AtConsole::new(1, Some(1));
    assert_eq!(at.shows().line, "No session is running.");
    at.room.to_agents();
    at.does(ConsoleAct::Play {
        thread: 1,
        scenario: "edit".to_string(),
        speed: FAST,
        hold: Some(2),
    });
    let commands = at.room.to_agents();
    assert!(matches!(commands[..], [Command::Create { .. }]));
    assert_eq!(at.shows().line, "Harness is opening this thread.");

    at.room.opens(1);
    let commands = at.room.to_agents();
    let edit = Some(("edit".to_string(), Some(2), true));
    assert_eq!(played(&commands), edit);
    let prompts = |command: &Command| matches!(command, Command::Prompt { .. });
    assert!(!commands.iter().any(prompts));
    assert_eq!(at.room.said_by(1), ["edit"]);
    assert_eq!(at.room.mark(1), Mark::Working);
    let lines = [
        "You played edit.",
        "A new session of Fake agent has started.",
    ];
    assert_eq!(at.lines(), lines);
}

#[test]
fn playing_in_a_turn_opens_no_second_one() {
    let mut at = AtConsole::live(&json!({ "inTurn": true }));
    at.plays("edit");
    let edit = Some(("edit".to_string(), None, false));
    assert_eq!(played(&at.room.to_agents()), edit);
}

#[test]
fn an_act_waits_for_the_thread_too() {
    let mut at = AtConsole::new(1, Some(1));
    at.says("Hello.");
    assert!(at.acts().is_empty());
    at.room.opens(1);
    assert_eq!(at.act(), json!({ "do": "say", "text": "Hello." }));
}

#[test]
fn an_act_that_waits_is_given_up_when_the_thread_does_not_open() {
    let mut at = AtConsole::new(1, Some(1));
    at.says("Hello.");
    let reason = Failure {
        message: "Ended".to_string(),
        stderr: String::new(),
    };
    at.room.desk.route(Event::Closed { reason });
    at.shows();
    assert!(at.acts().is_empty());
    assert!(at.lines().contains(&"The server has exited.".to_string()));
}

#[test]
fn the_buttons_of_a_pause_go_to_the_server() {
    let mut at = AtConsole::live(&json!({ "scenario": "edit", "paused": true, "inTurn": true }));
    at.does(ConsoleAct::Control {
        thread: 1,
        control: Control::TakeOver,
    });
    let commands = at.room.to_agents();
    let [Command::Playback { control, .. }] = commands[..] else {
        panic!("{commands:?}");
    };
    assert_eq!(control, Control::TakeOver);
}
