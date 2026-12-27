use gpui::SharedString;

use super::super::Sidebar;
use super::super::model::{Row, Section, SectionKey};
use super::folding::parent_in;
use crate::store::record::GroupId;
use crate::store::tree::Place;
use crate::thread::ThreadId;

pub struct OfferedParent {
    pub id: ThreadId,
    pub title: SharedString,
    pub section: SharedString,
}

struct Standing<'a> {
    section: &'a Section,
    at: usize,
}

impl<'a> Standing<'a> {
    fn row(&self) -> &'a Row {
        &self.section.rows[self.at]
    }

    fn with_below(&self) -> &'a [Row] {
        &self.section.rows[self.at..=self.at + self.row().below]
    }

    fn can_go_under(&self, target: &Row) -> bool {
        let is_parent = parent_in(self.section, self.at) == Some(target.id);
        let is_taken = self.with_below().iter().any(|row| row.id == target.id);
        !(target.is_draft || is_parent || is_taken)
    }

    fn group(&self) -> Option<GroupId> {
        match self.section.key {
            SectionKey::Group(group) => Some(group),
            SectionKey::Folder(_) | SectionKey::Settled => None,
        }
    }

    fn is_below(&self) -> bool {
        self.row().level > 0
    }
}

impl Sidebar {
    fn list_with(&self, id: ThreadId) -> &[Section] {
        let mut rows = self.listed.iter().flat_map(|section| &section.rows);
        if rows.any(|row| row.id == id) {
            &self.listed
        } else {
            &self.unlisted
        }
    }

    fn standing(&self, id: ThreadId) -> Option<Standing<'_>> {
        self.list_with(id).iter().find_map(|section| {
            let at = section.rows.iter().position(|row| row.id == id)?;
            Some(Standing { section, at })
        })
    }

    pub fn listed_row(&self, id: ThreadId) -> Option<&Row> {
        self.standing(id).map(|standing| standing.row())
    }

    pub fn has_settleable_below(&self, id: ThreadId) -> bool {
        self.standing(id).is_some_and(|standing| {
            let below = &standing.with_below()[1..];
            below
                .iter()
                .any(|row| !row.is_draft && !row.mark.is_active())
        })
    }

    pub fn listed_group(&self, id: ThreadId) -> Option<GroupId> {
        self.standing(id)?.group()
    }

    pub fn takes(&self, id: ThreadId, place: Place) -> bool {
        let Some(standing) = self.standing(id) else {
            return false;
        };
        match place {
            Place::Under(parent) => {
                let parent = self.listed_row(parent);
                parent.is_some_and(|parent| standing.can_go_under(parent))
            }
            Place::Group(group) => {
                let is_known = self.groups.iter().any(|known| known.id == group);
                is_known && (standing.is_below() || standing.group() != Some(group))
            }
            Place::Folder => standing.is_below() || standing.group().is_some(),
        }
    }

    pub fn place_of(&self, id: ThreadId, header: &SectionKey) -> Option<Place> {
        match header {
            SectionKey::Group(group) => Some(Place::Group(*group)),
            SectionKey::Folder(folder) => {
                let row = self.listed_row(id)?;
                (row.home == *folder).then_some(Place::Folder)
            }
            SectionKey::Settled => None,
        }
    }

    pub fn parents_for(&self, id: ThreadId) -> Vec<OfferedParent> {
        let Some(standing) = self.standing(id) else {
            return Vec::new();
        };
        let offered = |section: &Section, row: &Row| OfferedParent {
            id: row.id,
            title: row.title.clone(),
            section: section.name.clone(),
        };
        let sections = self.list_with(id).iter();
        let rows = sections.flat_map(|section| section.rows.iter().map(move |row| (section, row)));
        rows.filter(|(_, row)| standing.can_go_under(row))
            .map(|(section, row)| offered(section, row))
            .collect()
    }
}
