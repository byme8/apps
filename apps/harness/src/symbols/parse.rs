use std::collections::{HashMap, HashSet};
use std::ops::Range;

use tree_sitter::{Node, Tree};

use super::language::{Item, Language, Role};
use super::symbol::{Kind, Symbol};

enum Owner<'tree> {
    Own,
    Import,
    Item(Item<'tree>),
}

struct Piece<'tree> {
    start: usize,
    head: usize,
    owner: Owner<'tree>,
}

struct Lead {
    start: usize,
    end: usize,
    bound: bool,
}

pub fn symbols(language: Language, tree: &Tree, source: &str) -> Vec<Symbol> {
    if source.is_empty() {
        return Vec::new();
    }
    let mut pieces = Vec::new();
    let top = children(tree.root_node());
    split(language, top, source, false, 0, &mut pieces);
    match pieces.first_mut() {
        Some(first) => first.start = 0,
        None => pieces.push(own(0)),
    }
    let mut symbols: Vec<Symbol> = Vec::new();
    let mut imports: Option<usize> = None;
    let mut rests = 0;
    for (piece, range) in ranged(pieces, source.len()) {
        match piece.owner {
            Owner::Item(item) => symbols.push(symbol(language, item, range, source, "")),
            Owner::Import => {
                let at = *imports.get_or_insert_with(|| {
                    symbols.push(Symbol::new("imports".into(), Kind::Imports, piece.head));
                    symbols.len() - 1
                });
                symbols[at].own.push(range);
            }
            Owner::Own => {
                rests += 1;
                let mut rest = Symbol::new(format!("rest-{rests}"), Kind::Rest, piece.head);
                rest.own.push(range);
                symbols.push(rest);
            }
        }
    }
    let mut names = HashSet::new();
    named(&symbols, &mut names);
    number(&mut symbols, &mut HashMap::new(), &mut names);
    symbols
}

fn symbol(
    language: Language,
    item: Item,
    range: Range<usize>,
    source: &str,
    scope: &str,
) -> Symbol {
    let mut symbol = Symbol::new(format!("{scope}{}", item.name), item.kind, item.head);
    symbol.short = item.name;
    let Some(body) = item.body else {
        symbol.own.push(range);
        return symbol;
    };
    let scope = format!("{scope}{}::", item.scope);
    let in_type = item.kind != Kind::Mod;
    let mut inside = children(body);
    let open = match inside.first() {
        Some(first) if first.kind() == "{" => inside.remove(0).end_byte(),
        _ => body.start_byte(),
    };
    let close = match inside.last() {
        Some(last) if last.kind() == "}" && !last.is_missing() => {
            let start = last.start_byte();
            inside.pop();
            Some(start)
        }
        _ => None,
    };
    let mut pieces = vec![own(range.start)];
    split(language, inside, source, in_type, open, &mut pieces);
    if let Some(close) = close {
        pieces.push(own(line_start(source, close)));
    }
    for (piece, range) in ranged(pieces, range.end) {
        match piece.owner {
            Owner::Item(item) => {
                let member = self::symbol(language, item, range, source, &scope);
                symbol.members.push(member);
            }
            Owner::Own | Owner::Import => symbol.own.push(range),
        }
    }
    symbol
}

fn split<'tree>(
    language: Language,
    nodes: Vec<Node<'tree>>,
    source: &str,
    in_type: bool,
    open: usize,
    pieces: &mut Vec<Piece<'tree>>,
) {
    let mut lead: Option<Lead> = None;
    let mut last_end = open;
    for node in nodes {
        let start = node.start_byte();
        let end = start + source[node.byte_range()].trim_end().len();
        if start == end {
            continue;
        }
        let trails = lead.is_none()
            && !pieces.is_empty()
            && (language.is_comment(node) || matches!(&source[start..end], ";" | ","))
            && !source[last_end..start].contains('\n');
        last_end = end;
        if trails {
            continue;
        }
        if let Some(above) =
            lead.take_if(|above| !above.bound && source[above.end..start].matches('\n').count() > 1)
        {
            push(pieces, own(above.start));
        }
        let role = language.role(node, source, in_type);
        let at = lead
            .as_ref()
            .map_or_else(|| line_start(source, start), |above| above.start);
        let owner = match role {
            Role::Lead { bound } => {
                let bound = bound || lead.is_some_and(|above| above.bound);
                lead = Some(Lead {
                    start: at,
                    end,
                    bound,
                });
                continue;
            }
            Role::Import => Owner::Import,
            Role::Item(item) => Owner::Item(item),
            Role::Other => Owner::Own,
        };
        lead = None;
        push(
            pieces,
            Piece {
                start: at,
                head: start,
                owner,
            },
        );
    }
    if let Some(above) = lead {
        push(pieces, own(above.start));
    }
}

fn own<'tree>(start: usize) -> Piece<'tree> {
    Piece {
        start,
        head: start,
        owner: Owner::Own,
    }
}

fn push<'tree>(pieces: &mut Vec<Piece<'tree>>, piece: Piece<'tree>) {
    let joins = matches!(
        (pieces.last().map(|last| &last.owner), &piece.owner),
        (Some(Owner::Own), Owner::Own) | (Some(Owner::Import), Owner::Import)
    );
    if !joins {
        pieces.push(piece);
    }
}

fn ranged(pieces: Vec<Piece>, end: usize) -> Vec<(Piece, Range<usize>)> {
    let mut ends: Vec<usize> = pieces.iter().skip(1).map(|piece| piece.start).collect();
    ends.push(end);
    pieces
        .into_iter()
        .zip(ends)
        .map(|(piece, end)| {
            let range = piece.start..end;
            (piece, range)
        })
        .collect()
}

fn children(node: Node) -> Vec<Node> {
    let mut found = Vec::new();
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.is_error() && child.child_count() > 0 {
            found.extend(children(child));
        } else {
            found.push(child);
        }
    }
    found
}

fn line_start(source: &str, at: usize) -> usize {
    let before = source[..at].trim_end_matches([' ', '\t']);
    if before.is_empty() || before.ends_with('\n') {
        before.len()
    } else {
        at
    }
}

fn named(symbols: &[Symbol], names: &mut HashSet<String>) {
    for symbol in symbols {
        names.insert(symbol.name.clone());
        named(&symbol.members, names);
    }
}

fn number(symbols: &mut [Symbol], seen: &mut HashMap<String, usize>, names: &mut HashSet<String>) {
    for symbol in symbols {
        let count = seen.entry(symbol.name.clone()).or_insert(0);
        *count += 1;
        if *count > 1 {
            while !names.insert(format!("{}~{count}", symbol.name)) {
                *count += 1;
            }
            symbol.name = format!("{}~{count}", symbol.name);
        }
        number(&mut symbol.members, seen, names);
    }
}
