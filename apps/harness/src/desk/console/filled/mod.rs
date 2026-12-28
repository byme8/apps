mod ending;
mod page;
mod plan;
mod question;
mod tool;

use super::kinds::label_of;
use crate::link::beside::console::{Filled, Kind};
use crate::server::manual::Act;
pub use ending::{end, ends_turn_only};

pub fn act(filled: &Filled) -> Result<Act, String> {
    match filled.kind {
        Kind::Think => think(filled),
        Kind::Question => question::act(&filled.questions),
        Kind::Plan => plan::act(&filled.steps),
        Kind::Page | Kind::BlockedPage | Kind::PageFile | Kind::ChangeSource => page::act(filled),
        Kind::Read
        | Kind::Edit
        | Kind::Create
        | Kind::Command
        | Kind::Search
        | Kind::Fetch
        | Kind::Other => tool::act(filled),
    }
}

fn think(filled: &Filled) -> Result<Act, String> {
    let text = text_at(filled, 0);
    if text.trim().is_empty() {
        return Err("Write the thought first.".to_string());
    }
    Ok(Act::Think {
        text: text.to_string(),
    })
}

fn text_at(filled: &Filled, at: usize) -> &str {
    filled.texts.get(at).map_or("", String::as_str)
}

fn written(filled: &Filled, at: usize) -> Result<&str, String> {
    let text = text_at(filled, at);
    if text.trim().is_empty() {
        let label = label_of(filled.kind, at);
        return Err(format!("Fill in \u{201C}{label}\u{201D} first."));
    }
    Ok(text)
}
