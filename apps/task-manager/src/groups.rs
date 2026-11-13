use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use regex::{Regex, RegexBuilder};
use ui_kit_gpui::table::Disclosure;

use crate::sample::{Identity, Process};
use crate::tree::{Sort, Tree, VisibleRow};

pub const NAME_LIMIT: usize = 60;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Field {
    #[default]
    Name,
    Path,
    CommandLine,
}

impl Field {
    pub const ALL: [Field; 3] = [Field::Name, Field::Path, Field::CommandLine];

    pub fn label(self) -> &'static str {
        match self {
            Field::Name => "Process name",
            Field::Path => "Executable path",
            Field::CommandLine => "Command line",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Field::Name => "name",
            Field::Path => "path",
            Field::CommandLine => "command_line",
        }
    }

    pub fn from_key(key: &str) -> Option<Field> {
        Self::ALL.into_iter().find(|f| f.key() == key)
    }

    pub fn text(self, p: &Process) -> &str {
        match self {
            Field::Name => &p.name,
            Field::Path => &p.exe,
            Field::CommandLine => &p.command,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct GroupDef {
    pub name: String,
    pub field: Field,
    pub pattern: String,
    pub case_sensitive: bool,
    pub collapsed: bool,
    pub json: serde_json::Map<String, serde_json::Value>,
}

pub fn name_issue(name: &str, seen: &mut HashSet<String>) -> Option<&'static str> {
    let name = name.trim();
    let first = seen.insert(name.to_lowercase());
    if name.is_empty() {
        Some("Empty name")
    } else if name.chars().count() > NAME_LIMIT {
        Some("Name too long")
    } else if !first {
        Some("Duplicate name")
    } else {
        None
    }
}

pub fn name_taken(groups: &[Group], editing: Option<u64>, name: &str) -> bool {
    let name = name.trim().to_lowercase();
    groups
        .iter()
        .any(|g| Some(g.id) != editing && g.def.name.trim().to_lowercase() == name)
}

pub fn compile(pattern: &str, case_sensitive: bool) -> Result<Regex, String> {
    RegexBuilder::new(pattern)
        .case_insensitive(!case_sensitive)
        .build()
        .map_err(|e| {
            let text = e.to_string();
            let reason = text
                .lines()
                .find_map(|l| l.strip_prefix("error: "))
                .or_else(|| text.lines().next())
                .unwrap_or_default();
            reason.trim().to_owned()
        })
}

type Compiled = ((String, bool), Result<Regex, String>);

#[derive(Default)]
pub struct PatternCache(RefCell<Option<Compiled>>);

impl PatternCache {
    pub fn compile(&self, pattern: &str, case_sensitive: bool) -> Result<Regex, String> {
        let key = (pattern.to_owned(), case_sensitive);
        let mut cache = self.0.borrow_mut();
        match cache.as_ref() {
            Some((k, result)) if *k == key => result.clone(),
            _ => {
                let result = compile(pattern, case_sensitive);
                *cache = Some((key, result.clone()));
                result
            }
        }
    }
}

pub fn is_match(regex: &Regex, field: Field, p: &Process) -> bool {
    let text = field.text(p);
    !text.is_empty() && regex.is_match(text)
}

pub fn pin(image: &str) -> GroupDef {
    let cut = image.len().saturating_sub(4);
    let name = image
        .get(cut..)
        .filter(|ext| ext.eq_ignore_ascii_case(".exe"))
        .map_or(image, |_| &image[..cut]);
    GroupDef {
        name: name.to_owned(),
        field: Field::Name,
        pattern: format!("^{}$", regex::escape(image)),
        case_sensitive: false,
        collapsed: false,
        json: Default::default(),
    }
}

pub struct Group {
    pub id: u64,
    pub def: GroupDef,
    pub matcher: Result<Regex, String>,
    pub name_issue: Option<&'static str>,
}

impl Group {
    pub fn new(id: u64, def: GroupDef) -> Group {
        let matcher = if def.pattern.is_empty() {
            Err("empty pattern".to_owned())
        } else {
            compile(&def.pattern, def.case_sensitive)
        };
        Group {
            id,
            def,
            matcher,
            name_issue: None,
        }
    }

    pub fn problem(&self) -> Option<&'static str> {
        self.name_issue
            .or_else(|| self.matcher.is_err().then_some("Invalid pattern"))
    }

    pub fn matches(&self, p: &Process) -> bool {
        self.name_issue.is_none()
            && self
                .matcher
                .as_ref()
                .is_ok_and(|r| is_match(r, self.def.field, p))
    }
}

#[derive(Default)]
pub struct Members {
    pub count: usize,
    member: Vec<bool>,
    roots: Vec<usize>,
    children: HashMap<usize, Vec<usize>>,
    pub parent: HashMap<usize, usize>,
}

impl Members {
    pub fn build(tree: &Tree, group: &Group) -> Members {
        let member: Vec<bool> = tree.nodes.iter().map(|p| group.matches(p)).collect();
        let mut m = Members::default();
        for i in (0..member.len()).filter(|&i| member[i]) {
            m.count += 1;
            let mut up = tree.parent[i];
            while let Some(j) = up {
                if member[j] {
                    break;
                }
                up = tree.parent[j];
            }
            match up {
                Some(j) => {
                    m.parent.insert(i, j);
                    m.children.entry(j).or_default().push(i);
                }
                None => m.roots.push(i),
            }
        }
        m.member = member;
        m
    }

    pub fn contains(&self, node: usize) -> bool {
        self.member.get(node).copied().unwrap_or(false)
    }

    pub fn sort(&mut self, tree: &Tree, sort: Sort, previous: &HashMap<Identity, u32>) {
        let cmp = |a: &usize, b: &usize| tree.compare(sort, previous, *a, *b);
        self.roots.sort_by(cmp);
        for list in self.children.values_mut() {
            list.sort_by(cmp);
        }
    }

    pub fn flatten(&self, tree: &Tree, collapsed: &HashSet<Identity>) -> Vec<VisibleRow> {
        let mut rows = Vec::with_capacity(self.count);
        let mut stack: Vec<(usize, usize)> = self.roots.iter().rev().map(|&i| (i, 0)).collect();
        while let Some((i, depth)) = stack.pop() {
            let kids = self.children.get(&i).map(Vec::as_slice).unwrap_or_default();
            let disclosure = if kids.is_empty() {
                Disclosure::Leaf
            } else if collapsed.contains(&tree.nodes[i].id) {
                Disclosure::Collapsed
            } else {
                stack.extend(kids.iter().rev().map(|&k| (k, depth + 1)));
                Disclosure::Expanded
            };
            rows.push(VisibleRow {
                node: i,
                depth,
                disclosure,
            });
        }
        rows
    }
}
