use std::fs;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use super::*;
use crate::e2e::fixture::Repo;

const PATIENCE: Duration = Duration::from_secs(5);
const WHILE_HELD: Duration = Duration::from_millis(300);

fn wants() -> Wants {
    Wants {
        root: PathBuf::from("/some/repository"),
        shows_changes: false,
        select: None,
    }
}

fn place_file(state: &Path) -> PathBuf {
    places(state).join(format!("{}.{PLACE}", std::process::id()))
}

fn register(state: &Path, program: PathBuf, port: u16) -> PathBuf {
    let place = Place {
        program,
        port,
        token: "token".into(),
    };
    let file = place_file(state);
    private_dir(&places(state)).unwrap();
    fs::write(&file, serde_json::to_string(&place).unwrap()).unwrap();
    file
}

fn is_shown_when_the_window_answers(answer: bool) -> bool {
    let state = Repo::empty("windows-answer");
    let listening = listen(state.path()).unwrap();
    let requests = listening.requests.clone();
    let window = thread::spawn(move || requests.recv_timeout(PATIENCE).unwrap().answer(answer));
    let is_shown = shown_elsewhere(state.path(), &wants());
    window.join().unwrap();
    is_shown
}

fn assert_unanswered(version: u32, token: impl FnOnce(String) -> String) {
    let state = Repo::empty("windows-refused");
    let listening = listen(state.path()).unwrap();
    let place = fs::read(place_file(state.path())).unwrap();
    let place: Place = serde_json::from_slice(&place).unwrap();
    let request = Request {
        version,
        token: token(place.token),
        wants: wants(),
    };
    let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, place.port)).unwrap();
    stream.set_read_timeout(Some(PATIENCE)).unwrap();
    let line = format!("{}\n", serde_json::to_string(&request).unwrap());
    stream.write_all(line.as_bytes()).unwrap();
    let mut said = String::new();
    stream.read_to_string(&mut said).unwrap();
    assert_eq!(said, "");
    assert!(listening.requests.try_recv().is_err());
}

#[test]
fn a_window_that_answers_yes_shows_the_folder() {
    // TEST_POINT: the second start opens nothing only after this answer.
    assert!(is_shown_when_the_window_answers(true));
}

#[test]
fn a_window_that_answers_no_does_not_show_the_folder() {
    // TEST_POINT: a window on another repository must not swallow the start.
    assert!(!is_shown_when_the_window_answers(false));
}

#[test]
fn nobody_is_asked_when_nothing_is_registered() {
    // TEST_POINT: a window that withdrew its place file, or never wrote one, is not contacted.
    let state = Repo::empty("windows-none");
    assert!(!shown_elsewhere(state.path(), &wants()));
    let listening = listen(state.path()).unwrap();
    listening.stop();
    assert!(!shown_elsewhere(state.path(), &wants()));
    assert!(listening.requests.try_recv().is_err());
}

#[test]
fn a_request_with_a_wrong_token_gets_no_answer() {
    // TEST_POINT: another account of this machine can reach the port but cannot read the token.
    assert_unanswered(VERSION, |token| token.chars().rev().chain(['0']).collect());
}

#[test]
fn a_request_of_another_version_gets_no_answer() {
    // TEST_POINT: a window must not act on a request whose meaning it may not know.
    assert_unanswered(VERSION + 1, |token| token);
}

#[test]
fn a_place_whose_port_refuses_is_removed() {
    // TEST_POINT: a window that was killed leaves its file, which must not be asked for ever.
    let state = Repo::empty("windows-stale");
    let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let file = register(state.path(), own_program().unwrap(), port);
    assert!(!shown_elsewhere(state.path(), &wants()));
    assert!(!file.exists());
}

#[test]
fn a_place_of_another_program_is_left_and_not_asked() {
    // TEST_POINT: an installed Git and a development build share the folder but not their windows.
    let state = Repo::empty("windows-other");
    let other = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    other.set_nonblocking(true).unwrap();
    let port = other.local_addr().unwrap().port();
    let file = register(state.path(), PathBuf::from("/another/agit"), port);
    assert!(!shown_elsewhere(state.path(), &wants()));
    assert!(file.exists());
    assert_eq!(
        other.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

#[cfg(unix)]
#[test]
fn the_place_file_and_its_folder_are_for_the_owner_only() {
    // TEST_POINT: the file holds the token that lets a caller drive the window.
    use std::os::unix::fs::PermissionsExt;
    let state = Repo::empty("windows-private");
    let _listening = listen(state.path()).unwrap();
    let mode = |path: PathBuf| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(places(state.path())), 0o700);
    assert_eq!(mode(place_file(state.path())), 0o600);
}

#[test]
fn stopping_removes_the_place_file() {
    // TEST_POINT: a window that quits must not stay registered.
    let state = Repo::empty("windows-stop");
    let listening = listen(state.path()).unwrap();
    assert!(place_file(state.path()).exists());
    listening.stop();
    assert!(!place_file(state.path()).exists());
}

fn hold_turn(state: PathBuf, root: &'static str) -> (mpsc::Sender<()>, thread::JoinHandle<()>) {
    let (held, is_held) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let holder = thread::spawn(move || {
        let _turn = wait_for_turn(&state, Path::new(root)).unwrap();
        held.send(()).unwrap();
        let _ = released.recv_timeout(PATIENCE);
    });
    is_held.recv_timeout(PATIENCE).unwrap();
    (release, holder)
}

#[test]
fn a_second_start_for_the_same_folder_waits_for_its_turn() {
    // TEST_POINT: two starts at once would otherwise both find no window and open two.
    let state = Repo::empty("windows-turn");
    let (release, holder) = hold_turn(state.path().to_path_buf(), "/one");
    let (got, second) = mpsc::channel();
    let dir = state.path().to_path_buf();
    let waiter = thread::spawn(move || {
        let turn = wait_for_turn(&dir, Path::new("/one"));
        got.send(turn.is_ok()).unwrap();
    });
    assert!(second.recv_timeout(WHILE_HELD).is_err());
    release.send(()).unwrap();
    assert_eq!(second.recv_timeout(PATIENCE), Ok(true));
    holder.join().unwrap();
    waiter.join().unwrap();
}

#[test]
fn a_start_for_another_folder_does_not_wait() {
    // TEST_POINT: a slow start of one repository must not hold back the others.
    let state = Repo::empty("windows-two-turns");
    let (release, holder) = hold_turn(state.path().to_path_buf(), "/one");
    assert!(wait_for_turn(state.path(), Path::new("/two")).is_ok());
    assert!(!holder.is_finished());
    release.send(()).unwrap();
    holder.join().unwrap();
}
