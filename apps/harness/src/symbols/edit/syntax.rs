use std::ops::Range;

use tree_sitter::Node;

use super::super::language::Parsers;
use super::super::symbol::Symbol;
use super::plan::Planned;
use super::splice::Touched;

const ERRORS_MAX: usize = 200;
const RUST_OPEN: &str = "impl X {\n";
const SCRIPT_OPEN: &str = "class X {\n";

pub struct Checked {
    pub symbols: Vec<Symbol>,
    pub error: Option<usize>,
    pub had_error: bool,
}

pub fn symbols(path: &str, source: &str) -> Result<Vec<Symbol>, String> {
    Parsers::default().parse(path, source)
}

pub fn check(file: &Planned) -> Result<Checked, String> {
    let mut parsers = Parsers::default();
    let symbols = parsers.parse(&file.inside, &file.new)?;
    let errors = errors(&mut parsers, &file.inside, &file.new)?;
    let mut checked = Checked {
        symbols,
        error: errors.first().map(|error| error.start),
        had_error: false,
    };
    if errors.is_empty() {
        return Ok(checked);
    }
    for touched in &file.touched {
        if let Some(at) = inside(&mut parsers, file, touched)? {
            checked.error = Some(at);
            return Ok(checked);
        }
    }
    if let Some(old) = &file.old {
        checked.had_error = !self::errors(&mut parsers, &file.inside, old)?.is_empty();
    }
    let changed = file
        .touched
        .first()
        .map_or(0, |touched| touched.range.start);
    if let Some(near) = errors.iter().find(|error| error.end >= changed) {
        checked.error = Some(near.start);
    }
    Ok(checked)
}

fn inside(
    parsers: &mut Parsers,
    file: &Planned,
    touched: &Touched,
) -> Result<Option<usize>, String> {
    let path = &file.inside;
    let text = &file.new[touched.new.clone()];
    let Some([bare, wrapped]) = alone(parsers, path, text)? else {
        return Ok(None);
    };
    let old = file.old.as_deref().zip(touched.old.clone());
    let at = match old {
        Some((old, range)) => {
            let old = &old[range];
            if errors(parsers, path, old)?.is_empty() {
                bare
            } else if alone(parsers, path, old)?.is_none() {
                wrapped
            } else {
                return Ok(None);
            }
        }
        None if touched.in_container => wrapped,
        None => bare,
    };
    let text = text.trim_end();
    let first = text.len() - text.trim_start().len();
    let last = text.rfind('\n').map_or(0, |at| at + 1);
    Ok(Some(touched.new.start + at.clamp(first, last.max(first))))
}

fn alone(parsers: &mut Parsers, path: &str, text: &str) -> Result<Option<[usize; 2]>, String> {
    let Some(bare) = errors(parsers, path, text)?.first().cloned() else {
        return Ok(None);
    };
    let open = if path.ends_with(".rs") {
        RUST_OPEN
    } else {
        SCRIPT_OPEN
    };
    let wrapped = errors(parsers, path, &format!("{open}{text}\n}}\n"))?;
    Ok(wrapped
        .first()
        .map(|wrapped| [bare.start, wrapped.start.saturating_sub(open.len())]))
}

fn errors(parsers: &mut Parsers, path: &str, source: &str) -> Result<Vec<Range<usize>>, String> {
    let mut found = Vec::new();
    collect(parsers.tree(path, source)?.root_node(), &mut found);
    Ok(found)
}

fn collect(node: Node, found: &mut Vec<Range<usize>>) {
    if found.len() == ERRORS_MAX || !node.has_error() {
        return;
    }
    if node.is_error() || node.is_missing() {
        found.push(node.byte_range());
        return;
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect(child, found);
    }
}
