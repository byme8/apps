use std::io::{Write, stdout};
use std::sync::Mutex;

use harness_remote::wire::{Entry, FromHost, Picture, Row, RowChange, Standing};

pub struct Talk(Mutex<Option<Picture>>);

const SHOWN: usize = 72;

fn short(text: &str) -> String {
    let line = text.replace('\n', " / ");
    match line.char_indices().nth(SHOWN) {
        Some((at, _)) => format!("{}... ({} characters)", &line[..at], text.chars().count()),
        None => line,
    }
}

fn line(entry: &Entry) -> String {
    let what = match &entry.row {
        Row::Text {
            voice, text, from, ..
        } => {
            let from = from
                .as_ref()
                .map_or(String::new(), |by| format!(" of {by:?}"));
            format!("{voice:?}{from}: {}", short(text))
        }
        Row::Line { line, text } => {
            let text = text
                .as_deref()
                .map_or(String::new(), |text| format!(" | {}", short(text)));
            format!("line: {}{text}", short(line))
        }
        Row::Tool {
            tool,
            title,
            path,
            counts,
            outcome,
            asks,
        } => {
            let path = path.as_deref().unwrap_or("-");
            let counts = counts.map_or(String::new(), |c| format!(" +{} -{}", c.added, c.removed));
            let asks = asks.map_or(String::new(), |asks| format!(", asks {asks:?}"));
            format!(
                "{tool:?} {:?} at {path}{counts}, {outcome:?}{asks}",
                short(title)
            )
        }
        Row::Plan { steps } => {
            let steps = steps
                .iter()
                .map(|step| format!("{:?} {}", step.progress, step.text));
            format!("plan: {}", steps.collect::<Vec<_>>().join("; "))
        }
        Row::Page { title } => format!("page {title:?}"),
        Row::Unknown => "shown in a newer version".to_string(),
    };
    format!("  #{} {what}", entry.key)
}

fn standing(standing: &Standing) -> String {
    let Standing {
        phase,
        in_turn,
        status,
        activity,
        trouble,
        requests,
    } = standing;
    let mut text = format!("  {phase:?}, in a turn: {in_turn}");
    for (name, value) in [
        ("status", status),
        ("activity", activity),
        ("trouble", trouble),
    ] {
        if let Some(value) = value {
            text += &format!(", {name}: {}", short(value));
        }
    }
    for asked in requests {
        text += &format!(
            "\n  asked {}.{} at {:?}: {:?} | {}",
            asked.opening,
            asked.number,
            asked.entry,
            asked.title,
            short(&asked.text)
        );
    }
    text
}

fn ends(picture: &Picture) -> String {
    let keys = picture.entries.first().zip(picture.entries.last());
    let keys = keys.map_or("none".to_string(), |(a, b)| {
        format!("#{} to #{}", a.key, b.key)
    });
    let count = picture.entries.len();
    format!(
        "{count} entries, {keys}, has earlier: {}",
        picture.has_earlier
    )
}

fn print_change(change: &RowChange, is_growing: &mut bool) {
    if let RowChange::Grew { text, .. } = change {
        print!("{}{text}", if *is_growing { "" } else { "  + " });
        *is_growing = true;
        let _ = stdout().flush();
        return;
    }
    if std::mem::take(is_growing) {
        println!();
    }
    match change {
        RowChange::Entry { entry } => println!("{}", line(entry)),
        RowChange::Order { keys } => println!("  order of {} entries", keys.len()),
        RowChange::Standing { standing: now } => println!("{}", standing(now)),
        RowChange::Grew { .. } | RowChange::Unknown => {}
    }
}

impl Talk {
    pub fn new() -> Self {
        Self(Mutex::new(None))
    }

    pub fn hear(&self, message: FromHost) {
        let mut held = self.0.lock().expect("no reader panicked");
        match message {
            FromHost::Picture(picture) => {
                let bytes = serde_json::to_vec(&picture).map_or(0, |bytes| bytes.len());
                println!("picture of thread {}: {}", picture.thread, ends(&picture));
                println!("  one message of {bytes} bytes");
                println!("{}", standing(&picture.standing));
                let skipped = picture.entries.len().saturating_sub(12);
                for entry in &picture.entries[skipped..] {
                    println!("{}", line(entry));
                }
                *held = Some(picture);
            }
            FromHost::Changed { thread, changes } => {
                let Some(picture) = held.as_mut().filter(|held| held.thread == thread) else {
                    return;
                };
                let mut is_growing = false;
                for change in changes {
                    print_change(&change, &mut is_growing);
                    picture.change(change);
                }
                if is_growing {
                    println!();
                }
            }
            FromHost::Earlier {
                thread,
                entries,
                has_earlier,
            } => {
                let Some(picture) = held.as_mut().filter(|held| held.thread == thread) else {
                    return;
                };
                println!("earlier, {} entries", entries.len());
                picture.earlier(entries, has_earlier);
                println!("  now {}", ends(picture));
            }
            FromHost::NotOpen { thread, why } => {
                println!("thread {thread} is not open: {}", short(&why));
                held.take_if(|held| held.thread == thread);
            }
            message => println!("heard {message:?}"),
        }
    }

    pub fn first(&self) -> Option<(u64, u64)> {
        let held = self.0.lock().expect("no reader panicked");
        let picture = held.as_ref()?;
        Some((picture.thread, picture.entries.first()?.key))
    }

    pub fn print_whole(&self) {
        let held = self.0.lock().expect("no reader panicked");
        let Some(picture) = held.as_ref() else {
            println!("whole: null");
            return;
        };
        let entries = serde_json::to_string(&picture.entries);
        println!("whole: {}", entries.unwrap_or_default());
    }
}
