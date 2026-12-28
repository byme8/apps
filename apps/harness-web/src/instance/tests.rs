use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use super::{LONGEST_QUIT, LONGEST_TRY, PLACE, Start, Wants, hold, start};

const PREFIX: &str = "harness-instance-test-";
const LONGEST: Duration = Duration::from_secs(20);
const SEVERAL_TRIES: Duration = Duration::from_millis(600);

static MADE: AtomicU32 = AtomicU32::new(0);

struct Data(PathBuf);

impl Data {
    fn new() -> Self {
        let number = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("{PREFIX}{}-{number}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(&path).expect("a folder of the test's own");
        Self(path)
    }
}

impl Drop for Data {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn second(data: &Path, wants: Wants) -> flume::Receiver<Start> {
    let (answer, started) = flume::bounded(1);
    let data = data.to_path_buf();
    std::thread::spawn(move || {
        let _ = answer.send(start(&data, &wants));
    });
    started
}

#[test]
fn a_second_start_waits_for_a_first_one_that_is_quitting_and_takes_its_place() {
    // TEST_POINT: R16, Harness started while it still saves must open, not say it cannot
    let data = Data::new();
    let mut first = hold(&data.0).expect("the lock");
    first.stop_listening();
    assert!(!data.0.join(PLACE).exists());

    let started = second(&data.0, Wants::Front);

    assert!(started.recv_timeout(SEVERAL_TRIES).is_err());
    drop(first);
    let started = started.recv_timeout(LONGEST).expect("an answer");
    assert!(matches!(started, Start::First(_)));
}

#[test]
fn a_first_one_that_runs_is_asked_and_gets_the_folder() {
    // TEST_POINT: R16, a second start hands its folder over and ends
    let data = Data::new();
    let mut first = hold(&data.0).expect("the lock");
    let requests = first.requests().expect("a first one that listens");
    let wants = Wants::Window {
        folder: Some(PathBuf::from("/work/a")),
    };

    let started = second(&data.0, wants.clone());

    let asked = requests.recv_timeout(LONGEST).expect("a request");
    assert_eq!(asked.wants, wants);
    asked.done();
    let started = started.recv_timeout(LONGEST).expect("an answer");
    assert!(matches!(started, Start::Asked));
}

#[test]
fn a_second_start_gives_a_quitting_one_35_seconds_and_a_silent_one_5() {
    assert_eq!(LONGEST_QUIT, Duration::from_secs(35));
    let quitting = Data::new();
    let mut first = hold(&quitting.0).expect("the lock");
    first.stop_listening();
    let silent = Data::new();
    let _silent = hold(&silent.0).expect("the lock");
    fs::write(silent.0.join(PLACE), "nobody").expect("a place that leads nowhere");

    let after_quitting = second(&quitting.0, Wants::Front);
    let after_silent = second(&silent.0, Wants::Front);

    let told = after_silent.recv_timeout(LONGEST).expect("an answer");
    let Start::Alone(told) = told else {
        panic!("it does not know that it is alone");
    };
    assert!(told.starts_with("Harness is already open but does not answer."));
    let longer = after_quitting.recv_timeout(LONGEST_TRY / 5);
    assert!(longer.is_err(), "it still waits");
    drop(first);
    let started = after_quitting.recv_timeout(LONGEST).expect("an answer");
    assert!(matches!(started, Start::First(_)));
}
