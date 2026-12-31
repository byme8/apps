use std::path::PathBuf;

use crate::store::tests::support::Scratch;
use crate::symbols::edit::{Change, Edited};
use crate::symbols::{Index, Place};

pub struct Sample {
    pub scratch: Scratch,
    pub index: Index,
}

impl Sample {
    pub fn of(files: &[(&str, &str)]) -> Self {
        let sample = Self {
            scratch: Scratch::new(),
            index: Index::default(),
        };
        for (name, text) in files {
            sample.scratch.write(name, text);
        }
        sample
    }

    pub fn place(&self) -> Place {
        Place {
            folder: self.scratch.path().to_path_buf(),
            without: Vec::new(),
        }
    }

    pub fn read(&self, address: &str) -> String {
        let read = self.index.read(&self.place(), address, 0);
        read.expect("a symbol of the sample")
    }

    pub fn marked(&self, address: &str) -> String {
        let text = self.read(address);
        text.split(" · ").next().unwrap_or_default().to_string()
    }

    pub fn edit(&self, changes: &[Change]) -> Result<Edited, String> {
        let folder = self.scratch.path();
        let planned = self.index.plan_edit(folder, changes)?;
        let approved: Vec<PathBuf> = planned.into_iter().map(|file| file.full).collect();
        self.index.edit(folder, changes, &approved)
    }
}

pub fn change(address: String, old: &str, new: &str) -> Change {
    Change::Text {
        address,
        old: old.to_string(),
        new: new.to_string(),
    }
}
