use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use disk_cleanup::app::DiskApp;
use disk_cleanup::ops::{FileOps, format_size};
use disk_cleanup::scanner::ScanNode;
use disk_cleanup::tree::Tree;
use eframe::egui::accesskit::{Role, Toggled};
use eframe::egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

const KB: u64 = 1024;
const MB: u64 = 1024 * KB;
const LOG_FILES: usize = 60;
const WINDOW: [f32; 2] = [1000.0, 600.0];
const PAGE_ROWS: usize = 18;
const WAIT_STEPS: usize = 5000;

type App = Harness<'static, DiskApp>;

#[derive(Default)]
struct FakeOps {
    deleted: Mutex<Vec<(PathBuf, bool)>>,
    opened: Mutex<Vec<PathBuf>>,
    revealed: Mutex<Vec<PathBuf>>,
    delete_gate: Mutex<Option<Receiver<()>>>,
    failing: Vec<PathBuf>,
}

impl FakeOps {
    fn failing(paths: &[PathBuf]) -> Arc<Self> {
        Arc::new(Self {
            failing: paths.to_vec(),
            ..Self::default()
        })
    }

    fn gated() -> (Arc<Self>, Sender<()>) {
        let (permit, gate) = mpsc::channel();
        let ops = Self {
            delete_gate: Mutex::new(Some(gate)),
            ..Self::default()
        };
        (Arc::new(ops), permit)
    }

    fn deleted(&self) -> Vec<(PathBuf, bool)> {
        self.deleted.lock().unwrap().clone()
    }
}

impl FileOps for FakeOps {
    fn delete(&self, path: &Path, permanent: bool) -> Result<(), String> {
        self.deleted
            .lock()
            .unwrap()
            .push((path.to_owned(), permanent));
        if let Some(gate) = &*self.delete_gate.lock().unwrap() {
            let _ = gate.recv();
        }
        if self.failing.iter().any(|p| p == path) {
            return Err("access denied".into());
        }
        Ok(())
    }

    fn open(&self, path: &Path) {
        self.opened.lock().unwrap().push(path.to_owned());
    }

    fn reveal(&self, path: &Path) {
        self.revealed.lock().unwrap().push(path.to_owned());
    }
}

fn file(name: &str, size: u64) -> ScanNode {
    ScanNode {
        name: name.into(),
        is_dir: false,
        size,
        files: 1,
        dirs: 0,
        modified: None,
        error: false,
        children: vec![],
    }
}

fn dir(name: &str, children: Vec<ScanNode>) -> ScanNode {
    let mut node = ScanNode {
        is_dir: true,
        children,
        ..file(name, 0)
    };
    node.recompute_totals();
    node
}

fn aged(mut node: ScanNode, day: u64) -> ScanNode {
    node.modified = Some(SystemTime::UNIX_EPOCH + Duration::from_secs(day * 86_400));
    node
}

fn fixture() -> Tree {
    let logs = (0..LOG_FILES)
        .map(|i| file(&format!("log-{i:02}.txt"), (LOG_FILES - i) as u64 * KB))
        .collect();
    let media = vec![
        file("video.mp4", 4 * MB),
        dir("raw", vec![file("clip.mov", 2 * MB)]),
        file("photo.jpg", MB),
    ];
    let root = dir(
        "Fixture",
        vec![
            aged(dir("media", media), 2),
            aged(file("cache.bin", 3 * MB), 1),
            aged(dir("logs", logs), 4),
            aged(file("archive.zip", 500 * KB), 3),
            aged(file("notes.txt", 2 * KB), 5),
        ],
    );
    Tree::from_scan(PathBuf::from("Fixture"), root)
}

fn in_fixture(name: &str) -> PathBuf {
    Path::new("Fixture").join(name)
}

fn launch(ops: Arc<FakeOps>) -> App {
    Harness::builder()
        .with_size(WINDOW)
        .build_eframe(move |cc| DiskApp::with_tree(cc, fixture(), ops))
}

fn press(app: &mut App, key: Key) {
    app.key_press(key);
    app.run();
}

fn press_command(app: &mut App, key: Key) {
    app.key_press_modifiers(Modifiers::COMMAND, key);
    app.run();
}

fn step_until(app: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    for _ in 0..WAIT_STEPS {
        app.step();
        if done(app) {
            return;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("timed out waiting for {what}");
}

struct Row {
    name: String,
    selected: bool,
    marked: bool,
}

fn columns(app: &App) -> Vec<Vec<Row>> {
    let mut rows: Vec<(i32, f32, Row)> = app
        .query_all_by_role(Role::ListBoxOption)
        .map(|row| {
            let rect = row.rect();
            let node = row.accesskit_node();
            let row = Row {
                name: node.label().unwrap_or_default(),
                selected: node.is_selected() == Some(true),
                marked: node.toggled() == Some(Toggled::True),
            };
            (rect.left().round() as i32, rect.top(), row)
        })
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut columns: Vec<(i32, Vec<Row>)> = Vec::new();
    for (left, _, row) in rows {
        match columns.last_mut() {
            Some((at, column)) if *at == left => column.push(row),
            _ => columns.push((left, vec![row])),
        }
    }
    columns.into_iter().map(|(_, column)| column).collect()
}

fn names(app: &App, column: usize) -> Vec<String> {
    let column = columns(app).swap_remove(column);
    column.into_iter().map(|row| row.name).collect()
}

fn selection(app: &App) -> Vec<Option<String>> {
    let selected = |column: Vec<Row>| column.into_iter().find(|row| row.selected);
    columns(app)
        .into_iter()
        .map(|column| selected(column).map(|row| row.name))
        .collect()
}

fn marked(app: &App) -> Vec<String> {
    let rows = columns(app).into_iter().flatten();
    rows.filter(|row| row.marked).map(|row| row.name).collect()
}

fn picked(names: &[&str]) -> Vec<Option<String>> {
    let name = |name: &&str| (!name.is_empty()).then(|| name.to_string());
    names.iter().map(name).collect()
}

fn has_label(app: &App, label: &str) -> bool {
    app.query_all_by_label(label).next().is_some()
}

fn header(app: &App, label: &str) -> bool {
    app.query_by_role_and_label(Role::Button, label).is_some()
}

fn assert_on_screen(app: &App, row: &str) {
    let rect = app.get_by_role_and_label(Role::ListBoxOption, row).rect();
    assert!(
        rect.top() >= 0.0 && rect.bottom() <= WINDOW[1],
        "{row} is outside the window at {rect:?}"
    );
}

// TEST_POINT: the column browser is the whole app; if Right/Left stop opening and closing columns nothing else is reachable by keyboard.
#[test]
fn arrows_enter_a_folder_and_come_back() {
    let mut app = launch(Arc::default());
    assert_eq!(
        names(&app, 0),
        ["media", "cache.bin", "logs", "archive.zip", "notes.txt"]
    );
    assert_eq!(selection(&app), picked(&[""]));

    press(&mut app, Key::ArrowDown);
    assert_eq!(selection(&app), picked(&["media", ""]));
    assert_eq!(names(&app, 1), ["video.mp4", "raw", "photo.jpg"]);

    press(&mut app, Key::ArrowRight);
    assert_eq!(selection(&app), picked(&["media", "video.mp4"]));

    press(&mut app, Key::ArrowDown);
    assert_eq!(selection(&app), picked(&["media", "raw", ""]));
    assert_eq!(names(&app, 2), ["clip.mov"]);

    press(&mut app, Key::ArrowLeft);
    assert_eq!(selection(&app), picked(&["media", ""]));

    press(&mut app, Key::ArrowDown);
    assert_eq!(selection(&app), picked(&["cache.bin"]));
}

// TEST_POINT: a page is measured from the live viewport, so this pins "one visible page" at a known window size and proves the cursor is scrolled into view; Ctrl+Page is the only way to the ends on keyboards without Home/End.
#[test]
fn page_keys_move_a_page_and_command_page_keys_jump_to_the_ends() {
    let mut app = launch(Arc::default());
    for key in [Key::ArrowDown, Key::ArrowDown, Key::ArrowDown] {
        press(&mut app, key);
    }
    press(&mut app, Key::ArrowRight);
    assert_eq!(selection(&app), picked(&["logs", "log-00.txt"]));

    let log = |index: usize| format!("log-{index:02}.txt");
    let cursor = |app: &App| selection(app).pop().flatten().unwrap();

    press(&mut app, Key::PageDown);
    assert_eq!(cursor(&app), log(PAGE_ROWS));
    assert_on_screen(&app, &log(PAGE_ROWS));

    press(&mut app, Key::PageDown);
    assert_eq!(cursor(&app), log(2 * PAGE_ROWS));
    assert_on_screen(&app, &log(2 * PAGE_ROWS));

    press(&mut app, Key::PageUp);
    assert_eq!(cursor(&app), log(PAGE_ROWS));
    assert_on_screen(&app, &log(PAGE_ROWS));

    press_command(&mut app, Key::PageDown);
    assert_eq!(cursor(&app), log(LOG_FILES - 1));
    assert_on_screen(&app, &log(LOG_FILES - 1));

    press(&mut app, Key::PageDown);
    assert_eq!(cursor(&app), log(LOG_FILES - 1));

    press_command(&mut app, Key::PageUp);
    assert_eq!(cursor(&app), log(0));
    assert_on_screen(&app, &log(0));

    press(&mut app, Key::PageUp);
    assert_eq!(cursor(&app), log(0));
}

// TEST_POINT: the header is painted by hand, so only a click through its AccessKit node proves it is still a working, named control.
#[test]
fn header_click_cycles_the_sort() {
    let mut app = launch(Arc::default());
    let click_header = |app: &mut App, label: &str| {
        app.get_by_role_and_label(Role::Button, label).click();
        app.run();
    };

    click_header(&mut app, "Fixture, sorted by size, largest first");
    assert_eq!(
        names(&app, 0),
        ["archive.zip", "cache.bin", "logs", "media", "notes.txt"]
    );

    click_header(&mut app, "Fixture, sorted by name, A to Z");
    assert_eq!(
        names(&app, 0),
        ["notes.txt", "logs", "archive.zip", "media", "cache.bin"]
    );

    click_header(&mut app, "Fixture, sorted by date modified, newest first");
    assert_eq!(
        names(&app, 0),
        ["media", "cache.bin", "logs", "archive.zip", "notes.txt"]
    );
    assert!(header(&app, "Fixture, sorted by size, largest first"));
}

// TEST_POINT: Ctrl+S must re-sort only the column that holds the cursor and keep the cursor on the same item.
#[test]
fn command_s_cycles_the_sort_of_the_focused_column() {
    let mut app = launch(Arc::default());
    press(&mut app, Key::ArrowDown);
    press(&mut app, Key::ArrowRight);
    let root_order = names(&app, 0);

    press_command(&mut app, Key::S);
    assert!(header(&app, "media, sorted by name, A to Z"));
    assert_eq!(names(&app, 1), ["photo.jpg", "raw", "video.mp4"]);
    assert_eq!(selection(&app), picked(&["media", "video.mp4"]));
    assert_eq!(names(&app, 0), root_order);
    assert!(header(&app, "Fixture, sorted by size, largest first"));

    press_command(&mut app, Key::S);
    assert!(header(&app, "media, sorted by date modified, newest first"));

    press_command(&mut app, Key::S);
    assert!(header(&app, "media, sorted by size, largest first"));
    assert_eq!(names(&app, 1), ["video.mp4", "raw", "photo.jpg"]);
}

// TEST_POINT: marking is the app's core gesture; the row state and the inspector's batch button must agree.
#[test]
fn space_marks_and_unmarks_the_row() {
    let mut app = launch(Arc::default());
    press(&mut app, Key::ArrowDown);
    press(&mut app, Key::ArrowDown);
    assert!(marked(&app).is_empty());

    press(&mut app, Key::Space);
    assert_eq!(marked(&app), ["cache.bin"]);
    assert!(has_label(&app, "Move 1 item to Recycle Bin…"));

    press(&mut app, Key::Space);
    assert!(marked(&app).is_empty());
    assert!(!has_label(&app, "Move 1 item to Recycle Bin…"));
}

// TEST_POINT: the only destructive path; it must delete exactly the confirmed item, only after confirmation, and report progress and the freed size.
#[test]
fn delete_confirms_then_reports_progress_and_freed_size() {
    let (ops, permit) = FakeOps::gated();
    let mut app = launch(ops.clone());
    press(&mut app, Key::ArrowDown);
    press(&mut app, Key::ArrowDown);

    press(&mut app, Key::Delete);
    assert!(has_label(&app, "Move 1 item to the Recycle Bin?"));
    assert!(has_label(&app, "This frees about 3.00 MB."));
    assert!(ops.deleted().is_empty());

    app.get_by_role_and_label(Role::Button, "Move to Recycle Bin")
        .click();
    step_until(&mut app, "the delete call", |_| !ops.deleted().is_empty());
    app.step();
    assert_eq!(ops.deleted(), [(in_fixture("cache.bin"), false)]);
    assert!(has_label(&app, "Deleted 0 B of 3.00 MB · 0 of 1 item"));
    assert!(!has_label(&app, "Freed 3.00 MB"));
    assert!(names(&app, 0).contains(&"cache.bin".to_owned()));

    permit.send(()).unwrap();
    step_until(&mut app, "the freed size", |app| {
        has_label(app, "Freed 3.00 MB")
    });
    app.run();
    let moved = format!(
        "Moved to Recycle Bin: {}",
        in_fixture("cache.bin").display()
    );
    assert!(has_label(&app, &moved));
    assert_eq!(
        names(&app, 0),
        ["media", "logs", "archive.zip", "notes.txt"]
    );
    assert_eq!(ops.deleted().len(), 1);
}

const BATCH: [(&str, u64); 3] = [
    ("cache.bin", 3 * MB),
    ("archive.zip", 500 * KB),
    ("notes.txt", 2 * KB),
];

fn size_of(path: &Path) -> u64 {
    let name = path.file_name().unwrap();
    BATCH.iter().find(|(n, _)| name == *n).unwrap().1
}

fn mark_batch_and_confirm(app: &mut App) {
    press(app, Key::ArrowDown);
    press(app, Key::ArrowDown);
    press(app, Key::Space);
    press(app, Key::ArrowDown);
    press(app, Key::ArrowDown);
    press(app, Key::Space);
    press(app, Key::ArrowDown);
    press(app, Key::Space);
    assert_eq!(marked(app), ["cache.bin", "archive.zip", "notes.txt"]);

    app.get_by_label("Move 3 items to Recycle Bin…").click();
    app.run();
    assert!(has_label(app, "Move 3 items to the Recycle Bin?"));
    app.get_by_role_and_label(Role::Button, "Move to Recycle Bin")
        .click();
}

// TEST_POINT: the progress label is the only feedback during a long delete; it must advance once per finished item and its byte count must rise with each one, not jump at the end.
#[test]
fn delete_progress_steps_per_item() {
    let (ops, permit) = FakeOps::gated();
    let mut app = launch(ops.clone());
    mark_batch_and_confirm(&mut app);

    let total: u64 = BATCH.iter().map(|(_, size)| size).sum();
    let total_text = format_size(total);
    step_until(&mut app, "the first delete call", |_| {
        !ops.deleted().is_empty()
    });
    app.step();
    assert!(has_label(
        &app,
        &format!("Deleted 0 B of {total_text} · 0 of 3 items")
    ));

    let mut last = 0;
    for done in 1..=2 {
        permit.send(()).unwrap();
        let paths = {
            step_until(&mut app, "the next delete call", |_| {
                ops.deleted().len() > done
            });
            ops.deleted()
        };
        let bytes: u64 = paths[..done].iter().map(|(p, _)| size_of(p)).sum();
        assert!(bytes > last, "deleted bytes must rise at step {done}");
        last = bytes;
        let expected = format!(
            "Deleted {} of {total_text} · {done} of 3 items",
            format_size(bytes)
        );
        step_until(&mut app, &expected, |app| has_label(app, &expected));
        assert!(!has_label(&app, &format!("Freed {total_text}")));
    }

    permit.send(()).unwrap();
    let freed = format!("Freed {total_text}");
    step_until(&mut app, &freed, |app| has_label(app, &freed));
    assert_eq!(ops.deleted().len(), 3);
}

// TEST_POINT: a failed item must not count as freed space and must surface in the error count, otherwise the user believes space was reclaimed that was not.
#[test]
fn failed_items_leave_the_bar_short_and_are_reported() {
    let failing = [in_fixture("cache.bin")];
    let ops = FakeOps::failing(&failing);
    let mut app = launch(ops.clone());
    mark_batch_and_confirm(&mut app);

    let total: u64 = BATCH.iter().map(|(_, size)| size).sum();
    let total_text = format_size(total);
    let succeeded: u64 = BATCH
        .iter()
        .filter(|(name, _)| !failing.contains(&in_fixture(name)))
        .map(|(_, size)| size)
        .sum();
    let succeeded_text = format_size(succeeded);
    assert_ne!(succeeded_text, total_text);
    for (_, size) in BATCH {
        assert_ne!(succeeded_text, format_size(size));
    }

    let short = format!("Deleted {succeeded_text} of {total_text} · 3 of 3 items");
    step_until(&mut app, &short, |app| has_label(app, &short));
    let freed = format!("Freed {succeeded_text}");
    step_until(&mut app, &freed, |app| has_label(app, &freed));
    app.run();
    assert_eq!(ops.deleted().len(), 3);
    assert!(has_label(&app, "1 error"));
    assert!(!has_label(&app, "3 items could not be removed"));
    assert_eq!(names(&app, 0), ["media", "cache.bin", "logs"]);
}

// TEST_POINT: when every item fails the app must say so instead of reporting a freed size.
#[test]
fn all_failed_items_report_no_freed_size() {
    let failing: Vec<PathBuf> = BATCH.iter().map(|(n, _)| in_fixture(n)).collect();
    let ops = FakeOps::failing(&failing);
    let mut app = launch(ops.clone());
    mark_batch_and_confirm(&mut app);

    let status = "3 items could not be removed";
    step_until(&mut app, status, |app| has_label(app, status));
    app.run();
    assert_eq!(ops.deleted().len(), 3);
    assert!(has_label(&app, "3 errors"));
    assert!(app.query_all_by_label_contains("Freed").next().is_none());
    assert_eq!(
        names(&app, 0),
        ["media", "cache.bin", "logs", "archive.zip", "notes.txt"]
    );
}

// TEST_POINT: backing out of the dialog must delete nothing and hand the keyboard back to the columns.
#[test]
fn escape_cancels_the_delete() {
    let ops = Arc::<FakeOps>::default();
    let mut app = launch(ops.clone());
    press(&mut app, Key::ArrowDown);
    press(&mut app, Key::ArrowDown);
    press(&mut app, Key::Delete);
    assert!(has_label(&app, "Move 1 item to the Recycle Bin?"));

    press(&mut app, Key::Escape);
    assert!(!has_label(&app, "Move 1 item to the Recycle Bin?"));
    assert!(ops.deleted().is_empty());
    assert_eq!(selection(&app), picked(&["cache.bin"]));

    press(&mut app, Key::ArrowDown);
    assert_eq!(selection(&app), picked(&["logs", ""]));
    assert!(ops.deleted().is_empty());
}

// TEST_POINT: Enter would launch the system file manager; this proves the call goes through the swappable ops and carries the focused path.
#[test]
fn enter_reveals_the_focused_item_through_the_ops() {
    let ops = Arc::<FakeOps>::default();
    let mut app = launch(ops.clone());
    press(&mut app, Key::ArrowDown);
    press(&mut app, Key::Enter);
    assert_eq!(*ops.revealed.lock().unwrap(), [in_fixture("media")]);
    assert!(ops.opened.lock().unwrap().is_empty());
}

// TEST_POINT: behaviour tests cannot see hand-painted rows, bars and icons; one image of the busiest state (selection path, cursor, a marked row, the inspector) catches visual regressions in them.
#[cfg(target_os = "windows")]
#[test]
fn columns_look_like_the_baseline() {
    let mut app = launch(Arc::default());
    for key in [
        Key::ArrowDown,
        Key::ArrowDown,
        Key::Space,
        Key::ArrowUp,
        Key::ArrowRight,
    ] {
        press(&mut app, key);
    }
    assert_eq!(selection(&app), picked(&["media", "video.mp4"]));
    assert_eq!(marked(&app), ["cache.bin"]);
    app.snapshot("columns");
}
