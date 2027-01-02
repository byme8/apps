use std::path::PathBuf;

use crate::link::scope::Scope;
use crate::thread::pins::same_name;

const MOST: usize = 50;

#[derive(Clone, Debug)]
pub struct PinName(pub String);

impl PartialEq for PinName {
    fn eq(&self, other: &Self) -> bool {
        same_name(&self.0) == same_name(&other.0)
    }
}

impl Eq for PinName {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    Context { scope: Scope, entry: u64 },
    File { path: PathBuf },
    Page { name: PinName },
    Note { name: PinName },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub number: u32,
    pub what: What,
}

#[derive(Debug, Default)]
pub struct Trail {
    steps: Vec<Step>,
    at: usize,
}

impl Trail {
    pub fn shown(&self) -> Option<&Step> {
        self.steps.get(self.at)
    }

    pub fn open(&mut self, step: Step) {
        if self.shown().is_some_and(|shown| shown.what == step.what) {
            return;
        }
        self.steps.truncate(self.at + 1);
        self.steps.push(step);
        let left = self.steps.len().saturating_sub(MOST);
        self.steps.drain(..left);
        self.at = self.steps.len() - 1;
    }

    pub fn can_go_back(&self) -> bool {
        self.at > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.at + 1 < self.steps.len()
    }

    pub fn go_back(&mut self) {
        self.at = self.at.saturating_sub(1);
    }

    pub fn go_forward(&mut self) {
        if self.can_go_forward() {
            self.at += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(number: u32, name: &str) -> Step {
        let path = PathBuf::from(name);
        let what = What::File { path };
        Step { number, what }
    }

    fn trail(names: &[&str]) -> Trail {
        let mut trail = Trail::default();
        for (number, name) in (1..).zip(names) {
            trail.open(file(number, name));
        }
        trail
    }

    fn number(trail: &Trail) -> u32 {
        trail.shown().expect("a step").number
    }

    fn numbers(trail: &Trail) -> Vec<u32> {
        trail.steps.iter().map(|step| step.number).collect()
    }

    #[test]
    fn what_is_shown_already_adds_no_step() {
        let mut trail = trail(&["a", "a", "b"]);
        assert_eq!(numbers(&trail), [1, 3]);
        trail.open(file(4, "a"));
        assert_eq!(numbers(&trail), [1, 3, 4]);
        trail.go_back();
        trail.open(file(5, "b"));
        assert_eq!((numbers(&trail), number(&trail)), (vec![1, 3, 4], 3));
    }

    #[test]
    fn opening_from_the_middle_drops_what_came_after() {
        let mut trail = trail(&["a", "b", "c"]);
        trail.go_back();
        trail.go_back();
        trail.open(file(4, "d"));
        assert_eq!(numbers(&trail), [1, 4]);
        assert!(trail.can_go_back() && !trail.can_go_forward());
    }

    #[test]
    fn back_and_forward_stop_at_the_ends() {
        let mut empty = Trail::default();
        empty.go_back();
        empty.go_forward();
        assert_eq!(empty.shown(), None);
        assert!(!empty.can_go_back() && !empty.can_go_forward());

        let mut trail = trail(&["a", "b"]);
        trail.go_forward();
        assert_eq!(number(&trail), 2);
        trail.go_back();
        assert!(!trail.can_go_back() && trail.can_go_forward());
        trail.go_back();
        assert_eq!(number(&trail), 1);
        trail.go_forward();
        assert_eq!(number(&trail), 2);
    }

    #[test]
    fn the_last_fifty_steps_are_kept() {
        let names: Vec<String> = (0..60).map(|name| name.to_string()).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let trail = trail(&names);
        assert_eq!(numbers(&trail), (11..=60).collect::<Vec<u32>>());
        assert_eq!(number(&trail), 60);
    }
}
