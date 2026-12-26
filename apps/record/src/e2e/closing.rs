use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::TestAppContext;

use super::{Session, gain, launch, project, take};
use crate::app::{Action, Target};
use crate::audio::decode_file;
use crate::encode::Format;

fn start_export(session: &mut Session, path: std::path::PathBuf) {
    session.act(move |app| {
        let plan = app.plan_export(Target::Track(1)).unwrap();
        app.start_export(plan, path, Format::Wav);
    });
}

// TEST_POINT: closing while an export runs must neither cut the file off nor hide that it failed (R17).
#[gpui::test]
fn closing_waits_for_the_export(cx: &mut TestAppContext) {
    let folder = project("closing", 1, |_, project| {
        project.tracks[0].flow = gain(-6.0);
    });
    let mut session = launch(cx, &folder);
    session.settle();
    start_export(&mut session, folder.file("no-such-folder").join("out.wav"));
    assert!(!session.cx.simulate_close());
    session.wait("failure", |app| app.status.contains("failed"));
    assert_eq!(session.cx.windows().len(), 1);
    assert!(session.read(|app| app.status.contains("out.wav")));

    let out = folder.file("out.wav");
    start_export(&mut session, out.clone());
    assert!(!session.cx.simulate_close());
    assert_eq!(session.cx.windows().len(), 1);
    session.wait_closed();
    assert_eq!(decode_file(&out).unwrap().frames(), take().frames());
}

// TEST_POINT: a file picked for the previous project must not be written into the one opened meanwhile (review finding 1).
#[gpui::test]
fn a_late_dialog_answer_does_nothing(cx: &mut TestAppContext) {
    let folder = project("late", 1, |_, _| {});
    let mut session = launch(cx, &folder);
    session.settle();
    let ran = Rc::new(Cell::new(0));
    for opens_another in [false, true] {
        let answer = session.cx.executor().timer(Duration::from_secs(1));
        let count = ran.clone();
        session.cx.update(|_, cx| {
            session.app.update(cx, |app, cx| {
                app.prompt(answer, cx, move |_, ()| count.set(count.get() + 1));
            });
        });
        if opens_another {
            session.apply(Action::New);
        }
        session.cx.executor().advance_clock(Duration::from_secs(2));
        session.cx.run_until_parked();
    }
    assert_eq!(ran.get(), 1);
    assert!(session.read(|app| app.status.contains("another project was opened")));
}
