use serde::{Deserialize, Serialize};

use super::citation::Citation;
use super::message::{ImageFile, Message};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Unsent {
    pub text: String,
    pub citations: Vec<Citation>,
    pub images: Vec<ImageFile>,
    pub queue: Vec<Message>,
    pub ids: Vec<Option<String>>,
}

impl Unsent {
    pub fn all_images(&self) -> impl Iterator<Item = &ImageFile> {
        let queued = self.queue.iter().flat_map(|message| &message.images);
        self.images.iter().chain(queued)
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
            && self.citations.is_empty()
            && self.images.is_empty()
            && self.queue.is_empty()
    }
}
