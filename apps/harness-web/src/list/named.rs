use super::folder_names::folder_name;
use super::naming::title_of;
use crate::link::threads::Listed;
use crate::store::record::Record;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    pub title: String,
    pub folder: String,
}

impl Named {
    pub fn of(record: &Record) -> Self {
        Self {
            title: title_of(record).to_string(),
            folder: folder_name(&record.folder).to_string(),
        }
    }

    pub fn line(&self) -> String {
        format!("{} — {}", self.title, self.folder)
    }

    pub fn listed(&self) -> Listed {
        Listed {
            title: self.title.clone(),
            folder: self.folder.clone(),
            state: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Below {
    pub thread: Named,
    pub working: bool,
    pub unsent: bool,
    pub settled: bool,
}

impl Below {
    pub fn is_costly(&self) -> bool {
        self.working || self.unsent
    }

    pub fn state(&self) -> Option<String> {
        let working = self.working.then_some("working");
        let unsent = self.unsent.then_some("unsent text");
        let settled = self.settled.then_some("settled");
        let states = [working, unsent, settled].into_iter().flatten();
        let states: Vec<&str> = states.collect();
        (!states.is_empty()).then(|| states.join(", "))
    }

    pub fn listed(&self) -> Listed {
        Listed {
            state: self.state(),
            ..self.thread.listed()
        }
    }
}
