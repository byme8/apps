use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::history::{Content, Data, History, Kind, Step};

#[derive(Clone, PartialEq, Eq)]
pub enum Target {
    File {
        step: u64,
        path: String,
        before: bool,
    },
    Step(u64),
    Start(Option<u64>),
}

#[derive(Clone, Default)]
pub struct Plan {
    pub writes: Vec<(String, Content)>,
    pub deletes: Vec<String>,
    pub skipped: Vec<String>,
    pub lost: BTreeSet<String>,
    pub expected: BTreeMap<String, Content>,
}

pub enum Refusal {
    Gone,
    Because(String),
}

impl Plan {
    pub fn len(&self) -> usize {
        self.writes.len() + self.deletes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn same(&self, other: &Plan) -> bool {
        self.writes
            .iter()
            .map(|(p, _)| p)
            .eq(other.writes.iter().map(|(p, _)| p))
            && self.deletes == other.deletes
            && self.skipped == other.skipped
            && self.lost == other.lost
    }

    pub fn without_lost(&self) -> Plan {
        let lost: HashSet<String> = self.lost.iter().map(|p| p.to_lowercase()).collect();
        let mut plan = self.clone();
        plan.writes
            .retain(|(p, _)| !lost.contains(&p.to_lowercase()));
        plan.deletes.retain(|p| !lost.contains(&p.to_lowercase()));
        plan.lost.clear();
        plan
    }
}

struct Now<'a> {
    content: &'a Content,
    known: bool,
    ignored: bool,
}

struct State<'a> {
    now: HashMap<&'a str, Now<'a>>,
    by_lower: HashMap<String, Vec<&'a str>>,
}

impl<'a> State<'a> {
    fn of(history: &'a History) -> Self {
        let mut now: HashMap<&str, Now> = HashMap::new();
        for c in history.steps.iter().flat_map(|s| &s.changes) {
            let last = Now {
                content: &c.after,
                known: false,
                ignored: false,
            };
            now.insert(&c.path, last);
        }
        for (path, f) in &history.known.files {
            let last = now.get(path.as_str()).map(|n| n.content);
            let content = last.filter(|_| f.ignored).unwrap_or(&f.content);
            let file = Now {
                content,
                known: true,
                ignored: f.ignored,
            };
            now.insert(path, file);
        }
        let mut by_lower: HashMap<String, Vec<&str>> = HashMap::new();
        for path in now.keys() {
            by_lower.entry(path.to_lowercase()).or_default().push(path);
        }
        State { now, by_lower }
    }

    fn twins(&self, path: &str) -> impl Iterator<Item = &'a str> {
        let found = self.by_lower.get(&path.to_lowercase());
        let path = path.to_string();
        found
            .into_iter()
            .flatten()
            .copied()
            .filter(move |p| *p != path)
    }

    fn expect(&self, plan: &mut Plan, path: &str) {
        let Some(now) = self.now.get(path) else {
            return;
        };
        if now.known && matches!(now.content.data, Data::Missing(_)) {
            plan.lost.insert(path.to_string());
        }
        plan.expected.insert(path.to_string(), now.content.clone());
    }
}

fn because<T>(text: impl Into<String>) -> Result<T, Refusal> {
    Err(Refusal::Because(text.into()))
}

fn undone(steps: &[Step]) -> Result<Vec<(String, Content)>, Refusal> {
    let switched = |s: &&Step| s.kind == Kind::Git && !s.changes.is_empty();
    if let Some(step) = steps.iter().find(switched) {
        return because(format!("“{}” changed files after this step.", step.label));
    }
    let mut seen = HashSet::new();
    let changes = steps.iter().flat_map(|s| &s.changes);
    Ok(changes
        .filter(|c| seen.insert(c.path.as_str()))
        .map(|c| (c.path.clone(), c.before.clone()))
        .collect())
}

fn wanted(history: &History, target: &Target) -> Result<Vec<(String, Content)>, Refusal> {
    match target {
        Target::File { step, path, before } => {
            let changes = history.step(*step).map(|s| &s.changes);
            let found = changes.and_then(|c| c.iter().find(|c| c.path == *path));
            let change = found.ok_or(Refusal::Gone)?;
            let content = if *before {
                &change.before
            } else {
                &change.after
            };
            Ok(vec![(path.clone(), content.clone())])
        }
        Target::Step(id) => {
            let at = history.steps.iter().position(|s| s.id == *id);
            undone(&history.steps[at.ok_or(Refusal::Gone)? + 1..])
        }
        Target::Start(first) => {
            if history.steps.first().map(|s| s.id) != *first {
                return Err(Refusal::Gone);
            }
            undone(&history.steps)
        }
    }
}

pub fn plan(history: &History, target: &Target) -> Result<Plan, Refusal> {
    let one = matches!(target, Target::File { .. });
    let state = State::of(history);
    let mut plan = Plan::default();
    let mut ignored = false;
    for (path, content) in wanted(history, target)? {
        let Some(now) = state.now.get(path.as_str()) else {
            continue;
        };
        if now.content.same(&content) {
            ignored |= now.ignored;
            continue;
        }
        if let Data::Missing(why) = content.data {
            if one {
                return because(format!("This version was not kept: {why}."));
            }
            plan.skipped.push(path);
            continue;
        }
        state.expect(&mut plan, &path);
        if content.is_absent() {
            plan.deletes.push(path);
            continue;
        }
        if now.content.is_absent() {
            for twin in state.twins(&path) {
                if !state.now[twin].content.is_absent() {
                    state.expect(&mut plan, twin);
                }
            }
        }
        plan.writes.push((path, content));
    }
    if !plan.is_empty() {
        plan.writes.sort_by(|a, b| a.0.cmp(&b.0));
        plan.deletes.sort();
        plan.skipped.sort();
        return Ok(plan);
    }
    because(match (one, ignored, plan.skipped.is_empty()) {
        (true, true, _) => "The file is ignored now, so its later changes are not known.",
        (true, false, _) => "The file already holds this version.",
        (false, _, true) => "The files are already as they were then.",
        (false, _, false) => "The contents of these files were not kept.",
    })
}
