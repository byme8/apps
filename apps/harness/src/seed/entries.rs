use serde::Deserialize;

use crate::server::event::Update;
use crate::thread::message::{ImageFile, Sender};
use crate::thread::topics::{Got, Range, Told};

#[derive(Deserialize)]
#[serde(untagged)]
pub enum SeedEntry {
    Said {
        said: String,
        uuid: String,
        #[serde(default)]
        images: Vec<ImageFile>,
        from: Option<Sender>,
    },
    Context {
        context: String,
        #[serde(default)]
        parts: Vec<SeedPart>,
    },
    Notes {
        notes: String,
    },
    Break {
        r#break: String,
    },
    Heard(Update),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeedPart {
    title: String,
    ranges: Vec<(u64, u64)>,
    got: Got,
    #[serde(default)]
    text: String,
}

impl From<SeedPart> for Told {
    fn from(part: SeedPart) -> Self {
        let ranges = part.ranges.into_iter();
        Self {
            title: part.title,
            ranges: ranges.map(|(from, to)| Range { from, to }).collect(),
            got: part.got,
            text: part.text,
        }
    }
}
