use serde_json::{Value, json};

use super::support::offer;
use crate::desk::tests::Room;
use crate::desk::tests::support::saved;
use crate::link::compose::message_box::BoxAct;
use crate::link::compose::options::{Role, Worth};
use crate::link::intent::Intent;
use crate::server::command::Command;
use crate::server::event::{ConfigOption, Event, OptionValue};
use crate::store::tests::support::Scratch;
use crate::thread::ThreadId;

fn choice(id: &str, name: &str, worth: &str, values: &[&str]) -> Value {
    let values = values.iter().map(|value| {
        let name = value.to_uppercase();
        json!({ "value": value, "name": name, "description": null })
    });
    json!({ "id": id, "name": name, "description": null, "value": worth,
        "groups": [{ "name": null, "values": values.collect::<Vec<_>>() }] })
}

fn offered() -> Vec<ConfigOption> {
    offer(json!([
        choice("model", "Model", "large", &["large", "small"]),
        choice("effort", "Effort", "high", &["low", "high"]),
        choice("mode", "Mode", "ask", &["ask", "plan"]),
        { "id": "fast", "name": "Fast", "description": null, "value": false, "groups": [] },
    ]))
}

fn pick(value: &str) -> BoxAct {
    let value = value.to_string();
    BoxAct::SetOption {
        option: "model".to_string(),
        worth: Worth::Choice { value },
    }
}

fn set(told: &[Command]) -> Vec<(u64, String, OptionValue)> {
    let set = told.iter().filter_map(|command| match command {
        Command::SetOption {
            thread,
            option,
            value,
        } => Some((thread.0, option.clone(), value.clone())),
        _ => None,
    });
    set.collect()
}

fn small(thread: u64) -> (u64, String, OptionValue) {
    let value = OptionValue::Choice("small".to_string());
    (thread, "model".to_string(), value)
}

fn model(room: &Room) -> String {
    room.talk().options().expect("options").model
}

fn awake(threads: u64) -> Room {
    let mut room = Room::with(threads, Some(1));
    room.does(Intent::Typed(room.typed_in(1, "x")));
    room.opens_reading(offered(), Vec::new());
    room.to_agents();
    room
}

#[test]
fn options_have_their_roles_a_summary_and_lines_of_the_tooltip() {
    let options = awake(1).talk().options().expect("options");
    assert_eq!(
        (&*options.model, options.effort.as_deref()),
        ("LARGE", Some("HIGH"))
    );
    let roles: Vec<Role> = options.own.iter().map(|option| option.role).collect();
    assert_eq!(roles, [Role::Model, Role::Effort, Role::Mode, Role::Fast]);
    assert_eq!(options.own[3].worth, Some(Worth::Switch { is_on: false }));
    assert_eq!(options.about[..2], ["Model: LARGE", "Effort: HIGH"]);
    assert_eq!((&*options.agent, options.blocked), ("fake", None));
}

#[test]
fn an_offer_shows_without_an_agent_and_a_pick_is_set_when_it_starts() {
    let mut room = awake(1).quits();
    assert_eq!(model(&room), "Default");
    let own = room.talk().options().expect("options").own;
    assert_eq!(own.len(), 4);
    room.acts(pick("small"));
    assert_eq!(model(&room), "SMALL");
    assert!(room.to_agents().is_empty());

    let mut room = room.quits();
    assert_eq!(model(&room), "SMALL");
    room.does(Intent::Typed(room.typed_in(1, "xy")));
    room.opens_reading(offered(), Vec::new());
    assert_eq!(set(&room.to_agents()), [small(1)]);
}

#[test]
fn the_options_stay_when_the_agent_ends() {
    let mut room = awake(1);
    room.has_ended(1);
    let options = room.talk().options().expect("options");
    assert_eq!(options.own.len(), 4);
}

#[test]
fn a_choice_goes_to_the_thread_it_was_made_for() {
    let mut room = awake(2);
    room.goes_to(2);
    room.does(Intent::Typed(room.typed_in(2, "x")));
    room.opens_reading(offered(), Vec::new());
    room.to_agents();
    let act = pick("small");
    room.does(Intent::Compose { thread: 1, act });
    assert_eq!(set(&room.to_agents()), [small(1)]);
    assert_eq!(model(&room), "LARGE");
    room.goes_to(1);
    assert_eq!(model(&room), "SMALL");
}

#[test]
fn a_refused_choice_goes_back() {
    let mut room = awake(1);
    room.acts(pick("small"));
    assert_eq!(set(&room.to_agents()), [small(1)]);
    assert_eq!(model(&room), "SMALL");
    room.desk.route(Event::OptionAnswered {
        thread: ThreadId(1),
        option: "model".to_string(),
        outcome: Err("no".to_string()),
    });
    room.pump();
    assert_eq!(model(&room), "LARGE");
}

fn two_agents(room: &mut Room) {
    let agent = |id: &str, name: &str| {
        json!({
            "id": id, "name": name, "colour": "#4f39f6",
            "installCommand": "", "signInCommand": "",
            "minVersion": "1.0.0", "steering": true, "images": true, "askingMode": "default",
            "modes": [], "state": { "kind": "ready", "path": "/fake", "version": "1.0.0" },
        })
    };
    let both = json!([agent("fake", "Fake agent"), agent("other", "Other agent")]);
    let both = serde_json::from_value(both).expect("two agents");
    room.desk.route(Event::Harnesses(both));
    room.pump();
}

#[test]
fn a_draft_shows_the_models_of_every_ready_agent() {
    let scratch = Scratch::new();
    let mut start = saved(&scratch, 1, Some(1));
    start.threads[0].harness = "other".to_string();
    let mut room = Room::keeping(scratch, start);
    two_agents(&mut room);
    room.does(Intent::Typed(room.typed_in(1, "x")));
    room.opens_reading(offered(), Vec::new());
    room.desk
        .store
        .change(|saved| saved.last_harness = Some("fake".to_string()));
    room.does(Intent::New { folder: None });

    let shows = |room: &Room| {
        let others = room.talk().options().map(|options| options.others);
        others.is_some_and(|others| others.iter().any(|other| !other.models.is_empty()))
    };
    while !shows(&room) {
        let note = room.notes.recv_timeout(super::LONGEST_WAIT);
        room.desk.take(note.expect("the kept offer"));
        room.desk.settle();
    }
    let options = room.talk().options().expect("options");
    assert_eq!(options.agent, "fake");
    let other = &options.others[0];
    assert_eq!((&*other.id, &*other.name), ("other", "Other agent"));
    let models = other.models[0].levels.iter().map(|level| &*level.value);
    assert_eq!(models.collect::<Vec<_>>(), ["large", "small"]);
    assert_eq!(options.about[0], "Fake agent");
}
