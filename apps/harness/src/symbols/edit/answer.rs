use std::ops::Range;

use super::super::address::{self, Address};
use super::super::answer::{ANSWER_MAX, counted, lines};
use super::super::symbol::Symbol;
use super::plan::Planned;
use super::space;
use super::syntax::Checked;

const ROOM: usize = ANSWER_MAX - 200;
const LINE_MAX: usize = 120;

pub fn answer(
    written: &[Planned],
    checked: &[Checked],
    hidden: &[String],
    unwritten: &[Planned],
    failure: Option<&str>,
) -> String {
    let mut text = String::new();
    if let Some(failure) = failure {
        text = format!(
            "Only a part of the edit was written. {failure} Not written: {}.\n",
            paths(unwritten)
        );
    }
    text.push_str(&format!("Written: {}.", paths(written)));
    for (file, checked) in written.iter().zip(checked) {
        if let Some(at) = checked.error {
            text.push('\n');
            text.push_str(&syntax_error(file, at, checked.had_error));
        }
    }
    for path in hidden {
        text.push_str(&format!(
            "\n{path} is not indexed: the symbol tools cannot read or change it."
        ));
    }
    let mut rows = Vec::new();
    for (file, checked) in written.iter().zip(checked) {
        for name in &file.deleted {
            rows.push(format!("{}#{name} · deleted", file.path));
        }
        marks(file, &checked.symbols, &mut rows);
    }
    text = text.chars().take(ROOM / 2).collect();
    if !rows.is_empty() {
        text.push('\n');
    }
    let mut used = text.chars().count();
    for (at, row) in rows.iter().enumerate() {
        used += row.chars().count() + 1;
        if used > ROOM {
            text.push_str(&format!(
                "\n[{} more. Read a symbol for its mark.]",
                counted(rows.len() - at, "symbol")
            ));
            break;
        }
        text.push('\n');
        text.push_str(row);
    }
    text
}

fn paths(files: &[Planned]) -> String {
    files
        .iter()
        .map(|file| file.path.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

fn syntax_error(file: &Planned, at: usize, had_error: bool) -> String {
    let number = space::line(&file.new, at);
    let line = space::line_text(&file.new, at);
    let line: String = line.chars().take(LINE_MAX).collect();
    let what = if had_error {
        "The syntax error from before this edit is still in"
    } else {
        "Syntax error in"
    };
    format!("{what} {}, line {number}: “{line}”.", file.path)
}

fn marks(file: &Planned, symbols: &[Symbol], rows: &mut Vec<String>) {
    for symbol in symbols {
        let pieces = symbol.pieces();
        let is_touched = file
            .touched
            .iter()
            .map(|touched| &touched.range)
            .filter(|touched| !touched.is_empty())
            .any(|touched| pieces.iter().any(|piece| meets(piece, touched)));
        if is_touched || file.around.contains(&symbol.name) {
            let whole = symbol.whole(&file.new);
            let address = Address {
                path: file.path.clone(),
                name: symbol.name.clone(),
                mark: Some(address::mark(&whole)),
            };
            rows.push(format!(
                "{address} · {} · {}",
                symbol.kind.word(),
                lines(whole.lines().count())
            ));
        }
        marks(file, &symbol.members, rows);
    }
}

fn meets(one: &Range<usize>, other: &Range<usize>) -> bool {
    one.start < other.end && other.start < one.end
}
