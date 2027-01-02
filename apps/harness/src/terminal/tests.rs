use std::path::Path;
use std::time::{Duration, Instant};

use flume::{Receiver, Sender};

use super::{Order, Terminal, Told};

const LIMIT: Duration = Duration::from_secs(20);
const KB: usize = 1024;

struct Seen {
    terminal: Terminal,
    told: Receiver<Told>,
    pieces: Receiver<Vec<u8>>,
    view: u32,
    said: String,
}

fn watch(terminal: &Terminal) -> Receiver<Vec<u8>> {
    let (send, pieces): (Sender<Vec<u8>>, _) = flume::unbounded();
    terminal.order(Order::Watch {
        cols: 80,
        rows: 24,
        send: Box::new(move |piece| send.send(piece).is_ok()),
    });
    pieces
}

fn start() -> Seen {
    let (tells, told) = flume::unbounded();
    let tell = move |what| drop(tells.send(what));
    let terminal = Terminal::spawn(Path::new("/private/tmp"), Box::new(tell)).expect("a shell");
    let pieces = watch(&terminal);
    let mut seen = Seen {
        terminal,
        told,
        pieces,
        view: 0,
        said: String::new(),
    };
    seen.types("PS1='ready> '; stty -echo; echo is $((40 + 2))\n");
    seen.until("is 42");
    seen
}

impl Seen {
    fn types(&self, text: &str) {
        self.terminal.order(Order::Input(text.into()));
    }

    fn takes(&mut self, piece: &[u8]) {
        let view = [piece[1], piece[2], piece[3], piece[4]];
        self.view = u32::from_le_bytes(view);
        if piece[0] == 1 {
            self.said.clear();
        }
        self.said += &String::from_utf8_lossy(&piece[5..]);
        self.terminal.order(Order::Taken {
            view: self.view,
            bytes: piece.len() - 5,
        });
    }

    fn until(&mut self, words: &str) {
        let end = Instant::now() + LIMIT;
        while !self.said.contains(words) {
            let piece = self.pieces.recv_deadline(end);
            let piece = piece.unwrap_or_else(|_| panic!("no {words:?} in {:?}", self.said));
            self.takes(&piece);
        }
    }
}

#[test]
fn a_shell_starts_in_its_folder_and_says_when_it_ends() {
    let mut seen = start();
    seen.types("pwd; echo $TERM $COLORTERM\n");
    seen.until("/private/tmp\r\nxterm-256color truecolor");
    seen.types("exit\n");
    assert_eq!(seen.told.recv_timeout(LIMIT), Ok(Told::Ended));
}

#[test]
fn a_folder_that_is_missing_is_named() {
    let missing = Path::new("/harness-test-no-such-folder");
    let told = Terminal::spawn(missing, Box::new(drop)).err();
    assert_eq!(
        told.expect("a problem").to_string(),
        "the folder /harness-test-no-such-folder is missing"
    );
}

#[test]
fn a_shell_that_talks_without_end_waits_for_the_window() {
    let mut seen = start();
    seen.types("yes\n");
    let mut given = Vec::new();
    while let Ok(piece) = seen.pieces.recv_timeout(Duration::from_millis(500)) {
        given.push(piece);
    }
    let size: usize = given.iter().map(|piece| piece.len() - 5).sum();
    assert!((256 * KB..400 * KB).contains(&size), "{size} bytes");

    for piece in given {
        seen.takes(&piece);
    }
    seen.types("\u{3}");
    seen.types("echo over $((40 + 3))\n");
    seen.until("over 43");
}

#[test]
fn a_window_that_comes_later_gets_every_line_that_is_kept() {
    let mut seen = start();
    seen.terminal.order(Order::Unwatch);
    seen.types("seq 12000; echo all $((40 + 4))\n");
    seen.pieces = watch(&seen.terminal);
    seen.until("all 44");
    seen.pieces = watch(&seen.terminal);
    seen.said.clear();
    seen.until("\r\n12000\r\nall 44");
    let lines: Vec<&str> = seen.said.lines().collect();
    assert!((10_000..=10_024).contains(&lines.len()), "{}", lines.len());
}

#[test]
fn a_program_copies_and_is_answered_once() {
    let mut seen = start();
    seen.types("printf '\\033]52;c;aGVsbG8=\\a'\n");
    assert_eq!(
        seen.told.recv_timeout(LIMIT),
        Ok(Told::Copy("hello".into()))
    );
    seen.said.clear();
    seen.types("stty raw; printf '\\033[6n'; dd bs=1 count=6 2>/dev/null | od -c; stty sane\n");
    seen.until("R");
    assert_eq!(seen.said.matches("033").count(), 1, "{:?}", seen.said);
}
