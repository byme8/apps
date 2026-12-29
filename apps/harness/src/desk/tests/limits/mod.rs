mod due;

use std::mem;

use serde_json::json;

use super::Room;
use super::settings::agent;
use crate::limits::{Limits, LimitsProblem};
use crate::link::intent::Intent;
use crate::link::limits::{AgentLimits, ServerNow};
use crate::server::command::Command;
use crate::server::connection::Connection;
use crate::server::event::{Event, Failure};
use crate::server::runtime::Survey;

impl Room {
    fn offers_two(&mut self) {
        let ready = json!({ "kind": "ready", "path": "/bin/fake", "version": "2.1.0" });
        let missing = json!({ "kind": "missing" });
        let agents = json!([agent("fake", &ready), agent("other", &missing)]);
        let agents = serde_json::from_value(agents).expect("agents");
        self.desk.route(Event::Harnesses(agents));
        self.pump();
    }

    fn looks_at_limits(&mut self, is_asked: bool) {
        self.does(Intent::CheckLimits { is_asked });
    }

    fn told_limits(&mut self, outcome: Result<Limits, LimitsProblem>) {
        let harness = "fake".to_string();
        self.desk.route(Event::Limits { harness, outcome });
        self.pump();
    }

    fn loses_the_server(&mut self) {
        let reason = Failure {
            message: "gone".to_string(),
            stderr: String::new(),
        };
        self.desk.route(Event::Closed { reason });
        self.pump();
    }

    fn refreshes_without_a_server(&mut self) {
        let (nowhere, _) = flume::unbounded();
        let inbox = mem::replace(&mut self.desk.inbox, nowhere);
        self.desk.check_limits(true);
        self.desk.inbox = inbox;
    }

    fn gets_a_server(&mut self) {
        let (connection, commands) = Connection::by_hand();
        self.desk.connection = Some(connection);
        self.commands = commands;
        self.offers_two();
    }

    fn checked(&self) -> Vec<String> {
        let commands = self.commands.try_iter();
        let checked = commands.filter_map(|command| match command {
            Command::Limits { harness } => Some(harness),
            _ => None,
        });
        checked.collect()
    }

    fn limits_of_fake(&self) -> AgentLimits {
        self.desk.limits_shown().agents[0].clone()
    }
}

#[test]
fn ready_agents_are_checked_when_they_are_told_and_not_again_before_it_is_due() {
    let mut room = Room::new();
    assert_eq!(room.desk.limits_shown().server, ServerNow::Starting);
    room.offers_two();
    assert_eq!(room.checked(), ["fake"]);
    assert_eq!(room.desk.limits_shown().agents.len(), 1);
    assert!(room.limits_of_fake().is_checking);

    room.looks_at_limits(true);
    assert!(room.checked().is_empty());
    room.told_limits(Ok(Limits::None));
    assert!(!room.limits_of_fake().is_checking);
    room.looks_at_limits(false);
    assert!(room.checked().is_empty());
    room.looks_at_limits(true);
    assert_eq!(room.checked(), ["fake"]);
}

#[test]
fn the_view_gets_the_colour_and_the_icon_that_an_agent_tells_of_itself() {
    let mut room = Room::new();
    let state = json!({ "kind": "ready", "path": "/bin/fake", "version": "2.1.0" });
    let mut marked = agent("fake", &state);
    marked["icon"] = json!({ "viewBox": "0 0 4 4", "path": "M0 0h4v4z" });
    let agents = serde_json::from_value(json!([marked, agent("other", &state)]));
    room.desk.route(Event::Harnesses(agents.expect("agents")));
    room.pump();
    let shown = serde_json::to_value(room.desk.limits_shown()).expect("limits");
    assert_eq!(shown["agents"][0]["colour"], "#4f39f6");
    assert_eq!(shown["agents"][0]["icon"], marked["icon"]);
    assert_eq!(shown["agents"][1]["icon"], json!(null));
}

#[test]
fn a_check_cut_off_by_a_lost_server_is_no_try_and_no_problem() {
    let mut room = Room::new();
    room.offers_two();
    room.loses_the_server();
    let shown = room.limits_of_fake();
    assert_eq!((shown.is_checking, shown.problem), (false, None));
    assert_eq!(room.desk.limits_shown().server, ServerNow::Stopped);
    room.gets_a_server();
    assert_eq!(room.checked(), ["fake"]);
}

#[test]
fn a_reading_outlives_the_server_and_opening_the_view_does_not_start_it() {
    let mut room = Room::new();
    room.offers_two();
    room.told_limits(Ok(Limits::None));
    room.loses_the_server();
    room.looks_at_limits(false);
    assert_eq!(room.desk.limits_shown().server, ServerNow::Stopped);
    assert!(room.limits_of_fake().reading.is_some());
    room.gets_a_server();
    assert!(room.checked().is_empty());
}

#[test]
fn a_refresh_without_a_server_starts_it_and_checks_agents_that_are_not_due() {
    let mut room = Room::new();
    room.offers_two();
    room.told_limits(Err(LimitsProblem::SignIn));
    assert_eq!(room.limits_of_fake().problem, Some(LimitsProblem::SignIn));
    room.loses_the_server();
    room.refreshes_without_a_server();
    assert_eq!(room.desk.limits_shown().server, ServerNow::Starting);
    room.gets_a_server();
    assert_eq!(room.checked(), ["fake"]);
}

#[test]
fn a_refresh_that_finds_no_runtime_is_forgotten() {
    let mut room = Room::new();
    room.offers_two();
    room.told_limits(Ok(Limits::None));
    room.loses_the_server();
    room.refreshes_without_a_server();
    room.desk.start_server(Survey::default());
    assert_eq!(room.desk.limits_shown().server, ServerNow::Stopped);
    room.gets_a_server();
    assert!(room.checked().is_empty());
}
