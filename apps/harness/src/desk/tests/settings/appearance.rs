use std::fs;
use std::path::{Path, PathBuf};

use super::super::Room;
use crate::desk::appearance::Follower;
use crate::desk::timers::Purpose;
use crate::link::beside::settings::SettingsAct;
use crate::link::change::Appearance;

const FILE: &str = "shared/appearance.txt";

fn following(forced: Option<Appearance>) -> (Room, PathBuf) {
    let mut room = Room::new();
    let file = room.scratch.file(FILE);
    room.desk.follower = Follower::of(Some(file.clone()), forced);
    room.desk.follow_appearance();
    (room, file)
}

fn written(file: &Path) -> Option<String> {
    fs::read_to_string(file).ok()
}

impl Room {
    fn chooses(&mut self, appearance: Appearance) {
        self.sets(SettingsAct::Appearance { appearance });
    }

    fn chosen(&self) -> Appearance {
        self.settings().appearance.chosen
    }

    fn looks_again(&mut self) {
        self.is_due(Purpose::Appearance);
    }
}

#[test]
fn a_choice_is_written_for_every_app_as_one_word() {
    let (mut room, file) = following(None);
    assert_eq!(room.chosen(), Appearance::System);
    assert_eq!(written(&file), None);

    room.chooses(Appearance::Dark);
    assert_eq!(room.chosen(), Appearance::Dark);
    assert_eq!(written(&file).as_deref(), Some("dark"));
    let folder = fs::read_dir(file.parent().expect("a folder")).expect("its files");
    assert_eq!(folder.count(), 1);
}

#[test]
fn a_choice_of_another_app_is_followed() {
    let (mut room, file) = following(None);
    room.chooses(Appearance::Dark);
    fs::write(&file, " Light\n").expect("another app writes");
    room.looks_again();
    assert_eq!(room.chosen(), Appearance::Light);

    fs::remove_file(&file).expect("the file goes");
    room.looks_again();
    assert_eq!(room.chosen(), Appearance::System);
}

#[test]
fn a_choice_that_cannot_be_saved_is_worn_and_says_so() {
    let (mut room, file) = following(None);
    let folder = file.parent().expect("a folder");
    fs::write(folder, "in the way").expect("a file where the folder should be");
    room.chooses(Appearance::Dark);
    room.looks_again();

    let theme = room.settings().appearance;
    assert_eq!(theme.chosen, Appearance::Dark);
    let problem = theme.problem.expect("a problem");
    assert!(problem.starts_with("Theme not saved: "), "{problem}");

    fs::remove_file(folder).expect("the way is free");
    room.chooses(Appearance::Light);
    assert_eq!(room.settings().appearance.problem, None);
    assert_eq!(written(&file).as_deref(), Some("light"));
}

#[test]
fn a_forced_appearance_leaves_the_file_alone() {
    let (mut room, file) = following(Some(Appearance::Dark));
    assert!(room.settings().appearance.is_forced);
    assert_eq!(room.chosen(), Appearance::Dark);
    assert!(!room.desk.timers.has(Purpose::Appearance));

    room.chooses(Appearance::Light);
    assert_eq!(room.chosen(), Appearance::Light);
    assert_eq!(written(&file), None);
}
