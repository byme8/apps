use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use super::diff_load::Source;
use crate::git::history::{Content, Data, IGNORED, UNSEEN};

#[derive(Clone)]
pub struct HeldBytes {
    id: String,
    pub bytes: Arc<[u8]>,
}

impl PartialEq for HeldBytes {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for HeldBytes {}

impl Hash for HeldBytes {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl fmt::Debug for HeldBytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} bytes", self.bytes.len())
    }
}

impl Source {
    pub fn of_content(content: &Content) -> Self {
        match (&content.data, content.ids.last()) {
            (Data::Absent | Data::Missing(IGNORED | UNSEEN), _) => Source::Empty,
            (Data::Missing(reason), _) => Source::Missing(reason),
            (Data::Held(bytes), Some(id)) => Source::Held(HeldBytes {
                id: id.clone(),
                bytes: bytes.clone(),
            }),
            (Data::Stored, Some(id)) => Source::Blob(id.clone()),
            (Data::Held(_) | Data::Stored, None) => Source::Empty,
        }
    }
}
