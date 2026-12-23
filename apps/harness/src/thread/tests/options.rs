use super::support::{ID, idle, offered, opened, option, resuming};
use crate::server::event::{ConfigOption, Event, OptionValue};
use crate::thread::opening::Picked;
use crate::thread::state::State;
use crate::thread::{Outcome, Thread};

fn choice(value: &str) -> OptionValue {
    OptionValue::Choice(value.to_string())
}

fn shown(thread: &Thread, id: &str) -> OptionValue {
    let found = thread
        .options()
        .list()
        .iter()
        .find(|option| option.id == id);
    let value = &found.expect("the option is listed").value;
    value.clone().expect("the option has a value")
}

fn answered(thread: &mut Thread, id: &str, outcome: Result<Vec<ConfigOption>, String>) {
    thread.apply(Event::OptionAnswered {
        thread: ID,
        option: id.to_string(),
        outcome,
    });
}

fn reopened(picked: Picked) -> Thread {
    let mut thread = resuming(1);
    thread.wants(picked);
    thread
}

fn with_model(model: &str) -> Vec<ConfigOption> {
    vec![
        option("model", model, &["fast", "big"]),
        offered().remove(1),
    ]
}

#[test]
fn a_choice_shows_at_once_and_an_accepted_one_stays() {
    // TEST_POINT: stage 2, the options bar answers the click before the agent has answered
    let mut thread = idle();
    assert!(thread.set_option("model", &choice("big")));
    assert_eq!(shown(&thread, "model"), choice("big"));

    let outcomes = thread.apply(Event::OptionAnswered {
        thread: ID,
        option: "model".to_string(),
        outcome: Ok(with_model("big")),
    });

    assert!(
        outcomes
            .iter()
            .any(|outcome| matches!(outcome, Outcome::OptionPicked { .. }))
    );
    assert_eq!(shown(&thread, "model"), choice("big"));
    assert_eq!(thread.picked().get("model"), Some(&choice("big")));
    assert_eq!(thread.options().problem(), None);
}

#[test]
fn a_refused_choice_goes_back_with_its_message() {
    // TEST_POINT: the user is told why the option did not change, and the old value is shown again
    let mut thread = idle();
    assert!(thread.set_option("model", &choice("big")));

    answered(
        &mut thread,
        "model",
        Err("The model is not available.".to_string()),
    );

    assert_eq!(shown(&thread, "model"), choice("fast"));
    let problem = thread.options().problem().expect("a message");
    assert!(problem.contains("model"));
    assert!(problem.contains("The model is not available."));
    assert!(thread.picked().is_empty());
}

#[test]
fn choosing_the_shown_value_or_an_unknown_option_changes_nothing() {
    // TEST_POINT: a click on the current value must not send a command or mark the option picked
    let mut thread = idle();

    assert!(!thread.set_option("model", &choice("fast")));
    assert!(!thread.set_option("nothing", &choice("big")));
}

#[test]
fn a_reopened_thread_sets_every_option_again_that_was_picked_by_hand_bypass_included() {
    // TEST_POINT: D24, a reopened thread gets its options back, Bypass permissions included
    let mut picked = Picked::new();
    picked.insert("model".to_string(), choice("big"));
    picked.insert("mode".to_string(), choice("bypass"));

    let mut thread = reopened(picked);

    let mut asked = Vec::new();
    let mut outcomes = thread.apply(opened(ID, "session-1"));

    while let Some(Outcome::Restore { option, value }) = outcomes.pop() {
        assert_eq!(thread.state(), &State::Loading);
        let mut list = thread.options().agreed().to_vec();
        for each in &mut list {
            if each.id == option {
                each.value = Some(value.clone());
            }
        }
        asked.push((option.clone(), value));
        outcomes = thread.apply(Event::OptionAnswered {
            thread: ID,
            option,
            outcome: Ok(list),
        });
    }

    assert_eq!(asked.len(), 2);
    assert!(asked.contains(&("mode".to_string(), choice("bypass"))));
    assert!(asked.contains(&("model".to_string(), choice("big"))));
    assert_eq!(thread.state(), &State::Idle);
    assert_eq!(shown(&thread, "mode"), choice("bypass"));
}

#[test]
fn an_option_the_agent_no_longer_offers_is_not_set_again() {
    // TEST_POINT: D24, a value that is gone from the agent's list is skipped, not forced
    let mut picked = Picked::new();
    picked.insert("model".to_string(), choice("retired"));

    let mut thread = reopened(picked);
    let outcomes = thread.apply(opened(ID, "session-1"));

    assert!(
        !outcomes
            .iter()
            .any(|outcome| matches!(outcome, Outcome::Restore { .. }))
    );
    assert_eq!(thread.state(), &State::Idle);
}
