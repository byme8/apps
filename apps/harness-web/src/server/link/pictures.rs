#[cfg(test)]
mod tests;

use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::server::event::Update;
use crate::store::images;
use crate::thread::ThreadId;

pub fn keep(data: &Path, thread: ThreadId, update: &mut Update) {
    let Update::Tool(patch) = update else {
        return;
    };
    let sent = std::mem::take(&mut patch.images);
    let bytes = sent.iter().filter_map(|image| STANDARD.decode(image).ok());
    let kept: Vec<_> = bytes
        .filter_map(|bytes| images::keep(data, thread, &bytes).ok())
        .collect();
    patch.kept = (!kept.is_empty()).then_some(kept);
}
