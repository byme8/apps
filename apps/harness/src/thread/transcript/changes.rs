#[cfg(test)]
mod tests;

#[derive(Default)]
pub struct Changes {
    revision: u64,
    lowest: Vec<(u64, u64)>,
}

impl Changes {
    pub fn after(old: &Self, new: &Self) -> Self {
        let mut changes = Self {
            revision: old.revision + new.revision,
            lowest: Vec::new(),
        };
        changes.note(0);
        changes
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn note(&mut self, key: u64) -> u64 {
        self.revision += 1;
        while self.lowest.last().is_some_and(|&(_, low)| low >= key) {
            self.lowest.pop();
        }
        self.lowest.push((self.revision, key));
        self.revision
    }

    pub fn since(&self, revision: u64) -> Option<u64> {
        if revision > self.revision {
            return Some(0);
        }
        let after = self.lowest.partition_point(|&(at, _)| at <= revision);
        self.lowest.get(after).map(|&(_, key)| key)
    }
}
