use std::collections::HashSet;

use super::model::{Row, Section};
use crate::link::around::together::{GroupPlace, Parent, Reach};
use crate::store::record::{GroupId, GroupRecord};
use crate::store::tree::Place;
use crate::thread::ThreadId;

pub struct Standing<'a> {
    sections: &'a [Section],
    section: &'a Section,
    row: &'a Row,
    own: HashSet<ThreadId>,
}

pub fn place_in(sections: &[Section], id: ThreadId) -> Option<(&Section, usize)> {
    sections.iter().find_map(|section| {
        let at = section.rows.iter().position(|row| row.id == id)?;
        Some((section, at))
    })
}

impl<'a> Standing<'a> {
    pub fn of(sections: &'a [Section], id: ThreadId) -> Option<Self> {
        let (section, at) = place_in(sections, id)?;
        let row = &section.rows[at];
        let with_below = &section.rows[at..=at + row.below];
        Some(Self {
            sections,
            section,
            row,
            own: with_below.iter().map(|row| row.id).collect(),
        })
    }

    fn can_go_under(&self, target: &Row) -> bool {
        let is_parent = self.row.parent == Some(target.id);
        !(target.is_draft || is_parent || self.own.contains(&target.id))
    }

    fn is_below(&self) -> bool {
        self.row.parent.is_some()
    }

    fn can_go_to(&self, group: GroupId) -> bool {
        self.is_below() || self.section.group() != Some(group)
    }

    fn offered(&self) -> impl Iterator<Item = (&'a Section, &'a Row)> {
        let sections = self.sections.iter();
        let rows = sections.flat_map(|section| section.rows.iter().map(move |row| (section, row)));
        rows.filter(|(_, row)| self.can_go_under(row))
    }

    pub fn takes(&self, place: Place, groups: &[GroupRecord]) -> bool {
        match place {
            Place::Under(parent) => self.offered().any(|(_, row)| row.id == parent),
            Place::Group(group) => {
                let is_known = groups.iter().any(|known| known.id == group);
                is_known && self.can_go_to(group)
            }
            Place::Folder => self.is_below() || self.section.group().is_some(),
        }
    }

    pub fn parents(&self) -> Vec<Parent> {
        self.offered()
            .map(|(section, row)| Parent {
                thread: row.id.0,
                title: row.title.to_string(),
                section: section.name.to_string(),
            })
            .collect()
    }

    pub fn reach(&self, groups: &[GroupRecord]) -> Reach {
        let place = |group: &GroupRecord| GroupPlace {
            group: group.id.0,
            name: group.name.clone(),
            takes: self.can_go_to(group.id),
        };
        let has_folder = self.takes(Place::Folder, groups);
        Reach {
            thread: self.row.id.0,
            under: self.offered().map(|(_, row)| row.id.0).collect(),
            groups: groups.iter().map(place).collect(),
            folder: has_folder.then(|| self.row.home.display().to_string()),
        }
    }
}
