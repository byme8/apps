mod listed;
mod sections;

pub use listed::Listed;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum ThreadMark {
    None,
    Finished,
    Working,
    Held,
    Failed,
    Asking,
    Waiting,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ThreadRow {
    pub number: u64,
    pub title: String,
    pub agent: String,
    pub folder: Option<String>,
    pub mark: ThreadMark,
    pub used: u64,
    pub unavailable: Option<String>,
    pub level: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ThreadSection {
    pub id: String,
    pub name: String,
    pub is_group: bool,
    pub threads: Vec<ThreadRow>,
}
