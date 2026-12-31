use nucleo_matcher::pattern::{AtomKind, CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};

use super::answer::{INCOMPLETE, Rows, lines};
use super::project::Project;
use super::symbol::{Kind, Symbol};
use super::{File, Files, outline};

const CLOSE_MAX: usize = 50;

struct Hit<'a> {
    rank: u32,
    outside: bool,
    path: String,
    file: &'a File,
    symbol: &'a Symbol,
}

pub fn search(
    project: &Project,
    files: &Files,
    query: &str,
    from: usize,
) -> Result<String, String> {
    let query = query.trim();
    if query.is_empty() {
        return Err("Give a name, or a part of one, to search for.".into());
    }
    let small = query.to_lowercase();
    let mut hits = hits(project, files, |symbol| rank(symbol, query, &small));
    let (mut before, mut word) = ("", "symbol");
    let after = if files.capped { INCOMPLETE } else { "" };
    if hits.is_empty() {
        hits = close(project, files, query);
        if hits.is_empty() {
            return Ok(format!("0 symbols{after}"));
        }
        (before, word) = ("0 symbols · closest: ", "name");
    }
    let rows = Rows {
        before,
        word,
        after: after.into(),
        rows: hits.iter().map(row).collect(),
        title: None,
    };
    rows.page(from)
}

fn hits<'a>(
    project: &Project,
    files: &'a Files,
    mut rank: impl FnMut(&Symbol) -> Option<u32>,
) -> Vec<Hit<'a>> {
    let mut hits = Vec::new();
    for (inside, file) in &files.found {
        let mut found = Vec::new();
        walk(&file.symbols, &mut |symbol| {
            if let Some(rank) = rank(symbol).filter(|_| symbol.kind.is_named()) {
                found.push((rank, symbol));
            }
        });
        if found.is_empty() {
            continue;
        }
        let path = project.shown(inside);
        hits.extend(found.into_iter().map(|(rank, symbol)| Hit {
            rank,
            outside: path.starts_with("../"),
            path: path.clone(),
            file,
            symbol,
        }));
    }
    hits.sort_by(|a, b| {
        let order = |hit: &Hit| (hit.rank, hit.outside, hit.symbol.short.len());
        order(a).cmp(&order(b)).then_with(|| a.path.cmp(&b.path))
    });
    hits
}

fn walk<'a>(symbols: &'a [Symbol], see: &mut impl FnMut(&'a Symbol)) {
    for symbol in symbols {
        see(symbol);
        walk(&symbol.members, see);
    }
}

fn rank(symbol: &Symbol, query: &str, small: &str) -> Option<u32> {
    let is_list = matches!(symbol.kind, Kind::Const | Kind::Variable);
    let mut names = vec![symbol.short.as_str()];
    names.extend(symbol.short.strip_prefix("impl "));
    names.extend(symbol.short.split(',').filter(|_| is_list));
    if query.contains("::") {
        names.push(&symbol.name);
    }
    if names.contains(&query) {
        return Some(0);
    }
    names
        .into_iter()
        .filter_map(|name| {
            let name = name.to_lowercase();
            match name.find(small)? {
                0 if name.len() == small.len() => Some(1),
                0 => Some(2),
                _ => Some(3),
            }
        })
        .min()
}

fn close<'a>(project: &Project, files: &'a Files, query: &str) -> Vec<Hit<'a>> {
    let mut matcher = Matcher::new(Config::DEFAULT);
    let pattern = Pattern::new(
        query,
        CaseMatching::Ignore,
        Normalization::Smart,
        AtomKind::Fuzzy,
    );
    let mut buf = Vec::new();
    let mut hits = hits(project, files, |symbol| {
        let name = Utf32Str::new(&symbol.name, &mut buf);
        pattern
            .score(name, &mut matcher)
            .map(|score| u32::MAX - score)
    });
    let best = hits.first().map_or(0, |hit| u32::MAX - hit.rank);
    hits.retain(|hit| u32::MAX - hit.rank > best / 2);
    hits.truncate(CLOSE_MAX);
    hits
}

fn row(hit: &Hit) -> String {
    let source = &hit.file.source;
    format!(
        "{}#{} · {} · {} · {}",
        hit.path,
        hit.symbol.name,
        hit.symbol.kind.word(),
        lines(hit.symbol.whole(source).lines().count()),
        outline::first_line(hit.symbol, source)
    )
}
