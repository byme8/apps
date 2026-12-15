use std::cmp::Reverse;

const HALF_LIFE_DAYS: f64 = 14.0;
const SECS_PER_DAY: f64 = 86_400.0;
const NEGLIGIBLE: f64 = 0.05;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Score {
    Initials,
    Substring,
    WordStart,
    Prefix,
}

pub struct Run<'a> {
    pub query: &'a str,
    pub count: u64,
    pub last: u64,
}

pub struct Candidate<'a> {
    pub name: &'a str,
    pub launches: u64,
    pub last_used: u64,
    pub user: bool,
    pub runs: Vec<Run<'a>>,
}

pub fn score(query: &str, name: &str) -> Option<Score> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Some(Score::Prefix);
    }
    let name = name.to_lowercase();
    if name.starts_with(&query) {
        return Some(Score::Prefix);
    }
    if word_starts(&name).any(|at| name[at..].starts_with(&query)) {
        return Some(Score::WordStart);
    }
    if name.contains(&query) {
        return Some(Score::Substring);
    }
    initials_match(&query, &name).then_some(Score::Initials)
}

pub fn best_of(query: &str, names: &[&str]) -> Option<Score> {
    names.iter().filter_map(|n| score(query, n)).max()
}

fn word_starts(name: &str) -> impl Iterator<Item = usize> + '_ {
    let mut prev_alnum = false;
    name.char_indices().filter_map(move |(i, c)| {
        let start = c.is_alphanumeric() && !prev_alnum;
        prev_alnum = c.is_alphanumeric();
        start.then_some(i)
    })
}

fn initials_match(query: &str, name: &str) -> bool {
    let letters: Vec<char> = query.chars().filter(|c| !c.is_whitespace()).collect();
    if letters.len() < 2 {
        return false;
    }
    let mut initials = word_starts(name).filter_map(|at| name[at..].chars().next());
    letters.iter().all(|q| initials.by_ref().any(|i| i == *q))
}

fn decay(last: u64, now: u64) -> f64 {
    let age_days = now.saturating_sub(last) as f64 / SECS_PER_DAY;
    0.5f64.powf(age_days / HALF_LIFE_DAYS)
}

fn weight(count: u64, last: u64, now: u64) -> f64 {
    (1.0 + count as f64).ln() * decay(last, now)
}

fn boost(query: &str, c: &Candidate, now: u64) -> f64 {
    let total = if query.is_empty() {
        weight(c.launches, c.last_used, now)
    } else {
        c.runs
            .iter()
            .filter(|r| r.query.starts_with(query) || query.starts_with(r.query))
            .map(|r| weight(r.count, r.last, now))
            .sum()
    };
    if total < NEGLIGIBLE { 0.0 } else { total }
}

pub fn rank(query: &str, candidates: &[Candidate], now: u64) -> Vec<(usize, Score)> {
    let query_key = query.trim().to_lowercase();
    let empty = query_key.is_empty();
    let mut hits: Vec<(usize, Score, u64)> = candidates
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let s = score(query, c.name)?;
            Some((i, s, (boost(&query_key, c, now) * 1000.0) as u64))
        })
        .collect();
    hits.sort_by_key(|&(i, s, b)| {
        let c = &candidates[i];
        let featured = empty && (c.user || c.launches > 0);
        (
            Reverse(featured),
            Reverse(b),
            Reverse(s),
            Reverse(c.launches),
            c.name.to_lowercase(),
        )
    });
    hits.into_iter().map(|(i, s, _)| (i, s)).collect()
}

#[cfg(test)]
#[path = "matching_tests.rs"]
mod tests;
