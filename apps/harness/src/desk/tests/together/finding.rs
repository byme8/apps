use crate::desk::tests::{MAIN, Room};
use crate::link::around::together::Finding;
use crate::link::intent::{Intent, Walk};

impl Room {
    fn finds(&mut self, text: &str) -> Vec<String> {
        let text = text.to_string();
        self.does(Intent::Search { text });
        self.shown()
    }

    fn finding(&mut self) -> Finding {
        self.desk.refresh_list();
        let window = self.desk.window(MAIN).expect("the window");
        self.desk.together_of(window).finding
    }

    fn turns(&mut self, is_shown: bool) {
        self.does(Intent::ShowSettled { is_shown });
    }
}

fn grouped() -> Room {
    Room::made(5, |saved| {
        super::put_below(saved, 1, [2]);
        super::grouped(saved, "Release", &[1]);
        saved.groups[0].collapsed = true;
        saved.threads[1].title = Some("Fix the exporter".to_string());
        saved.threads[2].folder = "/work/other".into();
        saved.settle(&[crate::thread::ThreadId(5)]);
    })
}

#[test]
fn a_search_holds_every_word_and_finds_flat_in_closed_groups() {
    let mut room = grouped();
    let all = room.shown();
    assert_eq!(room.finds("  RELEASE exporter "), ["g:6", "t:2"]);
    assert_eq!(room.finds("other"), ["f:/work/other", "t:3"]);
    assert_eq!(room.finds("fake agent exporter"), ["g:6", "t:2"]);
    assert!(room.finds("exporter nobody").is_empty());
    assert_eq!(room.finds(" "), all);
}

#[test]
fn a_settled_thread_is_found_only_in_the_settled_view() {
    let mut room = grouped();
    assert!(room.finds("Thread 5").is_empty());
    assert_eq!(
        (room.finding().settled, room.finding().is_settled),
        (1, false)
    );
    room.turns(true);
    assert_eq!(room.finding().search, "");
    assert_eq!(room.shown(), ["t:5"]);
    assert!(room.finds("exporter").is_empty());
    assert_eq!(room.finds("5"), ["t:5"]);
    room.turns(true);
    assert_eq!(room.finding().search, "5");
    room.turns(false);
    assert_eq!(room.finding().search, "");
    assert!(!room.threads().contains(&5));
}

#[test]
fn a_search_makes_no_new_list_of_all_threads() {
    let mut room = grouped();
    room.shown();
    let made = room.desk.listing.made;
    room.finds("exporter");
    room.turns(true);
    assert_eq!(room.desk.listing.made, made);
}

#[test]
fn walking_goes_through_what_is_shown() {
    let mut room = grouped();
    room.goes_to(4);
    room.finds("other");
    room.does(Intent::Walk { to: Walk::Next });
    assert_eq!(room.open(), Some(3));
}

#[test]
fn the_search_is_gone_after_a_restart() {
    let mut room = grouped();
    room.finds("other");
    let mut room = room.restart();
    assert_eq!(room.finding().search, "");
    assert!(room.threads().contains(&4));
}
