use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::thread::sleep;

use serde_json::json;

use super::Sent;
use crate::link::body::{Body, Part};
use crate::link::change::{Appearance, Change, Shape};
use crate::link::outlet::Look;
use crate::link::outlet::bodies::BETWEEN_GROWTHS;
use crate::link::outlet::parts::Parts;
use crate::link::scope::Scope;
use crate::link::shown::{Beside, row};
use crate::link::standing::{Composed, Standing};
use crate::thread::transcript::Transcript;
use crate::thread::transcript::changes::Changes;

struct Scene {
    transcript: Transcript,
    bodies: BTreeMap<u64, Arc<Body>>,
    changes: Changes,
    shape: Arc<Shape>,
    drawn: Cell<u64>,
    scope: Scope,
    sent: Sent,
}

fn body(text: &str, language: Option<&str>) -> Arc<Body> {
    Arc::new(Body {
        command: Some("ls".to_string()),
        paths: Vec::new(),
        fields: None,
        script: None,
        parts: vec![Part::Text {
            text: text.to_string(),
            language: language.map(str::to_string),
            is_cut: false,
        }],
    })
}

impl Scene {
    fn new() -> Self {
        let mut scene = Self {
            transcript: Transcript::default(),
            bodies: BTreeMap::new(),
            changes: Changes::default(),
            shape: Arc::default(),
            drawn: Cell::new(0),
            scope: Scope {
                thread: 1,
                sub_agent: None,
            },
            sent: Sent::default(),
        };
        scene.adds("a");
        scene.changes();
        scene
    }

    fn adds(&mut self, id: &str) -> u64 {
        let update = json!({ "event": "tool", "data": { "id": id, "title": id } });
        let update = serde_json::from_value(update).expect("a tool call");
        self.transcript.take(update);
        self.changes.note(self.transcript.last())
    }

    fn changes(&mut self) -> Vec<Change> {
        self.sent.changes(&Look {
            appearance: Appearance::System,
            sidebar_width: 256,
            folders: &[],
            is_listed: true,
            list: &[],
            names: &Arc::default(),
            note: None,
            dialog: None,
            parts: &Parts::default(),
            head: None,
            standing: &Standing::default(),
            composed: &Composed::default(),
            scope: Some(&self.scope),
            entries: self.transcript.entries(),
            changes: &self.changes,
            shape: &self.shape,
            draw: &|entry| row(&entry.content, Beside::default()),
            drawn: &|_| self.drawn.get(),
            bodies: &self.bodies,
        })
    }

    fn texts(&mut self) -> Vec<String> {
        let bodies = self.changes().into_iter().map(|change| match change {
            Change::Body { body, .. } => match body.parts.into_iter().next() {
                Some(Part::Text { text, .. }) => text,
                _ => panic!("a text"),
            },
            _ => panic!("only bodies"),
        });
        bodies.collect()
    }
}

#[test]
fn a_body_is_sent_again_only_when_it_is_another_one() {
    let mut scene = Scene::new();
    scene.bodies.insert(1, body("one", None));
    assert_eq!(scene.texts(), ["one"]);
    assert_eq!(scene.changes(), []);

    scene.bodies.insert(1, body("two", None));
    assert_eq!(scene.texts(), ["two"]);

    scene.bodies.clear();
    assert_eq!(scene.changes(), []);
    scene.bodies.insert(1, body("two", None));
    assert_eq!(scene.texts(), ["two"]);
}

#[test]
fn a_long_conversation_is_not_looked_through_for_what_changed_at_its_end() {
    let mut scene = Scene::new();
    for id in 0..500 {
        scene.adds(&id.to_string());
    }
    assert_eq!(scene.changes().len(), 501);
    let first = scene.sent.looked_at;
    assert_eq!(scene.changes(), []);
    assert_eq!(scene.sent.looked_at, first);
    scene.adds("last");
    assert_eq!(scene.changes().len(), 2);
    assert_eq!(scene.sent.looked_at, first + 1);
}

#[test]
fn a_body_that_only_grows_waits_and_its_last_part_still_comes() {
    let mut scene = Scene::new();
    scene.bodies.insert(1, body("one", None));
    assert_eq!(scene.texts(), ["one"]);
    assert_eq!(scene.sent.body_due(), None);

    scene.bodies.insert(1, body("one, two", None));
    assert_eq!(scene.changes(), []);
    scene.bodies.insert(1, body("one, two, three", None));
    assert_eq!(scene.changes(), []);
    let due = scene.sent.body_due().expect("a time to send the rest");
    assert!(due <= BETWEEN_GROWTHS);

    sleep(due);
    assert_eq!(scene.texts(), ["one, two, three"]);
    assert_eq!(scene.sent.body_due(), None);

    scene
        .bodies
        .insert(1, body("one, two, three", Some("rust")));
    assert_eq!(scene.texts().len(), 1);
}

#[test]
fn a_row_is_drawn_again_for_counts_that_come_without_a_revision() {
    let mut scene = Scene::new();
    assert_eq!(scene.changes(), []);
    scene.drawn.set(1);
    scene.changes.note(1);
    assert!(matches!(scene.changes()[..], [Change::Entry { .. }]));
    assert_eq!(scene.changes(), []);
}

#[test]
fn the_shape_comes_after_the_order_and_before_the_bodies() {
    let mut scene = Scene::new();
    let key = scene.adds("b");
    scene.shape = Arc::new(Shape {
        ends: vec![key],
        ..Shape::default()
    });
    scene.bodies.insert(key, body("one", None));
    assert!(matches!(
        scene.changes()[..],
        [
            Change::Entry { .. },
            Change::Order { .. },
            Change::Shape { .. },
            Change::Body { .. }
        ]
    ));
}

#[test]
fn another_thread_gets_its_bodies_though_they_are_the_same() {
    let mut scene = Scene::new();
    scene.bodies.insert(1, body("one", None));
    scene.changes();
    scene.scope.thread = 2;
    let changes = scene.changes();
    assert!(matches!(
        changes[..],
        [
            Change::Head { .. },
            Change::Standing { .. },
            Change::Composed { .. },
            Change::Picture { .. },
            Change::Shape { .. },
            Change::Body { .. }
        ]
    ));
}
