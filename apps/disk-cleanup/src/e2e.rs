use std::cell::RefCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, Once};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime};

use gpui::{
    AppContext, Bounds, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, px, size,
};

use crate::app::{self, DiskView};
use ui_kit_gpui::inspect;
use crate::ops::FileOps;
use crate::scanner::ScanNode;
use crate::state::{
    Action, AppState, DELETE_HANDOFF_TIME, DELETE_PROGRESS_TIME, DevView, POLL_INTERVAL, SortMode,
    Spawner,
};
use crate::theme;
use crate::tree::{NodeId, Tree};

const KB: u64 = 1024;
const MB: u64 = 1024 * KB;
const LOG_FILES: usize = 60;
const WINDOW: (f32, f32) = (1000.0, 600.0);
const PAGE_ROWS: usize = 18;
const CALL_TIMEOUT: Duration = Duration::from_secs(10);
const BAR_MARGIN: Duration = Duration::from_millis(50);
const COLUMNS_OPEN: Duration = Duration::from_secs(2);
const CMD: &str = if cfg!(target_os = "macos") { "cmd" } else { "ctrl" };

#[cfg(not(debug_assertions))]
compile_error!("e2e tests need a debug build: gpui's debug_selector is a no-op in release");

fn isolate_from_shell() {
    static ONCE: Once = Once::new();
    // SAFETY: every e2e test calls this before it touches gpui, and `call_once` blocks the other
    // callers until the removal is done, so no platform code reads the environment concurrently.
    // On Windows `remove_var` is always sound.
    ONCE.call_once(|| unsafe {
        std::env::remove_var(inspect::REPORT_VARIABLE);
        std::env::remove_var(DevView::VARIABLE);
    });
}

#[derive(Default)]
struct FakeOps {
    deleted: Mutex<Vec<(PathBuf, bool)>>,
    opened: Mutex<Vec<PathBuf>>,
    revealed: Mutex<Vec<PathBuf>>,
    delete_gate: Mutex<Option<Receiver<()>>>,
    calls: Mutex<Option<Sender<()>>>,
    failing: Vec<PathBuf>,
}

struct Gate {
    permit: Sender<()>,
    calls: Receiver<()>,
}

impl Gate {
    fn open_one(&self) {
        self.permit.send(()).unwrap();
    }

    fn wait_for_call(&self) {
        self.calls
            .recv_timeout(CALL_TIMEOUT)
            .expect("the delete job never called the ops");
    }
}

impl FakeOps {
    fn failing(paths: &[PathBuf]) -> Arc<Self> {
        Arc::new(Self {
            failing: paths.to_vec(),
            ..Self::default()
        })
    }

    fn gated() -> (Arc<Self>, Gate) {
        Self::gated_failing(&[])
    }

    fn gated_failing(paths: &[PathBuf]) -> (Arc<Self>, Gate) {
        let (permit, gate) = mpsc::channel();
        let (called, calls) = mpsc::channel();
        let ops = Self {
            delete_gate: Mutex::new(Some(gate)),
            calls: Mutex::new(Some(called)),
            failing: paths.to_vec(),
            ..Self::default()
        };
        (Arc::new(ops), Gate { permit, calls })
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
        if let Some(calls) = &*self.calls.lock().unwrap() {
            let _ = calls.send(());
        }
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

#[derive(Clone, Default)]
struct Threads(Rc<RefCell<Vec<JoinHandle<()>>>>);

impl Threads {
    fn spawner(&self) -> Spawner {
        let threads = self.clone();
        Rc::new(move |job| threads.0.borrow_mut().push(std::thread::spawn(job)))
    }

    fn join(&self) {
        for thread in self.0.borrow_mut().drain(..) {
            thread.join().unwrap();
        }
    }
}

fn executor_spawner(cx: &TestAppContext) -> Spawner {
    let executor = cx.executor();
    Rc::new(move |job| executor.spawn(async move { job() }).detach())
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

fn inside(inner: Bounds<Pixels>, outer: Bounds<Pixels>) -> bool {
    inner.left() >= outer.left()
        && inner.right() <= outer.right()
        && inner.top() >= outer.top()
        && inner.bottom() <= outer.bottom()
}

fn window_bounds() -> Bounds<Pixels> {
    Bounds::new(Default::default(), size(px(WINDOW.0), px(WINDOW.1)))
}

#[derive(Debug, PartialEq)]
struct Shown {
    bytes: u64,
    total_bytes: u64,
    done: usize,
    total: usize,
}

struct App<'a> {
    cx: &'a mut VisualTestContext,
    view: Entity<DiskView>,
}

fn launch<'a>(cx: &'a mut TestAppContext, ops: Arc<FakeOps>, spawn: Spawner) -> App<'a> {
    isolate_from_shell();
    cx.update(|cx| {
        theme::install(cx);
        app::bind_keys(cx);
    });
    let window = cx.open_window(size(px(WINDOW.0), px(WINDOW.1)), move |window, cx| {
        let mut state = AppState::with_tree(fixture(), ops);
        state.spawn_delete = spawn;
        state.dev_view = DevView::Off;
        DiskView::new(state, window, cx)
    });
    let view = window.root(cx).unwrap();
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();
    App { cx, view }
}

impl App<'_> {
    fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.cx.run_until_parked();
    }

    fn press_command(&mut self, key: &str) {
        self.press(&format!("{CMD}-{key}"));
    }

    fn frame(&mut self) {
        self.view.update(self.cx, |_, cx| cx.notify());
        self.cx.run_until_parked();
    }

    fn advance(&mut self, by: Duration) {
        self.cx.executor().advance_clock(by);
        self.frame();
    }

    fn poll(&mut self) {
        self.advance(POLL_INTERVAL);
    }

    fn settle_bar(&mut self) {
        self.advance(Duration::from_secs_f64(DELETE_PROGRESS_TIME) + BAR_MARGIN);
    }

    fn settle(&mut self) {
        let handoff = DELETE_PROGRESS_TIME + 3.0 * DELETE_HANDOFF_TIME;
        self.advance(Duration::from_secs_f64(handoff) + POLL_INTERVAL);
    }

    fn read<R>(&mut self, f: impl FnOnce(&DiskView) -> R) -> R {
        self.view.update(self.cx, |view, _| f(view))
    }

    fn state<R>(&mut self, f: impl FnOnce(&AppState) -> R) -> R {
        self.read(|view| f(&view.state))
    }

    fn inspected(&mut self, name: &str) -> Vec<Bounds<Pixels>> {
        self.view.update(self.cx, |view, cx| {
            view.state.dev_view = DevView::Structure;
            cx.notify();
        });
        self.cx.run_until_parked();
        let found = self.cx.update(|_, cx| {
            inspect::entries(cx)
                .iter()
                .filter(|e| e.name == name)
                .map(|e| e.bounds)
                .collect::<Vec<_>>()
        });
        self.view.update(self.cx, |view, cx| {
            view.state.dev_view = DevView::Off;
            cx.notify();
        });
        self.cx.run_until_parked();
        found
    }

    fn bounds(&mut self, selector: &str) -> Option<Bounds<Pixels>> {
        self.frame();
        let selector: &'static str = Box::leak(selector.to_owned().into_boxed_str());
        self.cx.debug_bounds(selector)
    }

    fn click(&mut self, at: gpui::Point<Pixels>) {
        self.cx.simulate_click(at, Modifiers::none());
        self.cx.run_until_parked();
    }

    fn click_button(&mut self, selector: &str) {
        let button = self
            .bounds(selector)
            .unwrap_or_else(|| panic!("no rendered {selector:?} button"));
        assert!(
            inside(button, window_bounds()),
            "the {selector:?} button {button:?} is outside the window"
        );
        self.click(button.center());
    }

    fn columns(&mut self) -> Vec<Vec<String>> {
        self.state(|s| {
            let tree = s.tree.as_ref().unwrap();
            s.column_parents()
                .into_iter()
                .map(|parent| {
                    s.children(parent)
                        .iter()
                        .map(|&id| tree.get(id).name.clone())
                        .collect()
                })
                .collect()
        })
    }

    fn names(&mut self, column: usize) -> Vec<String> {
        self.columns().swap_remove(column)
    }

    fn selection(&mut self) -> Vec<Option<String>> {
        self.state(|s| {
            let tree = s.tree.as_ref().unwrap();
            (0..s.column_parents().len())
                .map(|i| s.selection.get(i).map(|&id| tree.get(id).name.clone()))
                .collect()
        })
    }

    fn cursor(&mut self) -> String {
        self.selection().pop().flatten().unwrap()
    }

    fn assert_cursor_on_screen(&mut self, column: usize) {
        let name = self.cursor();
        let row = self
            .bounds(&format!("row {name}"))
            .unwrap_or_else(|| panic!("the cursor row {name} is not rendered"));
        let column_bounds = self.inspected("column")[column];
        let header = px(ui_kit_gpui::columns::HEADER_HEIGHT);
        let viewport = Bounds::new(
            column_bounds.origin + gpui::point(px(0.0), header),
            size(column_bounds.size.width, column_bounds.size.height - header),
        );
        assert!(
            inside(row, viewport),
            "the cursor row {name} {row:?} is outside the column viewport {viewport:?}"
        );
    }

    fn marked(&mut self) -> Vec<String> {
        self.state(|s| {
            let tree = s.tree.as_ref().unwrap();
            s.column_parents()
                .into_iter()
                .flat_map(|parent| s.children(parent).to_vec())
                .filter(|id| s.marked.contains(id))
                .map(|id: NodeId| tree.get(id).name.clone())
                .collect()
        })
    }

    fn sort(&mut self, column: usize) -> SortMode {
        self.state(|s| s.sort_mode(s.column_parents()[column]))
    }

    fn dialog(&mut self) -> Option<(usize, bool)> {
        let pending = self.state(|s| {
            s.pending_delete
                .as_ref()
                .map(|p| (p.items.len(), p.permanent))
        });
        assert_eq!(
            pending.is_some(),
            self.bounds("confirm go").is_some(),
            "the rendered dialog disagrees with the pending delete {pending:?}"
        );
        pending
    }

    fn progress(&mut self) -> Option<Shown> {
        let shown = self.read(|view| {
            let s = &view.state;
            let (delete, _) = s.delete_view.as_ref().zip(s.progress_opacity())?;
            let p = delete.progress;
            Some(Shown {
                bytes: delete.shown(view.now()).1,
                total_bytes: p.total_bytes,
                done: p.done,
                total: p.total,
            })
        });
        assert_eq!(
            shown.is_some(),
            self.bounds("delete progress").is_some(),
            "the rendered progress label disagrees with the delete view {shown:?}"
        );
        shown
    }

    fn freed(&mut self) -> Option<u64> {
        let freed = self.state(|s| (s.freed > 0 && s.result_alpha() > 0.0).then_some(s.freed));
        assert_eq!(
            freed.is_some(),
            self.bounds("freed").is_some(),
            "the rendered freed label disagrees with the state {freed:?}"
        );
        freed
    }

    fn error_count(&mut self) -> usize {
        let n = self.state(|s| s.errors.len());
        assert_eq!(
            n > 0,
            self.bounds("status errors").is_some(),
            "the rendered error count disagrees with {n} errors"
        );
        n
    }

    fn status(&mut self) -> String {
        self.state(|s| s.status.clone())
    }

    fn confirm_with_keyboard(&mut self) {
        self.press("tab space");
    }
}

fn picked(names: &[&str]) -> Vec<Option<String>> {
    let name = |name: &&str| (!name.is_empty()).then(|| name.to_string());
    names.iter().map(name).collect()
}

// TEST_POINT: the column browser is the whole app; if Right/Left stop opening and closing columns nothing else is reachable by keyboard.
#[gpui::test]
fn arrows_enter_a_folder_and_come_back(cx: &mut TestAppContext) {
    let mut app = launch(cx, Arc::default(), Threads::default().spawner());
    assert_eq!(
        app.names(0),
        ["media", "cache.bin", "logs", "archive.zip", "notes.txt"]
    );
    assert_eq!(app.selection(), picked(&[""]));

    app.press("down");
    assert_eq!(app.selection(), picked(&["media", ""]));
    assert_eq!(app.names(1), ["video.mp4", "raw", "photo.jpg"]);

    app.press("right");
    assert_eq!(app.selection(), picked(&["media", "video.mp4"]));

    app.press("down");
    assert_eq!(app.selection(), picked(&["media", "raw", ""]));
    assert_eq!(app.names(2), ["clip.mov"]);

    app.press("left");
    assert_eq!(app.selection(), picked(&["media", ""]));

    app.press("down");
    assert_eq!(app.selection(), picked(&["cache.bin"]));
}

// TEST_POINT: a page is measured from the live viewport, so this pins PAGE_ROWS at the fixed window size and checks the cursor row stays inside the column viewport after each page; Ctrl+Page is the only way to the ends on keyboards without Home/End.
#[gpui::test]
fn page_keys_move_a_page_and_command_page_keys_jump_to_the_ends(cx: &mut TestAppContext) {
    let mut app = launch(cx, Arc::default(), Threads::default().spawner());
    app.press("down down down right");
    app.advance(COLUMNS_OPEN);
    assert_eq!(app.selection(), picked(&["logs", "log-00.txt"]));
    assert_eq!(app.state(|s| s.page_rows), PAGE_ROWS);
    let log = |index: usize| format!("log-{index:02}.txt");

    app.press("pagedown");
    assert_eq!(app.cursor(), log(PAGE_ROWS));
    app.assert_cursor_on_screen(1);

    app.press("pagedown");
    assert_eq!(app.cursor(), log(2 * PAGE_ROWS));
    app.assert_cursor_on_screen(1);

    app.press("pageup");
    assert_eq!(app.cursor(), log(PAGE_ROWS));
    app.assert_cursor_on_screen(1);

    app.press_command("pagedown");
    assert_eq!(app.cursor(), log(LOG_FILES - 1));
    app.assert_cursor_on_screen(1);

    app.press("pagedown");
    assert_eq!(app.cursor(), log(LOG_FILES - 1));

    app.press_command("pageup");
    assert_eq!(app.cursor(), log(0));
    app.assert_cursor_on_screen(1);

    app.press("pageup");
    assert_eq!(app.cursor(), log(0));
}

// TEST_POINT: the header is a hand-built control, so only a real mouse click on its laid-out bounds proves it still cycles the sort; the header's wording is not readable from a test, so the sort mode is read from state.
#[gpui::test]
fn header_click_cycles_the_sort(cx: &mut TestAppContext) {
    let mut app = launch(cx, Arc::default(), Threads::default().spawner());
    let click_header = |app: &mut App| {
        let header = app.inspected("column header")[0];
        app.click(header.center());
    };

    assert_eq!(app.sort(0), SortMode::Size);
    click_header(&mut app);
    assert_eq!(app.sort(0), SortMode::Name);
    assert_eq!(
        app.names(0),
        ["archive.zip", "cache.bin", "logs", "media", "notes.txt"]
    );

    click_header(&mut app);
    assert_eq!(app.sort(0), SortMode::Modified);
    assert_eq!(
        app.names(0),
        ["notes.txt", "logs", "archive.zip", "media", "cache.bin"]
    );

    click_header(&mut app);
    assert_eq!(app.sort(0), SortMode::Size);
    assert_eq!(
        app.names(0),
        ["media", "cache.bin", "logs", "archive.zip", "notes.txt"]
    );
}

// TEST_POINT: Ctrl+S must re-sort only the column that holds the cursor and keep the cursor on the same item.
#[gpui::test]
fn command_s_cycles_the_sort_of_the_focused_column(cx: &mut TestAppContext) {
    let mut app = launch(cx, Arc::default(), Threads::default().spawner());
    app.press("down right");
    let root_order = app.names(0);

    app.press_command("s");
    assert_eq!(app.sort(1), SortMode::Name);
    assert_eq!(app.names(1), ["photo.jpg", "raw", "video.mp4"]);
    assert_eq!(app.selection(), picked(&["media", "video.mp4"]));
    assert_eq!(app.names(0), root_order);
    assert_eq!(app.sort(0), SortMode::Size);

    app.press_command("s");
    assert_eq!(app.sort(1), SortMode::Modified);

    app.press_command("s");
    assert_eq!(app.sort(1), SortMode::Size);
    assert_eq!(app.names(1), ["video.mp4", "raw", "photo.jpg"]);
}

// TEST_POINT: marking is the app's core gesture; the batch button must appear inside the marked list when a row is marked and be gone when it is unmarked. The button's label text is not readable from a test.
#[gpui::test]
fn space_marks_and_unmarks_the_row(cx: &mut TestAppContext) {
    let mut app = launch(cx, Arc::default(), Threads::default().spawner());
    app.press("down down");
    assert!(app.marked().is_empty());
    assert_eq!(app.bounds("marked delete"), None);

    app.press("space");
    assert_eq!(app.marked(), ["cache.bin"]);
    let button = app
        .bounds("marked delete")
        .expect("no batch button after marking");
    let list = app.inspected("marked list");
    assert_eq!(list.len(), 1);
    assert!(
        inside(button, list[0]),
        "the batch button {button:?} is outside the marked list {:?}",
        list[0]
    );

    app.press("space");
    assert!(app.marked().is_empty());
    assert_eq!(app.bounds("marked delete"), None);
}

// TEST_POINT: the only destructive path; it must delete exactly the confirmed item, only after confirmation, and report progress and the freed size. Labels are checked for presence on screen; their numbers come from state.
#[gpui::test]
fn delete_confirms_then_reports_progress_and_freed_size(cx: &mut TestAppContext) {
    let (ops, gate) = FakeOps::gated();
    let threads = Threads::default();
    let mut app = launch(cx, ops.clone(), threads.spawner());
    app.press("down down");

    app.press("delete");
    assert_eq!(app.dialog(), Some((1, false)));
    assert_eq!(app.state(|s| s.pending_total()), 3 * MB);
    assert!(ops.deleted().is_empty());

    app.confirm_with_keyboard();
    assert_eq!(app.dialog(), None);
    gate.wait_for_call();
    app.poll();
    assert_eq!(ops.deleted(), [(in_fixture("cache.bin"), false)]);
    let start = Shown {
        bytes: 0,
        total_bytes: 3 * MB,
        done: 0,
        total: 1,
    };
    assert_eq!(app.progress(), Some(start));
    assert_eq!(app.freed(), None);
    assert!(app.names(0).contains(&"cache.bin".to_owned()));

    gate.open_one();
    threads.join();
    app.poll();
    app.settle();
    assert_eq!(app.progress(), None);
    assert_eq!(app.freed(), Some(3 * MB));
    let moved = format!("Moved to Recycle Bin: {}", in_fixture("cache.bin").display());
    assert_eq!(app.status(), moved);
    assert_eq!(app.names(0), ["media", "logs", "archive.zip", "notes.txt"]);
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

fn batch_total() -> u64 {
    BATCH.iter().map(|(_, size)| size).sum()
}

fn mark_batch_and_confirm(app: &mut App) {
    app.press("down down space down down space down space");
    assert_eq!(app.marked(), ["cache.bin", "archive.zip", "notes.txt"]);

    app.click_button("marked delete");
    assert_eq!(app.dialog(), Some((3, false)));
    app.click_button("confirm go");
    assert_eq!(app.dialog(), None);
}

fn assert_batch_sent_to_the_bin(ops: &FakeOps) {
    let expected: Vec<(PathBuf, bool)> = BATCH.iter().map(|(n, _)| (in_fixture(n), false)).collect();
    assert_eq!(ops.deleted(), expected);
}

// TEST_POINT: the progress label is the only feedback during a long delete; it must advance once per finished item and its byte count must rise with each one, not jump at the end. The label's wording is not readable from a test; its presence is checked on screen and its numbers in state.
#[gpui::test]
fn delete_progress_steps_per_item(cx: &mut TestAppContext) {
    let (ops, gate) = FakeOps::gated();
    let threads = Threads::default();
    let mut app = launch(cx, ops.clone(), threads.spawner());
    mark_batch_and_confirm(&mut app);

    let total = batch_total();
    gate.wait_for_call();
    app.poll();
    let shown = |bytes, done| Shown {
        bytes,
        total_bytes: total,
        done,
        total: 3,
    };
    assert_eq!(app.progress(), Some(shown(0, 0)));

    let mut last = 0;
    for done in 1..=2 {
        gate.open_one();
        gate.wait_for_call();
        let paths = ops.deleted();
        let bytes: u64 = paths[..done].iter().map(|(p, _)| size_of(p)).sum();
        assert!(bytes > last, "deleted bytes must rise at step {done}");
        last = bytes;
        app.poll();
        app.settle_bar();
        assert_eq!(app.progress(), Some(shown(bytes, done)));
        assert_eq!(app.freed(), None);
    }

    gate.open_one();
    threads.join();
    app.poll();
    app.settle();
    assert_eq!(app.freed(), Some(total));
    assert_batch_sent_to_the_bin(&ops);
}

// TEST_POINT: a failed item must not count as freed space and must surface in the error count, otherwise the user believes space was reclaimed that was not.
#[gpui::test]
fn failed_items_leave_the_bar_short_and_are_reported(cx: &mut TestAppContext) {
    let failing = [in_fixture("cache.bin")];
    let ops = FakeOps::failing(&failing);
    let spawn = executor_spawner(cx);
    let mut app = launch(cx, ops.clone(), spawn);
    mark_batch_and_confirm(&mut app);

    let total = batch_total();
    let succeeded: u64 = BATCH
        .iter()
        .filter(|(name, _)| !failing.contains(&in_fixture(name)))
        .map(|(_, size)| size)
        .sum();
    assert_ne!(succeeded, total);

    app.poll();
    app.settle_bar();
    let end = Shown {
        bytes: succeeded,
        total_bytes: total,
        done: 3,
        total: 3,
    };
    assert_eq!(app.progress(), Some(end));
    app.settle();
    assert_eq!(app.freed(), Some(succeeded));
    assert_batch_sent_to_the_bin(&ops);
    assert_eq!(app.error_count(), 1);
    assert_ne!(app.status(), "3 items could not be removed");
    assert_eq!(app.names(0), ["media", "cache.bin", "logs"]);
}

// TEST_POINT: when every item fails the app must say so instead of reporting a freed size; the status text is read from state, which the status bar shows verbatim.
#[gpui::test]
fn all_failed_items_report_no_freed_size(cx: &mut TestAppContext) {
    let failing: Vec<PathBuf> = BATCH.iter().map(|(n, _)| in_fixture(n)).collect();
    let ops = FakeOps::failing(&failing);
    let spawn = executor_spawner(cx);
    let mut app = launch(cx, ops.clone(), spawn);
    mark_batch_and_confirm(&mut app);

    app.poll();
    app.settle();
    assert_eq!(app.status(), "3 items could not be removed");
    assert_batch_sent_to_the_bin(&ops);
    assert_eq!(app.error_count(), 3);
    assert_eq!(app.freed(), None);
    assert_eq!(
        app.names(0),
        ["media", "cache.bin", "logs", "archive.zip", "notes.txt"]
    );
}

// TEST_POINT: backing out of the dialog must delete nothing and hand the keyboard back to the columns.
#[gpui::test]
fn escape_cancels_the_delete(cx: &mut TestAppContext) {
    let ops = Arc::<FakeOps>::default();
    let mut app = launch(cx, ops.clone(), Threads::default().spawner());
    app.press("down down delete");
    assert_eq!(app.dialog(), Some((1, false)));

    app.press("escape");
    assert_eq!(app.dialog(), None);
    assert!(ops.deleted().is_empty());
    assert_eq!(app.selection(), picked(&["cache.bin"]));

    app.press("down");
    assert_eq!(app.selection(), picked(&["logs", ""]));
    assert!(ops.deleted().is_empty());
}

// TEST_POINT: Enter would launch the system file manager; this proves the call goes through the swappable ops and carries the focused path.
#[gpui::test]
fn enter_reveals_the_focused_item_through_the_ops(cx: &mut TestAppContext) {
    let ops = Arc::<FakeOps>::default();
    let mut app = launch(cx, ops.clone(), Threads::default().spawner());
    app.press("down enter");
    assert_eq!(*ops.revealed.lock().unwrap(), [in_fixture("media")]);
    assert!(ops.opened.lock().unwrap().is_empty());
}

fn race_step(app: &mut App, marks: &mut HashSet<NodeId>) {
    match app.cx.executor().rng().random_range(0..6u32) {
        0 => app.press("up"),
        1 => app.press("down"),
        2 => {
            let (cursor, root) = app.state(|s| (s.focused(), s.tree.as_ref().unwrap().root));
            if let Some(id) = cursor.filter(|&id| id != root)
                && !marks.remove(&id)
            {
                marks.insert(id);
            }
            app.press("space");
        }
        3 => {
            let busy = app.state(|s| s.busy());
            app.press("delete");
            if busy {
                assert_eq!(app.dialog(), None, "Delete while busy opened the dialog");
            } else if app.dialog().is_some() {
                app.press("escape");
            }
        }
        4 => app.poll(),
        _ => app.advance(Duration::from_millis(16)),
    }
}

// TEST_POINT: item completions, poll ticks and keystrokes interleave in a different seeded order each iteration; marks toggled mid-job must survive the prune of deleted items, a failed item must not count as freed, and Delete while busy must not open the dialog.
#[gpui::test(iterations = 50)]
fn delete_races_with_polling_and_keys(cx: &mut TestAppContext) {
    let failing = [in_fixture("archive.zip")];
    let (ops, gate) = FakeOps::gated_failing(&failing);
    let threads = Threads::default();
    let mut app = launch(cx, ops.clone(), threads.spawner());
    mark_batch_and_confirm(&mut app);
    let mut marks: HashSet<NodeId> = app.state(|s| s.marked.clone());

    for _ in BATCH {
        gate.wait_for_call();
        for _ in 0..app.cx.executor().rng().random_range(0..6usize) {
            race_step(&mut app, &mut marks);
        }
        gate.open_one();
    }
    threads.join();
    for _ in 0..app.cx.executor().rng().random_range(0..4usize) {
        race_step(&mut app, &mut marks);
    }
    app.poll();
    app.settle();

    assert_batch_sent_to_the_bin(&ops);
    let succeeded: u64 = ops
        .deleted()
        .iter()
        .filter(|(path, _)| !failing.contains(path))
        .map(|(path, _)| size_of(path))
        .sum();
    assert_eq!(app.state(|s| s.freed), succeeded);
    assert_eq!(app.freed(), Some(succeeded));
    assert_eq!(app.error_count(), 1);
    assert!(!app.state(|s| s.busy()));
    assert_eq!(app.dialog(), None);
    let alive: HashSet<NodeId> = app.state(|s| {
        let tree = s.tree.as_ref().unwrap();
        marks.iter().copied().filter(|&id| tree.is_alive(id)).collect()
    });
    assert_eq!(app.state(|s| s.marked.clone()), alive);
    assert_eq!(app.names(0), ["media", "logs", "archive.zip"]);
}

const SNAPSHOT: &str = "tests/snapshots/gpui-columns.png";
const CHANNEL_TOLERANCE: u8 = 8;
const MAX_DIFF_PIXELS: usize = 200;

// TEST_POINT: behaviour tests cannot see hand-painted rows, bars and icons; one image of the busiest state (selection path, cursor, a marked row, the inspector) catches visual regressions in them.
#[test]
#[cfg_attr(
    windows,
    ignore = "gpui_platform::current_headless_renderer() is Ok(None) on Windows at rev 498af67; only macOS (Metal) and Linux (wgpu) produce pixels"
)]
fn columns_look_like_the_baseline() {
    isolate_from_shell();
    let text_system = gpui_platform::current_platform(true).text_system();
    let mut cx = gpui::HeadlessAppContext::with_platform(
        text_system,
        Arc::new(()),
        gpui_platform::current_headless_renderer,
    );
    cx.update(|cx| {
        theme::install(cx);
        app::bind_keys(cx);
    });
    let window = cx
        .open_window(size(px(WINDOW.0), px(WINDOW.1)), |window, cx| {
            cx.new(|cx| {
                let mut state = AppState::with_tree(fixture(), Arc::<FakeOps>::default());
                state.dev_view = DevView::Off;
                DiskView::new(state, window, cx)
            })
        })
        .unwrap();
    cx.run_until_parked();
    cx.update(|cx| {
        window.update(cx, |view, _, cx| {
            let child = |view: &DiskView, parent: NodeId, name: &str| {
                let s = &view.state;
                let tree = s.tree.as_ref().unwrap();
                s.children(parent)
                    .iter()
                    .copied()
                    .find(|&id| tree.get(id).name == name)
                    .unwrap()
            };
            let root = view.state.tree.as_ref().unwrap().root;
            let cache = child(view, root, "cache.bin");
            let media = child(view, root, "media");
            let video = child(view, media, "video.mp4");
            view.dispatch(Action::Select { col: 0, id: cache }, cx);
            view.dispatch(Action::ToggleMark(cache), cx);
            view.dispatch(Action::Select { col: 0, id: media }, cx);
            view.dispatch(Action::Select { col: 1, id: video }, cx);
        })
    })
    .unwrap();
    cx.advance_clock(COLUMNS_OPEN);
    cx.run_until_parked();
    let (selection, marked) = cx.update(|cx| {
        window
            .read_with(cx, |view, _| {
                let s = &view.state;
                let tree = s.tree.as_ref().unwrap();
                let names = |ids: &mut dyn Iterator<Item = NodeId>| -> Vec<String> {
                    ids.map(|id| tree.get(id).name.clone()).collect()
                };
                (
                    names(&mut s.selection.iter().copied()),
                    names(&mut s.marked.iter().copied()),
                )
            })
            .unwrap()
    });
    assert_eq!(selection, ["media", "video.mp4"]);
    assert_eq!(marked, ["cache.bin"]);

    let image = cx.capture_screenshot(window.into()).unwrap();
    let (width, height) = (image.width(), image.height());
    assert_eq!((width, height), (WINDOW.0 as u32, WINDOW.1 as u32));
    let candidate = std::env::temp_dir().join("disk-cleanup-gpui-columns.new.png");
    let baseline = Path::new(env!("CARGO_MANIFEST_DIR")).join(SNAPSHOT);
    let Ok(bytes) = std::fs::read(&baseline) else {
        image.save(&candidate).unwrap();
        panic!(
            "no baseline at {}; review {} and copy it there",
            baseline.display(),
            candidate.display()
        );
    };
    let stored = cx
        .update(|cx| {
            gpui::Image::from_bytes(gpui::ImageFormat::Png, bytes).to_image_data(cx.svg_renderer())
        })
        .unwrap();
    let stored_size = stored.size(0);
    assert_eq!(
        (stored_size.width.0 as u32, stored_size.height.0 as u32),
        (width, height),
        "the baseline size differs"
    );
    let bgra = stored.as_bytes(0).unwrap();
    let differing = image
        .as_raw()
        .as_chunks::<4>()
        .0
        .iter()
        .zip(bgra.as_chunks::<4>().0)
        .filter(|(rgba, bgra)| {
            let expected = [bgra[2], bgra[1], bgra[0], bgra[3]];
            rgba.iter()
                .zip(expected)
                .any(|(&a, b)| a.abs_diff(b) > CHANNEL_TOLERANCE)
        })
        .count();
    if differing > MAX_DIFF_PIXELS {
        image.save(&candidate).unwrap();
        panic!(
            "{differing} pixels differ from {} by more than {CHANNEL_TOLERANCE} (limit {MAX_DIFF_PIXELS}); new image at {}",
            baseline.display(),
            candidate.display()
        );
    }
}
