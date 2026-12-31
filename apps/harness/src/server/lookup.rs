use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum LookUp {
    Search {
        words: String,
    },
    Read {
        position: u64,
        count: usize,
        #[serde(default)]
        from: usize,
    },
    Run {
        id: String,
    },
}
