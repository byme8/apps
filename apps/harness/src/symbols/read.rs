use super::address::{self, Address};
use super::answer::{self, lines};
use super::project::Project;
use super::symbol::Symbol;
use super::{File, Files, outline};

const NAMES_MAX: usize = 10;

pub fn read(
    project: &Project,
    files: &Files,
    address: &str,
    from: usize,
) -> Result<String, String> {
    let asked = Address::parse(address)?;
    let inside = project.within_root(&project.locate(&asked.path)?)?;
    let file = files.get(project, &inside)?;
    let path = project.shown(&inside);
    let symbol = find(&file.symbols, &asked.name).ok_or_else(|| missing(file, &path, &asked))?;
    let source = &file.source;
    let whole = symbol.whole(source);
    let found = Address {
        path,
        name: symbol.name.clone(),
        mark: Some(address::mark(&whole)),
    };
    let start = symbol.own.first().map_or(0, |piece| piece.start);
    let blank = source[start..].len() - source[start..].trim_start().len();
    let line = source[..start + blank].matches('\n').count() + 1;
    let head = format!(
        "{found} · {} · {} · from line {line}\n\n",
        symbol.kind.word(),
        lines(whole.lines().count())
    );
    if symbol.members.is_empty() {
        return answer::paged(&head, &whole, from);
    }
    let mut body = symbol.own_text(source);
    body.push_str("\n\nMembers:");
    for member in &symbol.members {
        outline::rows(member, source, "\n", &mut body);
    }
    answer::paged(&head, &body, from)
}

pub fn find<'a>(symbols: &'a [Symbol], name: &str) -> Option<&'a Symbol> {
    symbols.iter().find_map(|symbol| {
        if symbol.name == name {
            return Some(symbol);
        }
        find(&symbol.members, name)
    })
}

fn missing(file: &File, path: &str, asked: &Address) -> String {
    let last = plain(&asked.name);
    let mut near = Vec::new();
    alike(&file.symbols, last, &mut near);
    near.truncate(NAMES_MAX);
    let hint = if near.is_empty() {
        format!("The outline of {path} gives the names in it.")
    } else {
        format!("Names like it there: {}.", near.join(", "))
    };
    format!("{path} has no symbol “{}”. {hint}", asked.name)
}

fn alike<'a>(symbols: &'a [Symbol], last: &str, near: &mut Vec<&'a str>) {
    for symbol in symbols {
        if plain(&symbol.name) == last {
            near.push(&symbol.name);
        }
        alike(&symbol.members, last, near);
    }
}

fn plain(name: &str) -> &str {
    let name = name.rsplit("::").next().unwrap_or(name);
    let name = name.split_once('~').map_or(name, |(name, _)| name);
    name.strip_prefix("impl ").unwrap_or(name)
}
