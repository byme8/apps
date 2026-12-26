use std::path::PathBuf;

use gpui::{Modifiers, MouseButton, TestAppContext, point, px};

use super::{Session, gain, launch, project};
use crate::app::{Action, App};
use crate::flow::file::write;
use crate::flow::{Filter, Flow, Kind, voice};
use crate::project::{Project, Track};
use crate::ui_filters::Tab;

// TEST_POINT: a project is the only home of a track's changes and links, so saving and opening must lose neither, and an older Record must not rewrite a newer project (D16).
#[gpui::test]
fn flows_survive_saving_and_newer_projects_are_refused(cx: &mut TestAppContext) {
    let folder = project("saving", 3, |folder, project| {
        write(
            &folder.file("mine.yaml"),
            "Mine",
            &[Kind::Gain { gain_db: -3.0 }.into()],
        )
        .unwrap();
        project.tracks[0].flow = gain(-6.0);
        let base = voice();
        project.tracks[1].flow = Flow::voice();
        project.tracks[1]
            .flow
            .set_filters(base[..2].to_vec(), &base);
        project.tracks[2].flow = Flow::file(PathBuf::from("mine.yaml"));
    });
    let mut session = launch(cx, &folder);
    session.settle();
    let flows = |p: &Project| p.tracks.iter().map(|t| t.flow.clone()).collect::<Vec<_>>();
    let before = session.read(|app| flows(&app.project));
    session.act(|app| app.dirty = true);
    session.apply(Action::Save);
    assert!(!session.read(|app| app.dirty));
    let saved = Project::load(folder.path()).unwrap();
    assert_eq!(flows(&saved), before);
    let text = std::fs::read_to_string(folder.file("project.json")).unwrap();
    assert!(text.contains("\"version\": 3"));
    session.act(|app| app.open_dir(folder.path()));
    assert_eq!(session.read(|app| flows(&app.project)), before);

    let old = super::Folder::new("plain-project");
    old.wav("take.wav", &super::take());
    let track = Track::new("Old".into(), "R".into(), "take.wav".into(), 8_000, 8_000);
    let json = serde_json::json!({
        "version": 2, "name": "Old", "groups": ["R"], "next_id": 2, "tracks": [track],
    });
    std::fs::write(old.file("project.json"), json.to_string()).unwrap();
    session.act(|app| app.open_dir(old.path()));
    assert!(session.read(|app| app.project.tracks[0].flow.is_plain()));

    let newer = super::Folder::new("newer-project");
    std::fs::write(newer.file("project.json"), r#"{"version": 4}"#).unwrap();
    session.act(|app| app.open_dir(newer.path()));
    assert!(session.read(|app| app.status.contains("newer Record")));
    assert!(session.read(|app| app.project.name == "Old"));
}

fn filters(app: &App, id: u64) -> Vec<Filter> {
    app.filters_of(app.project.track(id).unwrap()).to_vec()
}

fn cards(session: &mut Session) {
    session.act(|app| app.tab = Tab::Filters);
    session.settle();
}

// TEST_POINT: a card edit belongs to one track, shows that it is changed, and can be taken back (R6, R9).
#[gpui::test]
fn a_card_edit_stays_on_its_track_until_reset(cx: &mut TestAppContext) {
    let folder = project("card-edit", 2, |_, project| {
        for track in &mut project.tracks {
            track.flow = Flow::voice();
        }
    });
    let mut session = launch(cx, &folder);
    cards(&mut session);
    assert!(session.named("button \"Reset\"").is_empty());
    session.click("filter switch \"High-pass\"");
    assert!(!session.read(|app| filters(app, 1)[0].enabled));
    assert_eq!(session.read(|app| filters(app, 2)), voice());
    assert_eq!(session.named("button \"Reset\"").len(), 1);
    session.click("button \"Reset\"");
    assert_eq!(session.read(|app| filters(app, 1)), voice());
    assert!(session.named("button \"Reset\"").is_empty());
}

fn three_filters() -> Flow {
    let voice = voice();
    let mut flow = gain(0.0);
    let filters = vec![
        voice[0].clone(),
        voice[4].clone(),
        Kind::Gain { gain_db: -3.0 }.into(),
    ];
    flow.link = crate::flow::Link::Voice { filters };
    flow
}

fn one_step(session: &mut Session, what: &str, edit: impl FnOnce(&mut Session)) {
    let before = session.read(|app| filters(app, 1));
    let could_undo = session.read(App::can_undo);
    assert!(!could_undo, "{what}");
    edit(session);
    assert_ne!(session.read(|app| filters(app, 1)), before, "{what}");
    session.apply(Action::Undo);
    assert_eq!(session.read(|app| filters(app, 1)), before, "{what}");
    assert!(!session.read(App::can_undo), "{what} took more than a step");
}

// TEST_POINT: every card action is one undo step, and a scrub over many values is one too (R10).
#[gpui::test]
fn each_card_action_is_one_undo_step(cx: &mut TestAppContext) {
    let folder = project("undo-steps", 1, |_, project| {
        project.tracks[0].flow = three_filters();
    });
    let mut session = launch(cx, &folder);
    cards(&mut session);
    one_step(&mut session, "switch off", |s| {
        s.click("filter switch \"High-pass\"");
    });
    one_step(&mut session, "add", |s| {
        s.act(|app| app.add_filter(1, Kind::Gain { gain_db: 1.0 }));
    });
    one_step(&mut session, "move", |s| {
        s.act(|app| app.move_filter(1, 0, 1));
    });
    one_step(&mut session, "remove", |s| {
        s.act(|app| app.remove_filter(1, 2));
    });
    one_step(&mut session, "add a band", |s| {
        s.click("filter \"EQ\"");
        s.click("button \"Add band\"");
    });

    session.act(|app| app.ui.cards.close());
    session.click("filter \"High-pass\"");
    one_step(&mut session, "drag", |s| {
        let start = s.named("field \"Frequency\"")[0].center();
        let none = Modifiers::none();
        s.cx.simulate_mouse_down(start, MouseButton::Left, none);
        for step in 1..=4 {
            s.frame();
            let at = point(start.x + px(10.0 * step as f32), start.y);
            s.cx.simulate_mouse_move(at, Some(MouseButton::Left), none);
        }
        s.cx.simulate_mouse_up(start, MouseButton::Left, none);
        s.cx.run_until_parked();
    });

    session.act(|app| app.switch_filter(1, 0));
    let changed = session.read(|app| filters(app, 1));
    session.click("button \"Reset\"");
    assert_ne!(session.read(|app| filters(app, 1)), changed);
    session.apply(Action::Undo);
    assert_eq!(session.read(|app| filters(app, 1)), changed);
    session.apply(Action::Undo);
    assert!(!session.read(App::can_undo));
}

// TEST_POINT: looking at a value that the card rounds must not turn the track into "Changed" (review finding 2).
#[gpui::test]
fn leaving_a_rounded_field_untouched_changes_nothing(cx: &mut TestAppContext) {
    let folder = project("rounded", 1, |folder, project| {
        let text = "version: 1\nfilters:\n  - type: eq\n    bands:\n      - { shape: peak, frequency_hz: 250, q: 0.707 }\n";
        std::fs::write(folder.file("fine.yaml"), text).unwrap();
        project.tracks[0].flow = Flow::file(PathBuf::from("fine.yaml"));
    });
    let mut session = launch(cx, &folder);
    cards(&mut session);
    session.click("filter \"EQ\"");
    session.click("field \"Band 1 Q\"");
    session.press("enter");
    let changed = |app: &App| app.project.tracks[0].flow.changes.is_some();
    assert!(!session.read(changed));
    assert!(!session.read(App::can_undo));

    session.click("field \"Band 1 Q\"");
    session.cx.simulate_input("2");
    session.press("enter");
    let q = session.read(|app| match &filters(app, 1)[0].kind {
        Kind::Eq { bands } => bands[0].q,
        _ => unreachable!(),
    });
    assert_eq!(q, 2.0);
    assert!(session.read(changed));
}
