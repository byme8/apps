use std::path::PathBuf;

use gpui::TestAppContext;

use super::{Folder, Session, gain_filters, launch, project};
use crate::app::{Action, App, Dialog, Target};
use crate::flow::file::{parse, write};
use crate::flow::{Filter, Flow};

const FILE: &str = "shared.yaml";
const BROKEN: &str = "version: 1\nfilters:\n  - type: gain\n    gain_db: 99\n";

fn put(folder: &Folder, db: f64) {
    write(&folder.file(FILE), "Shared", &gain_filters(db)).unwrap();
}

fn on_disk(folder: &Folder) -> Vec<Filter> {
    let path = folder.file(FILE);
    let text = std::fs::read_to_string(&path).unwrap();
    parse(&text, &path).unwrap().filters
}

fn filters(app: &App, id: u64) -> Vec<Filter> {
    app.filters_of(app.project.track(id).unwrap()).to_vec()
}

fn change(session: &mut Session, id: u64, db: f64) {
    session.act(|app| app.edit_filters(id, crate::app::Undo::OwnStep, |f| *f = gain_filters(db)));
}

fn linked(name: &str, count: u64) -> Folder {
    project(name, count, |folder, project| {
        put(folder, -3.0);
        for track in &mut project.tracks {
            track.flow = Flow::file(PathBuf::from(FILE));
        }
    })
}

// TEST_POINT: saving changes as a new file keeps the sound and clears "Changed"; undo is about the track, never about the file (R7, R10).
#[gpui::test]
fn saving_as_a_new_file_links_the_track(cx: &mut TestAppContext) {
    let folder = linked("save-as", 1);
    let mut session = launch(cx, &folder);
    session.settle();
    change(&mut session, 1, -9.0);
    let new = folder.file("mine.yaml");
    session.act(|app| app.save_flow_as(1, &new));
    let flow = session.read(|app| app.project.tracks[0].flow.clone());
    assert_eq!(flow, Flow::file("mine.yaml".into()));
    assert_eq!(session.read(|app| filters(app, 1)), gain_filters(-9.0));
    let written = std::fs::read(&new).unwrap();
    session.apply(Action::Undo);
    let flow = session.read(|app| app.project.tracks[0].flow.clone());
    assert_eq!(flow.changes.unwrap().filters, gain_filters(-9.0));
    assert_eq!(std::fs::read(&new).unwrap(), written);
}

// TEST_POINT: "Apply to" reaches every track that follows the file, and never overwrites an outside edit without asking (R8).
#[gpui::test]
fn applying_updates_followers_and_asks_about_outside_edits(cx: &mut TestAppContext) {
    let folder = linked("apply", 3);
    let mut session = launch(cx, &folder);
    session.settle();
    change(&mut session, 3, -12.0);
    change(&mut session, 1, -9.0);
    session.apply(Action::ApplyFlow(1));
    assert!(session.read(|app| app.dialog.is_none()));
    assert_eq!(on_disk(&folder), gain_filters(-9.0));
    assert_eq!(session.read(|app| filters(app, 1)), gain_filters(-9.0));
    assert_eq!(session.read(|app| filters(app, 2)), gain_filters(-9.0));
    assert_eq!(session.read(|app| filters(app, 3)), gain_filters(-12.0));

    change(&mut session, 1, -1.0);
    put(&folder, -20.0);
    session.apply(Action::ApplyFlow(1));
    let asked = |app: &App| matches!(app.dialog, Some(Dialog::OverwriteFlow(1, _)));
    assert!(session.read(asked));
    assert_eq!(on_disk(&folder), gain_filters(-20.0));
    session.click("primary button \"Overwrite\"");
    assert_eq!(on_disk(&folder), gain_filters(-1.0));
    assert!(session.read(|app| app.project.tracks[0].flow.changes.is_none()));
}

// TEST_POINT: an LLM or editor changes the file while Record runs, and that has to be heard without any click (R11).
#[gpui::test]
fn an_outside_edit_is_loaded_by_itself(cx: &mut TestAppContext) {
    let folder = linked("reload", 2);
    let mut session = launch(cx, &folder);
    session.settle();
    change(&mut session, 2, -12.0);
    put(&folder, -7.5);
    session.wait("reload", |app| filters(app, 1) == gain_filters(-7.5));
    assert_eq!(session.read(|app| filters(app, 2)), gain_filters(-12.0));
}

fn problem(app: &App) -> Option<String> {
    app.flow_problem(&app.project.tracks[0])
}

fn refusal(session: &mut Session, target: Target) -> Option<String> {
    session.act(|app| app.plan_export(target).err())
}

// TEST_POINT: a half-saved or wrong edit must not change what is heard, and must never reach an export (R12, R13).
#[gpui::test]
fn a_broken_file_keeps_the_sound_and_refuses_export(cx: &mut TestAppContext) {
    let folder = linked("broken", 1);
    let mut session = launch(cx, &folder);
    session.settle();
    std::fs::write(folder.file(FILE), BROKEN).unwrap();
    session.wait("problem", |app| problem(app).is_some());
    assert_eq!(session.read(|app| filters(app, 1)), gain_filters(-3.0));
    session.act(|app| app.tab = crate::ui_filters::Tab::Filters);
    assert_eq!(session.named("flow problem").len(), 1);
    let refused = refusal(&mut session, Target::Track(1)).unwrap();
    for part in ["Take 1", FILE, "gain_db must be"] {
        assert!(refused.contains(part), "{refused}");
    }
    session.apply(Action::Export(Target::Track(1)));
    assert!(session.read(|app| app.dialog.is_none() && app.status == refused));

    put(&folder, -4.0);
    session.wait("repair", |app| problem(app).is_none());
    assert_eq!(session.read(|app| filters(app, 1)), gain_filters(-4.0));
    assert!(refusal(&mut session, Target::Track(1)).is_none());
}

// TEST_POINT: a project whose flow file is gone still opens and plays, and only the tracks that would be heard block an export (R13).
#[gpui::test]
fn a_file_missing_at_opening_plays_the_original(cx: &mut TestAppContext) {
    let folder = project("missing", 2, |_, project| {
        project.tracks[0].flow = Flow::file("gone.yaml".into());
    });
    let mut session = launch(cx, &folder);
    session.settle();
    session.act(|app| app.tab = crate::ui_filters::Tab::Filters);
    assert_eq!(session.named("flow problem").len(), 1);
    let (original, processing) = session.read(|app| {
        let shown = app.shown(&app.project.tracks[0]);
        (shown.failed.unwrap(), shown.processing.is_some())
    });
    assert!(
        original.starts_with("Plays its original sound"),
        "{original}"
    );
    assert!(!processing);
    let refused = refusal(&mut session, Target::Track(1)).unwrap();
    assert!(refused.contains("gone.yaml is missing"), "{refused}");
    assert!(refusal(&mut session, Target::Mix).is_some());
    session.apply(Action::Mute(1));
    assert!(refusal(&mut session, Target::Mix).is_none());
}

// TEST_POINT: importing a wrong file must leave the track and the list of known files as they were (R12).
#[gpui::test]
fn importing_an_invalid_file_changes_nothing(cx: &mut TestAppContext) {
    let folder = project("bad-import", 1, |folder, project| {
        std::fs::write(folder.file("bad.yaml"), BROKEN).unwrap();
        project.tracks[0].flow = super::gain(-6.0);
    });
    let mut session = launch(cx, &folder);
    session.settle();
    let before = session.read(|app| app.project.tracks[0].flow.clone());
    session.act(|app| app.import_flow(1, &folder.file("bad.yaml")));
    assert_eq!(
        session.read(|app| app.project.tracks[0].flow.clone()),
        before
    );
    assert!(session.read(|app| app.settings.flows.is_empty()));
    assert!(session.read(|app| app.status.contains("bad.yaml is not valid")));
    assert!(!session.read(App::can_undo));
}
