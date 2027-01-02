pub mod around;
pub mod board;
mod bodies;
pub mod composing;
pub mod console;
pub mod conversation;
pub mod further;
mod list;
mod numbered;
mod only;
pub mod outlets;
pub mod parts;
pub mod together;

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use super::body::Body;
use super::change::{Appearance, Batch, Change, Row, Shape};
use super::scope::Scope;
use super::standing::{Composed, Standing};
use super::threads::{Dialog, Folder, Head, ListEntry, Note};
use crate::harness::names::Names;
use crate::thread::transcript;
use crate::thread::transcript::changes::Changes;
use numbered::Numbered;
use parts::Parts;

pub type Send = Box<dyn Fn(Batch) -> bool + std::marker::Send>;

pub struct Look<'a> {
    pub appearance: Appearance,
    pub sidebar_width: u32,
    pub folders: &'a [Folder],
    pub is_listed: bool,
    pub list: &'a [ListEntry],
    pub names: &'a Arc<Names>,
    pub note: Option<&'a Note>,
    pub dialog: Option<&'a Dialog>,
    pub parts: &'a Parts,
    pub head: Option<&'a Head>,
    pub standing: &'a Standing,
    pub composed: &'a Composed,
    pub scope: Option<&'a Scope>,
    pub entries: &'a [transcript::Entry],
    pub changes: &'a Changes,
    pub shape: &'a Arc<Shape>,
    pub draw: &'a dyn Fn(&transcript::Entry) -> Row,
    pub drawn: &'a dyn Fn(u64) -> u64,
    pub bodies: &'a BTreeMap<u64, Arc<Body>>,
}

pub struct Outlet {
    numbered: Numbered,
    parts: parts::Sent,
    list: list::Sent,
    conversation: conversation::Sent,
}

impl Outlet {
    pub fn new(send: Send) -> Self {
        Self {
            numbered: Numbered::new(send),
            parts: parts::Sent::default(),
            list: list::Sent::default(),
            conversation: conversation::Sent::default(),
        }
    }

    pub fn show_all_again(&mut self) {
        self.numbered.show_all_again();
    }

    pub fn show(&mut self, look: &Look) -> bool {
        let whole = self.numbered.takes_whole();
        if whole {
            self.list = list::Sent::default();
            self.parts = parts::Sent::default();
            self.conversation = conversation::Sent::default();
        }
        let mut changes = self.list.changes(look);
        changes.extend(self.parts.changes(look.parts));
        changes.extend(self.conversation.changes(look));
        changes.is_empty() || self.numbered.batch(whole, changes)
    }

    pub fn body_due(&self) -> Option<Duration> {
        self.conversation.body_due()
    }

    pub fn flush(&mut self, number: u32) -> bool {
        self.numbered.batch(false, vec![Change::Flush { number }])
    }
}
