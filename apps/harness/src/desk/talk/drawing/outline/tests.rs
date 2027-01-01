use std::collections::BTreeSet;
use std::sync::Arc;

use serde_json::json;

use super::Outline;
use crate::link::change::Shape;
use crate::thread::transcript::Transcript;
use crate::thread::transcript::page::Page;

const STEPS: usize = 4_000;
const LONGEST: u64 = 60;

struct Numbers(u64);

impl Numbers {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % limit
    }
}

#[derive(Default)]
struct Scene {
    transcript: Transcript,
    asked: BTreeSet<String>,
    reserved: Vec<u64>,
    outline: Outline,
    seen: u64,
}

fn whole(scene: &Scene, is_working: bool) -> Shape {
    let mut outline = Outline::default();
    let entries = scene.transcript.entries();
    let is_asked = |tool: &str| scene.asked.contains(tool);
    outline.follow(entries, Some(0), is_working, is_asked);
    outline.finish();
    Shape::clone(outline.shape())
}

impl Scene {
    fn tool(&mut self, id: u64, status: &str) {
        let data = json!({ "id": id.to_string(), "kind": "execute", "status": status });
        let update = json!({ "event": "tool", "data": data });
        self.transcript
            .take(serde_json::from_value(update).expect("a tool"));
    }

    fn says(&mut self, message: Option<u64>) {
        let message = message.map(|id| id.to_string());
        let data = json!({ "messageId": message, "text": "Next." });
        let update = json!({ "event": "text", "data": data });
        self.transcript
            .take(serde_json::from_value(update).expect("a text"));
    }

    fn step(&mut self, numbers: &mut Numbers) {
        let one = numbers.below(self.transcript.last() + 2);
        match numbers.below(12) {
            0..=3 => self.tool(self.transcript.last() + 100, "completed"),
            4 => {
                let status = ["failed", "inProgress"][numbers.below(2) as usize];
                self.tool(one + 100, status);
            }
            5 => self.tool(one + 100, "completed"),
            6 => self.says(Some(one)),
            7 => self.transcript.ask("Go on.".to_string()),
            8 => self.transcript.withdraw_note(one),
            9 => {
                let id = (one + 100).to_string();
                if !self.asked.remove(&id) {
                    self.asked.insert(id.clone());
                }
                self.transcript.touch_tool(&id);
            }
            10 => self.reserved.push(self.transcript.reserve()),
            _ => {
                if let Some(key) = self.reserved.pop() {
                    let page = Page {
                        title: String::new(),
                        height: 1,
                        source: None,
                    };
                    self.transcript.show_page(key, page);
                }
            }
        }
    }

    fn follow(&mut self, is_working: bool) {
        let changed = self.transcript.changes().since(self.seen);
        let entries = self.transcript.entries();
        let is_asked = |tool: &str| self.asked.contains(tool);
        self.outline.follow(entries, changed, is_working, is_asked);
        self.seen = self.transcript.changes().revision();
        self.outline.finish();
    }
}

#[test]
fn following_the_changes_gives_the_shape_of_the_whole() {
    let mut numbers = Numbers(0x9E37_79B9_7F4A_7C15);
    let mut scene = Scene::default();
    let mut runs = 0;
    for step in 0..STEPS {
        for _ in 0..=numbers.below(3) {
            scene.step(&mut numbers);
        }
        let is_working = numbers.below(2) == 0;
        scene.follow(is_working);
        let shape = whole(&scene, is_working);
        assert_eq!(**scene.outline.shape(), shape, "after step {step}");
        runs += shape.runs.len();
        if scene.transcript.entries().len() as u64 > LONGEST {
            scene = Scene::default();
        }
    }
    assert!(runs > STEPS);
}

#[test]
fn only_the_last_reply_of_a_turn_that_is_over_ends_it() {
    let mut scene = Scene::default();
    scene.transcript.ask("Go on.".to_string());
    scene.says(None);
    scene.tool(1, "completed");
    scene.says(None);
    scene.transcript.ask("Go on.".to_string());
    scene.says(None);
    scene.tool(2, "completed");
    assert_eq!(whole(&scene, false).ends, [4, 6]);
    assert_eq!(whole(&scene, true).ends, [4]);
}

#[test]
fn only_what_changed_is_looked_at_again() {
    let mut scene = Scene::default();
    for id in 0..500 {
        scene.tool(id, "completed");
        scene.says(None);
    }
    scene.follow(true);
    let first = scene.outline.looked_at;
    scene.follow(true);
    assert_eq!(scene.outline.looked_at, first);
    let shape = scene.outline.shape().clone();
    for _ in 0..10 {
        scene.says(None);
        scene.follow(true);
    }
    assert_eq!(scene.outline.looked_at, first + 10);
    assert!(Arc::ptr_eq(scene.outline.shape(), &shape));
}
