use std::sync::Arc;

use crate::link::threads::Dialog;
use crate::store::groups::NameProblem;
use crate::store::record::{GroupId, Record, Saved};
use crate::thread::cited_message;

pub const DRAFT: &str = "New thread";
pub const UNTITLED: &str = "Untitled thread";
pub const TITLE_LENGTH: usize = 80;
pub const NO_NAME: &str = "Enter a name.";
const LONG_NAME: &str = "A name has at most 80 characters.";

pub fn first_line(message: &str) -> Option<String> {
    let cited = cited_message::parse(message);
    let text = cited.as_ref().map_or(message, |(_, text)| text.as_str());
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    Some(line.chars().take(TITLE_LENGTH).collect())
}

pub fn given_name(typed: &str) -> Result<String, &'static str> {
    let words: Vec<&str> = typed.split_whitespace().collect();
    let name = words.join(" ");
    if name.is_empty() {
        return Err(NO_NAME);
    }
    if name.chars().count() > TITLE_LENGTH {
        return Err(LONG_NAME);
    }
    Ok(name)
}

pub fn title_of(record: &Record) -> Arc<str> {
    let title = record.title.as_deref().map(str::trim).unwrap_or_default();
    match (title, record.started) {
        ("", true) => UNTITLED.into(),
        ("", false) => DRAFT.into(),
        (title, _) => title.replace('\n', " ").into(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Naming {
    Thread,
    NewGroup,
    Group(GroupId),
}

impl Naming {
    fn title(self) -> &'static str {
        match self {
            Naming::Thread => "Rename thread",
            Naming::NewGroup => "New group",
            Naming::Group(_) => "Rename group",
        }
    }

    fn confirm(self) -> &'static str {
        match self {
            Naming::NewGroup => "Create",
            Naming::Thread | Naming::Group(_) => "Rename",
        }
    }

    pub fn dialog(self, number: u32, text: &str, problem: Option<String>) -> Dialog {
        Dialog::Name {
            number,
            title: self.title().to_string(),
            text: text.to_string(),
            confirm: self.confirm().to_string(),
            problem,
        }
    }

    pub fn checked_group(self, typed: &str, saved: &Saved) -> Result<String, String> {
        let own = match self {
            Naming::Group(own) => Some(own),
            Naming::Thread | Naming::NewGroup => None,
        };
        saved
            .check_name(typed, own)
            .map_err(|problem| match problem {
                NameProblem::Empty => NO_NAME.to_string(),
                NameProblem::Taken => format!("There is already a group called {}.", typed.trim()),
            })
    }
}

pub fn checked_name(typed: &str, before: &str) -> Result<String, &'static str> {
    if typed == before && !typed.trim().is_empty() {
        return Ok(before.to_string());
    }
    given_name(typed)
}
