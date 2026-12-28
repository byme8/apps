use crate::desk::Note;
use crate::desk::tests::support::{ended, saved};
use crate::desk::tests::{LONGEST_WAIT, MAIN, Room};
use crate::link::intent::Intent;
use crate::repository::{Changes, Repository, WebPage};
use crate::server::event::Event;
use crate::store::tests::support::Scratch;
use crate::thread::ThreadId;

fn repository(files: usize) -> Repository {
    Repository {
        branch: "main".to_string(),
        changes: Changes {
            files,
            added: 12,
            removed: 3,
        },
        web: Some(WebPage {
            site: "GitHub".to_string(),
            url: "https://github.com/example/list".to_string(),
            is_github: true,
        }),
        git_app: None,
    }
}

impl Room {
    fn reads(&mut self) -> bool {
        self.desk.show();
        let is_reading = self.desk.is_reading_repository();
        while self.desk.is_reading_repository() {
            let note = self.notes.recv_timeout(LONGEST_WAIT);
            self.desk.take(note.expect("the repository"));
        }
        is_reading
    }

    fn sees_card(&mut self, is_seen: bool) {
        self.does(Intent::WatchDetails { is_seen });
    }
}

#[test]
fn the_repository_is_read_for_a_card_that_is_seen_after_a_turn_and_on_activation() {
    let mut room = Room::with(1, Some(1));
    assert!(!room.reads());
    room.intend(Intent::WatchDetails { is_seen: true });
    assert!(room.reads());
    assert!(!room.reads());

    room.starts_turn("go");
    assert!(!room.reads());
    let update = serde_json::from_value(ended()).expect("the end of a turn");
    let thread = ThreadId(1);
    room.desk.route(Event::Update { thread, update });
    room.desk.hear_touched();
    assert!(room.reads());

    room.desk.activated(MAIN, false);
    assert!(!room.reads());
    room.desk.activated(MAIN, true);
    assert!(room.reads());

    room.sees_card(false);
    room.reads();
    room.starts_turn("on");
    room.hears(1, ended());
    assert!(!room.reads());
    room.desk.activated(MAIN, true);
    assert!(!room.reads());
    room.intend(Intent::WatchDetails { is_seen: true });
    assert!(room.reads());
}

#[test]
fn what_was_read_for_a_folder_that_is_left_is_dropped() {
    let scratch = Scratch::new();
    let mut start = saved(&scratch, 2, Some(1));
    start.threads[1].folder = scratch.file("other");
    let (first, second) = (
        start.threads[0].folder.clone(),
        start.threads[1].folder.clone(),
    );
    let mut room = Room::keeping(scratch, start);
    room.sees_card(true);
    room.reads();
    room.desk.take(Note::Repository {
        folder: first.clone(),
        repository: Some(repository(2)),
    });
    let repo = room.details().repo.expect("a repository");
    assert_eq!((repo.files, repo.added, repo.removed), (2, 12, 3));
    assert!(!repo.opens_git);
    assert!(repo.web.is_some_and(|web| web.is_github));

    room.goes_to(2);
    room.reads();
    assert_eq!(room.details().repo, None);
    room.desk.take(Note::Repository {
        folder: first,
        repository: Some(repository(2)),
    });
    assert_eq!(room.details().repo, None);
    room.desk.take(Note::Repository {
        folder: second,
        repository: Some(repository(1)),
    });
    assert_eq!(room.details().repo.map(|repo| repo.files), Some(1));
}
