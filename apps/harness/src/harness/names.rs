use std::collections::BTreeMap;

use super::Harness;
use crate::thread::UNKNOWN_AGENT;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names(BTreeMap<String, String>);

impl Names {
    pub fn of<'a>(&'a self, harness: &'a str) -> &'a str {
        if harness.is_empty() {
            return UNKNOWN_AGENT;
        }
        self.0.get(harness).map_or(harness, String::as_str)
    }
}

impl From<&[Harness]> for Names {
    fn from(harnesses: &[Harness]) -> Self {
        let named = harnesses.iter();
        let named = named.map(|harness| (harness.id.clone(), harness.name.clone()));
        Self(named.collect())
    }
}
