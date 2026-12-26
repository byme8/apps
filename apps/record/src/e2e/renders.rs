use std::path::Path;
use std::sync::Arc;

use gpui::TestAppContext;

use super::{Folder, Session, gain, gain_filters, launch, project, take, track};
use crate::app::{Action, App, Loaded, Target, Undo};
use crate::audio::{Pcm, decode_file};
use crate::encode::Format;
use crate::flow::{Flow, Kind, Link};
use crate::mix::track_audio;
use crate::project::{Modification, Project, Track};
use crate::ui_filters::Tab;

fn loaded(app: &App, id: u64) -> Arc<Loaded> {
    app.shown(app.project.track(id).unwrap()).loaded.unwrap()
}

fn export(session: &mut Session, id: u64, path: &Path) -> Pcm {
    let to = path.to_path_buf();
    session.act(move |app| {
        let plan = app.plan_export(Target::Track(id)).unwrap();
        app.start_export(plan, to, Format::Wav);
    });
    session.wait("export", |app| app.status.starts_with("Exported"));
    decode_file(path).unwrap()
}

fn assert_same(heard: &Pcm, wanted: &Pcm) {
    assert_eq!(heard.samples.len(), wanted.samples.len());
    let worst = heard.samples.iter().zip(&wanted.samples);
    let worst = worst.fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    assert!(worst < 3e-7, "{worst}");
}

// TEST_POINT: the export is what the user keeps: it must be the processed sound whatever the switch shows, and a Plain track must leave untouched (R4, R5, R1).
#[gpui::test]
fn export_writes_the_processed_sound(cx: &mut TestAppContext) {
    let folder = project("export", 2, |_, project| {
        project.tracks[0].mods.push(Modification::Cut {
            start: 1_000,
            end: 2_000,
        });
    });
    let mut session = launch(cx, &folder);
    session.settle();
    session.act(|app| app.project.tracks[0].flow = gain(-6.0));
    let first = folder.file("first.wav");
    let exported = export(&mut session, 1, &first);
    session.settle();
    let processed = session.read(|app| loaded(app, 1).pcm.clone());
    let cut = session.read(|app| track_audio(&app.project.tracks[0], &processed));
    assert_same(&exported, &cut);
    assert!(exported.samples[99] < take().samples[99] * 0.6);

    session.apply(Action::ToggleOriginal(1));
    assert_same(&export(&mut session, 1, &folder.file("second.wav")), &cut);
    let again = std::fs::read(folder.file("second.wav")).unwrap();
    assert_eq!(std::fs::read(&first).unwrap(), again);

    assert_same(&export(&mut session, 2, &folder.file("plain.wav")), &take());
}

// TEST_POINT: a project keeps the Voice it was made with, and the offered update must be one the user can take back (R16, review finding 5).
#[gpui::test]
fn updating_to_the_new_voice_is_one_undo_step(cx: &mut TestAppContext) {
    let folder = project("update-voice", 1, |_, project| {
        let old = gain_filters(-3.0);
        let mut flow = gain(-3.0);
        flow.set_filters(gain_filters(-9.0), &old);
        project.tracks[0].flow = flow;
    });
    let mut session = launch(cx, &folder);
    session.settle();
    session.act(|app| app.tab = Tab::Filters);
    let before = session.read(|app| app.project.tracks[0].flow.clone());
    session.click("button \"Update to the new Voice\"");
    let after = session.read(|app| app.project.tracks[0].flow.clone());
    assert_eq!(after, Flow::voice());
    assert!(
        session
            .named("button \"Update to the new Voice\"")
            .is_empty()
    );
    session.apply(Action::Undo);
    assert_eq!(
        session.read(|app| app.project.tracks[0].flow.clone()),
        before
    );
    assert!(!session.read(App::can_undo));
}

fn model(app: &App, folder: &Folder, source: &str) -> Vec<Arc<Pcm>> {
    let path = app.project.resolve(Path::new(source));
    assert!(path.starts_with(folder.path()));
    let models = app.renders.models.iter();
    let of_source = models.filter(|m| m.key.source == path);
    of_source.map(|m| m.pcm.clone()).collect()
}

// TEST_POINT: the noise model is the slow step and its result is as large as the recording, so it is kept while useful and no longer (review finding 6).
#[gpui::test]
fn noise_results_are_reused_and_dropped_with_their_source(cx: &mut TestAppContext) {
    let folder = project("models", 1, |folder, project| {
        folder.wav("other.wav", &take());
        project.add_track(track("Other", "other.wav"), None);
        let denoise = Kind::Denoise {
            max_reduction_db: 12.0,
        };
        for track in &mut project.tracks {
            track.flow = Flow::voice();
            track.flow.link = Link::Voice {
                filters: vec![denoise.clone().into()],
            };
        }
    });
    let mut session = launch(cx, &folder);
    session.settle();
    let first = session.read(|app| model(app, &folder, "take.wav"));
    assert_eq!(first.len(), 1);
    session.act(|app| app.switch_filter(1, 0));
    session.settle();
    session.act(|app| app.switch_filter(1, 0));
    session.settle();
    let again = session.read(|app| model(app, &folder, "take.wav"));
    assert_eq!(again.len(), 1);
    assert!(Arc::ptr_eq(&first[0], &again[0]));

    session.apply(Action::RemoveTrack(1));
    session.settle();
    assert!(session.read(|app| model(app, &folder, "take.wav").is_empty()));
    assert_eq!(
        session.read(|app| model(app, &folder, "other.wav").len()),
        1
    );
}

fn set_gain(session: &mut Session, db: f64) {
    session.act(move |app| {
        app.edit_kind(1, 0, Undo::OwnStep, |kind| {
            *kind = Kind::Gain { gain_db: db }
        });
    });
}

// TEST_POINT: while a new render is on its way the lane must not go empty or jump back, and with nothing rendered yet it shows the original (R14).
#[gpui::test]
fn a_pending_render_keeps_the_previous_sound(cx: &mut TestAppContext) {
    let folder = project("pending", 1, |_, _| {});
    let mut session = launch(cx, &folder);
    session.settle();
    let source = session.read(|app| loaded(app, 1));
    session.act(|app| app.project.tracks[0].flow = gain(-6.0));
    let waiting = |app: &App| {
        let shown = app.shown(&app.project.tracks[0]);
        (shown.processing.is_some(), shown.original)
    };
    assert_eq!(session.read(waiting), (true, true));
    assert!(Arc::ptr_eq(&session.read(|app| loaded(app, 1)), &source));

    session.settle();
    let previous = session.read(|app| loaded(app, 1));
    assert!(!Arc::ptr_eq(&previous, &source));
    set_gain(&mut session, -12.0);
    assert_eq!(session.read(waiting), (true, false));
    assert!(Arc::ptr_eq(&session.read(|app| loaded(app, 1)), &previous));
    session.settle();
    assert!(!Arc::ptr_eq(&session.read(|app| loaded(app, 1)), &previous));
}

// TEST_POINT: a filter run that fails must say so and never export something else in its place (R15).
#[gpui::test]
fn a_failed_render_plays_the_original_until_the_flow_changes(cx: &mut TestAppContext) {
    let folder = Folder::new("failed");
    let huge = Pcm {
        samples: vec![1e38; 8_000],
        ..Pcm::new(8_000, 1)
    };
    folder.wav("huge.wav", &huge);
    let mut project = Project::new();
    project.dir = Some(folder.path().to_path_buf());
    let mut track: Track = track("Huge", "huge.wav");
    track.flow = gain(40.0);
    project.add_track(track, None);
    project.save().unwrap();
    let mut session = launch(cx, &folder);
    session.settle();
    let (failed, original) = session.read(|app| {
        let shown = app.shown(&app.project.tracks[0]);
        (shown.failed.unwrap(), shown.original)
    });
    assert_eq!(failed, "Plays its original sound: the result is not finite");
    assert!(original);
    let refused = session.act(|app| app.plan_export(Target::Track(1)).err());
    assert_eq!(
        refused.unwrap(),
        "Huge cannot be exported: the result is not finite"
    );

    set_gain(&mut session, -40.0);
    session.settle();
    let (failed, original) = session.read(|app| {
        let shown = app.shown(&app.project.tracks[0]);
        (shown.failed, shown.original)
    });
    assert_eq!((failed, original), (None, false));
}
