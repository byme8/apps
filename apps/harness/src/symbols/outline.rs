use std::path::Path;

use super::answer::{self, counted, lines};
use super::project::Project;
use super::symbol::Symbol;
use super::{File, Files};

const FIRST_LINE_MAX: usize = 120;

pub fn outline(
    project: &Project,
    files: &Files,
    paths: &[String],
    from: usize,
) -> Result<String, String> {
    let here = [".".to_string()];
    let paths = if paths.is_empty() { &here } else { paths };
    let mut parts = Vec::new();
    let mut refused = 0;
    for path in paths {
        match one(project, files, path) {
            Ok(text) => parts.push(text),
            Err(reason) => {
                refused += 1;
                parts.push(format!("{path}: {reason}"));
            }
        }
    }
    let text = parts.join("\n\n");
    if refused == paths.len() {
        return Err(answer::paged("", &text, 0)?);
    }
    answer::paged("", &text, from)
}

fn one(project: &Project, files: &Files, path: &str) -> Result<String, String> {
    let full = project.locate(path)?;
    let inside = project.within_root(&full)?;
    if full.is_dir() {
        return folder(project, files, &full, &inside);
    }
    let file = files.get(project, &inside)?;
    let mut text = format!("{} · {}", project.shown(&inside), about(file));
    for symbol in &file.symbols {
        rows(symbol, &file.source, "\n", &mut text);
    }
    Ok(text)
}

fn folder(project: &Project, files: &Files, full: &Path, inside: &str) -> Result<String, String> {
    let below = if inside.is_empty() {
        String::new()
    } else {
        format!("{inside}/")
    };
    let mut rows = Vec::new();
    for (path, file) in files.found.range(below.clone()..) {
        if !path.starts_with(&below) {
            break;
        }
        rows.push(format!("{} · {}", project.shown(path), about(file)));
    }
    if rows.is_empty() {
        return Err(format!("{} holds no indexed file.", full.display()));
    }
    let mut text = format!(
        "{} · {}",
        full.display(),
        counted(rows.len(), "indexed file")
    );
    if files.capped {
        text.push_str(answer::INCOMPLETE);
    }
    text.push('\n');
    text.push_str(&rows.join("\n"));
    Ok(text)
}

fn about(file: &File) -> String {
    let named = file.symbols.iter().map(named).sum();
    format!(
        "{} · {}",
        lines(file.source.lines().count()),
        counted(named, "symbol")
    )
}

fn named(symbol: &Symbol) -> usize {
    usize::from(symbol.kind.is_named()) + symbol.members.iter().map(named).sum::<usize>()
}

pub fn rows(symbol: &Symbol, source: &str, before: &str, text: &mut String) {
    let count = symbol.whole(source).lines().count();
    let first = first_line(symbol, source);
    text.push_str(&format!(
        "{before}{} · {} · {} · {first}",
        symbol.name,
        symbol.kind.word(),
        lines(count)
    ));
    let deeper = format!("{before}  ");
    for member in &symbol.members {
        rows(member, source, &deeper, text);
    }
}

pub fn first_line(symbol: &Symbol, source: &str) -> String {
    let first = source[symbol.head..].lines().next().unwrap_or_default();
    answer::shortened(first.trim(), FIRST_LINE_MAX)
}
