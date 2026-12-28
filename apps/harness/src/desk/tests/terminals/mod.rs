use std::fs;
use std::time::Instant;

use super::{LONGEST_WAIT, MAIN, Room};
use crate::desk::{Note, Watch};
use crate::link::beside::terminal::{TerminalAct, TerminalPanel};
use crate::link::intent::Intent;
use crate::terminal::Told;
use crate::thread::ThreadId;

impl Room {
    fn at_terminal(&mut self, thread: u64, act: TerminalAct) {
        self.does(Intent::Terminal { thread, act });
    }

    fn types_in_shell(&mut self, thread: u64, text: &str) {
        let text = text.to_string();
        let is_binary = false;
        self.at_terminal(thread, TerminalAct::Type { text, is_binary });
    }

    fn panel(&self) -> Option<TerminalPanel> {
        self.desk.panel_of(self.desk.window(MAIN)?)
    }

    fn has_shell(&self, thread: u64) -> bool {
        self.desk.has_terminal(ThreadId(thread))
    }

    fn until_shell_ends(&mut self, thread: u64) {
        let end = Instant::now() + LONGEST_WAIT;
        while self.has_shell(thread) {
            let note = self.notes.recv_deadline(end);
            self.desk.take(note.expect("the shell ends"));
        }
        self.pump();
    }

    fn with_folder(threads: u64) -> Self {
        let room = Self::with(threads, Some(1));
        fs::create_dir_all(room.scratch.file("project")).expect("the folder of the threads");
        room
    }
}

#[test]
fn each_thread_has_a_shell_of_its_own_that_runs_on_when_hidden() {
    let mut room = Room::with_folder(2);
    room.at_terminal(1, TerminalAct::Open);
    assert_eq!(room.panel(), Some(TerminalPanel { thread: 1, run: 1 }));

    room.goes_to(2);
    assert_eq!(room.panel(), None);
    room.at_terminal(2, TerminalAct::Open);
    assert_eq!(room.panel(), Some(TerminalPanel { thread: 2, run: 2 }));

    room.goes_to(1);
    room.at_terminal(1, TerminalAct::Hide);
    assert_eq!(room.panel(), None);
    assert!(room.has_shell(1));
    room.at_terminal(1, TerminalAct::Open);
    assert_eq!(room.panel(), Some(TerminalPanel { thread: 1, run: 1 }));
}

#[test]
fn a_shell_that_ends_closes_its_panel_and_the_next_one_is_new() {
    let mut room = Room::with_folder(1);
    room.at_terminal(1, TerminalAct::Open);
    room.types_in_shell(1, "exit\n");
    room.until_shell_ends(1);
    assert_eq!(room.panel(), None);

    room.at_terminal(1, TerminalAct::Open);
    let (thread, run, told) = (ThreadId(1), 1, Told::Ended);
    room.note(Note::Terminal { thread, run, told });
    assert_eq!(room.panel(), Some(TerminalPanel { thread: 1, run: 2 }));
}

#[test]
fn a_missing_folder_is_told_until_it_is_hidden() {
    let mut room = Room::with(1, Some(1));
    let folder = room.scratch.file("project");
    room.at_terminal(1, TerminalAct::Open);

    let note = room.desk.note().expect("a note");
    let missing = format!("the folder {} is missing", folder.display());
    assert_eq!(
        note.text,
        format!("Could not start the terminal: {missing}")
    );
    assert!(note.is_failure && note.can_hide);
    assert_eq!(room.panel(), None);
    room.does(Intent::HideNote);
    assert_eq!(room.desk.note(), None);

    room.at_terminal(1, TerminalAct::Open);
    fs::create_dir_all(folder).expect("the folder");
    room.at_terminal(1, TerminalAct::Open);
    assert_eq!(room.desk.note(), None);
}

#[test]
fn removing_a_thread_ends_its_shell_without_a_question() {
    let mut room = Room::with_folder(2);
    room.at_terminal(1, TerminalAct::Open);
    room.does(Intent::Remove { thread: 1 });
    assert_eq!(room.dialog(), None);
    assert!(room.record(1).is_none());
    assert!(!room.has_shell(1));
}

#[test]
fn a_draft_with_a_shell_is_kept_until_the_shell_ends() {
    let mut room = Room::with_folder(1);
    let folder = room.scratch.file("project").display().to_string();
    room.does(Intent::New {
        folder: Some(folder),
    });
    let draft = room.thread();
    assert_ne!(draft, 1);
    room.at_terminal(draft, TerminalAct::Open);
    room.goes_to(1);
    assert!(room.record(draft).is_some());

    room.types_in_shell(draft, "exit\n");
    room.until_shell_ends(draft);
    assert!(room.record(draft).is_none());
}

#[test]
fn a_height_is_that_of_every_thread_and_quitting_ends_every_shell() {
    let mut room = Room::with_folder(2);
    room.does(Intent::TerminalHeight { height: 300 });
    room.at_terminal(1, TerminalAct::Open);
    room.goes_to(2);
    assert_eq!(room.desk.terminal_height(), Some(300));

    room.desk.end_terminals();
    assert!(!room.has_shell(1));
}

#[test]
fn a_viewer_stays_until_another_thread_is_shown() {
    let mut room = Room::with_folder(2);
    room.at_terminal(1, TerminalAct::Open);
    let watch = Watch {
        thread: ThreadId(1),
        cols: 80,
        rows: 24,
    };
    let (window, send) = (MAIN, Box::new(|_| true));
    room.note(Note::WatchTerminal {
        window,
        watch,
        send,
    });
    let watched = |room: &Room| room.desk.watched_terminal(MAIN);
    assert_eq!(watched(&room), Some(ThreadId(1)));
    room.goes_to(1);
    assert_eq!(watched(&room), Some(ThreadId(1)));
    room.desk.open(MAIN, ThreadId(2));
    room.desk.open(MAIN, ThreadId(1));
    room.desk.show();
    assert_eq!(watched(&room), Some(ThreadId(1)));
    room.goes_to(2);
    room.desk.show();
    assert_eq!(watched(&room), None);
}

#[test]
fn a_viewer_leaves_with_the_thread_of_its_window() {
    let mut room = Room::with_folder(1);
    room.at_terminal(1, TerminalAct::Open);
    let watch = Watch {
        thread: ThreadId(1),
        cols: 80,
        rows: 24,
    };
    room.note(Note::WatchTerminal {
        window: MAIN,
        watch,
        send: Box::new(|_| true),
    });
    room.desk.close_window_thread(MAIN);
    room.desk.show();
    assert_eq!(room.desk.watched_terminal(MAIN), None);
}
