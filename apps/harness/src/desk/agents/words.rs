use crate::list::model::{self, TITLE_LENGTH};
use crate::server::harness_call::{About, Called};
use crate::store::record::Record;

pub const MOST_SHOWN: usize = 50;

pub fn on_one_line(title: &str) -> Option<String> {
    let words: Vec<&str> = title.split_whitespace().collect();
    let line: String = words.join(" ").chars().take(TITLE_LENGTH).collect();
    let line = line.trim_end();
    (!line.is_empty()).then(|| line.to_string())
}

pub fn title_of(record: &Record) -> String {
    let title = model::title_of(record);
    on_one_line(&title).unwrap_or_else(|| model::UNTITLED.to_string())
}

pub fn about(record: &Record) -> About {
    About {
        thread: record.id,
        title: title_of(record),
    }
}

pub fn refused(why: impl Into<String>) -> Called {
    Called {
        text: why.into(),
        failed: true,
        about: None,
        files: Vec::new(),
    }
}

pub fn done(text: String) -> Called {
    Called {
        text,
        failed: false,
        about: None,
        files: Vec::new(),
    }
}

pub fn quoted(name: &str) -> String {
    format!("\u{201C}{name}\u{201D}")
}

pub fn and_more(total: usize) -> Option<String> {
    let more = total.saturating_sub(MOST_SHOWN);
    (more > 0).then(|| format!("and {more} more"))
}

pub fn joined<T: AsRef<str>>(names: &[T]) -> String {
    let shown: Vec<&str> = names.iter().take(MOST_SHOWN).map(AsRef::as_ref).collect();
    let shown = shown.join(", ");
    match and_more(names.len()) {
        Some(more) => format!("{shown} {more}"),
        None => shown,
    }
}
