use super::record::{GroupId, GroupRecord, Saved};
use crate::thread::ThreadId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameProblem {
    Empty,
    Taken,
}

pub fn checked_name<'a>(
    name: &str,
    mut others: impl Iterator<Item = &'a str>,
) -> Result<String, NameProblem> {
    let name = name.trim();
    if name.is_empty() {
        return Err(NameProblem::Empty);
    }
    let wanted = name.to_lowercase();
    if others.any(|other| other.to_lowercase() == wanted) {
        return Err(NameProblem::Taken);
    }
    Ok(name.to_string())
}

impl Saved {
    pub fn check_name(&self, name: &str, except: Option<GroupId>) -> Result<String, NameProblem> {
        let others = self.groups.iter().filter(|g| Some(g.id) != except);
        checked_name(name, others.map(|g| g.name.as_str()))
    }

    pub fn add_group(&mut self, name: String) -> GroupId {
        let id = GroupId(self.next);
        self.next += 1;
        self.groups.push(GroupRecord {
            id,
            name: name.trim().to_string(),
            collapsed: false,
        });
        id
    }

    pub fn rename_group(&mut self, id: GroupId, name: String) {
        if let Some(group) = self.groups.iter_mut().find(|g| g.id == id) {
            group.name = name.trim().to_string();
        }
    }

    pub fn move_group(&mut self, id: GroupId, by: isize) {
        let Some(from) = self.groups.iter().position(|g| g.id == id) else {
            return;
        };
        let last = self.groups.len() as isize - 1;
        let to = (from as isize + by).clamp(0, last) as usize;
        let group = self.groups.remove(from);
        self.groups.insert(to, group);
    }

    pub fn delete_group(&mut self, id: GroupId) {
        self.groups.retain(|g| g.id != id);
        for thread in &mut self.threads {
            if thread.group == Some(id) {
                thread.group = None;
            }
        }
    }

    pub fn move_thread(&mut self, id: ThreadId, group: Option<GroupId>) {
        if group.is_some_and(|g| !self.groups.iter().any(|x| x.id == g)) {
            return;
        }
        if let Some(thread) = self.threads.iter_mut().find(|t| t.id == id) {
            thread.group = group;
        }
    }
}
