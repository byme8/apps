use ui_kit_gpui::diff_view::DEFAULT_CONTEXT;

const AT_ONCE_BYTES: usize = 64 * 1024;
const AT_ONCE_LINES: usize = 2000;
const MARGIN: usize = 12;

pub enum Part {
    Whole,
    Lines { old: String, new: String },
    Large { rows: usize },
}

fn is_short(old: &[&str], new: &[&str]) -> bool {
    let bytes: usize = old.iter().chain(new).map(|line| line.len() + 1).sum();
    bytes <= AT_ONCE_BYTES && old.len() + new.len() <= AT_ONCE_LINES
}

fn equal<'a>(pairs: impl Iterator<Item = (&'a &'a str, &'a &'a str)>) -> usize {
    pairs.take_while(|(old, new)| old == new).count()
}

pub fn changed(old: &str, new: &str, few: usize) -> Part {
    let old: Vec<&str> = old.lines().collect();
    let new: Vec<&str> = new.lines().collect();
    if is_short(&old, &new) {
        return Part::Whole;
    }
    let before = equal(old.iter().zip(&new));
    let after = equal(old[before..].iter().rev().zip(new[before..].iter().rev()));
    let from = before.saturating_sub(MARGIN);
    let part = |lines: &[&str]| from..(lines.len() - after + MARGIN).min(lines.len());
    let (old_part, new_part) = (&old[part(&old)], &new[part(&new)]);
    if is_short(old_part, new_part) {
        return Part::Lines {
            old: old_part.join("\n"),
            new: new_part.join("\n"),
        };
    }
    let all = old.len() + new.len() - before - after;
    if all <= few {
        return Part::Large { rows: all };
    }
    let around = |equal: usize| equal.min(DEFAULT_CONTEXT as usize + 1);
    let changed = all - before - after;
    Part::Large {
        rows: changed + around(before) + around(after),
    }
}
