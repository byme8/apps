use serde_json::{Value, json};

use super::super::Room;
use super::super::fixture::failed;
use super::super::support::ended;
use crate::desk::timers::Purpose;
use crate::limits::{Limits, LimitsProblem, now};
use crate::link::intent::Intent;

const THREAD: u64 = 1;
const FIVE_MINUTES: u64 = 5 * 60 * 1000;

fn reading(used: u8, resets_at: u64) -> Limits {
    let windows = json!([{
        "id": "week", "kind": "weekly", "label": "Weekly", "used": used,
        "resetsAt": resets_at, "minutes": 10_080,
    }]);
    let limits = json!({ "kind": "windows", "windows": windows });
    serde_json::from_value(limits).expect("limits")
}

fn live(used: u8) -> Value {
    let window = json!({ "id": "week", "kind": "weekly", "label": "Weekly", "used": used });
    json!({ "event": "limits", "data": { "windows": [window] } })
}

fn tomorrow() -> u64 {
    now() + 24 * 60 * 60 * 1000
}

impl Room {
    fn in_a_turn() -> Self {
        let mut room = Self::new();
        room.offers_two();
        room.starts_turn("go");
        room.told_limits(Ok(reading(60, tomorrow())));
        room
    }

    fn tried_before(&mut self, ms: u64) {
        let known = self.desk.checks.known.get_mut("fake");
        known.expect("an agent").tried_before(ms);
    }

    fn week(&self) -> (u8, Option<u64>) {
        let reading = self.limits_of_fake().reading.expect("a reading");
        let window = &reading.windows.expect("windows")[0];
        (window.used, window.resets_at)
    }

    fn next_look(&mut self) {
        self.is_due(Purpose::Limits);
    }
}

#[test]
fn a_turn_that_ends_when_a_check_is_due_brings_one_also_when_it_failed_or_was_stopped() {
    let stopped = json!({ "event": "turnEnded", "data": { "reason": "cancelled" } });
    let ends = [
        ended(),
        stopped,
        failed("Overloaded.", false),
        failed("Gone.", true),
    ];
    for end in ends {
        let mut room = Room::in_a_turn();
        room.tried_before(FIVE_MINUTES);
        assert!(room.checked().is_empty());
        room.hears(THREAD, end.clone());
        assert_eq!(room.checked(), ["fake"], "{end}");
    }
}

#[test]
fn a_turn_that_ends_too_early_brings_its_check_when_it_is_due() {
    let mut room = Room::in_a_turn();
    room.tried_before(FIVE_MINUTES - 60_000);
    room.hears(THREAD, ended());
    room.next_look();
    assert!(room.checked().is_empty());
    room.tried_before(FIVE_MINUTES);
    room.next_look();
    assert_eq!(room.checked(), ["fake"]);
    room.told_limits(Ok(reading(70, tomorrow())));
    room.tried_before(2 * FIVE_MINUTES);
    room.next_look();
    assert!(room.checked().is_empty());
}

#[test]
fn turns_that_end_during_a_check_bring_one_later() {
    let mut room = Room::in_a_turn();
    room.tried_before(FIVE_MINUTES);
    room.hears(THREAD, ended());
    room.starts_turn("again");
    assert!(room.limits_of_fake().is_checking);
    room.hears(THREAD, ended());
    room.starts_turn("and again");
    room.hears(THREAD, ended());
    assert!(room.checked().is_empty());
    room.told_limits(Ok(reading(61, tomorrow())));
    assert!(room.checked().is_empty());
    room.tried_before(FIVE_MINUTES);
    room.next_look();
    assert_eq!(room.checked(), ["fake"]);
}

#[test]
fn a_turn_that_goes_on_and_a_failure_without_a_turn_bring_no_check() {
    let mut room = Room::in_a_turn();
    room.tried_before(FIVE_MINUTES);
    let goes_on =
        json!({ "event": "turnEnded", "data": { "reason": "endTurn", "continues": true } });
    room.hears(THREAD, goes_on);
    assert!(room.checked().is_empty());
    room.hears(THREAD, ended());
    assert_eq!(room.checked(), ["fake"]);
    room.told_limits(Ok(reading(61, tomorrow())));
    room.tried_before(FIVE_MINUTES);
    room.hears(THREAD, failed("Gone.", true));
    assert!(room.checked().is_empty());
}

#[test]
fn work_behind_a_turn_brings_a_check_when_it_ends() {
    let behind = |working: bool| json!({ "event": "background", "data": { "working": working } });
    let mut room = Room::in_a_turn();
    room.hears(THREAD, behind(true));
    room.hears(THREAD, ended());
    room.next_look();
    room.desk.check_limits(true);
    room.told_limits(Ok(reading(61, tomorrow())));
    room.checked();
    room.tried_before(FIVE_MINUTES);
    room.hears(THREAD, behind(false));
    assert_eq!(room.checked(), ["fake"]);
}

#[test]
fn a_turn_cut_off_by_a_lost_server_or_by_a_removal_is_owed_its_check() {
    let mut room = Room::in_a_turn();
    room.loses_the_server();
    assert!(!room.desk.timers.has(Purpose::Limits));
    room.gets_a_server();
    assert!(room.checked().is_empty());
    room.tried_before(FIVE_MINUTES);
    room.next_look();
    assert_eq!(room.checked(), ["fake"]);

    let mut room = Room::in_a_turn();
    room.tried_before(FIVE_MINUTES);
    let thread = crate::thread::ThreadId(THREAD);
    room.desk.remove(&[thread]);
    room.pump();
    assert_eq!(room.checked(), ["fake"]);
}

#[test]
fn a_reset_that_passes_brings_a_check_and_an_idle_app_none() {
    let mut room = Room::new();
    room.offers_two();
    room.told_limits(Ok(reading(60, tomorrow())));
    room.checked();
    room.tried_before(3 * FIVE_MINUTES);
    room.next_look();
    assert!(room.checked().is_empty());

    room.looks_at_limits(true);
    room.told_limits(Ok(reading(90, now() - 1_900)));
    room.checked();
    room.tried_before(FIVE_MINUTES);
    std::thread::sleep(std::time::Duration::from_millis(150));
    room.next_look();
    assert_eq!(room.checked(), ["fake"]);
    room.told_limits(Ok(reading(0, tomorrow())));
    assert_eq!(room.week().0, 0);
}

#[test]
fn a_reset_far_away_is_looked_at_each_minute_as_the_timer_stands_still_in_sleep() {
    let mut room = Room::new();
    room.offers_two();
    room.told_limits(Ok(reading(60, tomorrow())));
    let wait = room.desk.timers.wait_of(Purpose::Limits);
    let wait = wait.expect("a timer");
    assert!(wait <= std::time::Duration::from_secs(60), "{wait:?}");
}

#[test]
fn a_check_that_fails_after_a_turn_or_a_reset_is_made_up_for() {
    let mut room = Room::in_a_turn();
    room.tried_before(FIVE_MINUTES);
    room.hears(THREAD, ended());
    assert_eq!(room.checked(), ["fake"]);
    room.told_limits(Err(LimitsProblem::Failed));
    room.next_look();
    assert!(room.checked().is_empty());
    room.tried_before(FIVE_MINUTES);
    room.next_look();
    assert_eq!(room.checked(), ["fake"]);

    room.told_limits(Ok(reading(90, now() - 1_900)));
    std::thread::sleep(std::time::Duration::from_millis(150));
    room.tried_before(FIVE_MINUTES);
    room.next_look();
    assert_eq!(room.checked(), ["fake"]);
    room.told_limits(Err(LimitsProblem::Failed));
    room.tried_before(FIVE_MINUTES);
    room.next_look();
    assert_eq!(room.checked(), ["fake"]);
}

#[test]
fn a_live_update_changes_the_window_in_a_turn_and_in_a_thread_that_closes() {
    let mut room = Room::in_a_turn();
    let resets_at = room.week().1;
    room.hears(THREAD, live(64));
    assert_eq!(room.week(), (64, resets_at));

    let talk = room.desk.talks.values_mut().next().expect("a thread");
    talk.close();
    assert!(talk.thread.is_closing());
    room.hears(THREAD, live(65));
    assert_eq!(room.week().0, 65);
    room.hears(99, live(80));
    assert_eq!(room.week().0, 65);
}

#[test]
fn an_agent_that_was_not_signed_in_is_checked_when_a_thread_of_it_opens() {
    let mut room = Room::new();
    room.offers_two();
    room.does(Intent::Open { thread: THREAD });
    room.told_limits(Err(LimitsProblem::SignIn));
    room.checked();
    room.opens(THREAD);
    assert_eq!(room.checked(), ["fake"]);
    room.told_limits(Ok(reading(60, tomorrow())));
    assert_eq!(room.limits_of_fake().problem, None);

    let mut room = Room::new();
    room.offers_two();
    room.told_limits(Err(LimitsProblem::Failed));
    room.checked();
    room.opens(THREAD);
    assert!(room.checked().is_empty());
}
