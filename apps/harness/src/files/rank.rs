use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};

pub const SHOWN_MAX: usize = 200;

pub fn rank(files: &[String], query: &str) -> Vec<usize> {
    if query.is_empty() {
        return (0..files.len().min(SHOWN_MAX)).collect();
    }
    let mut matcher = Matcher::new(Config::DEFAULT.match_paths());
    let pattern = Pattern::parse(query, CaseMatching::Smart, Normalization::Smart);
    let mut buf = Vec::new();
    let mut hits: Vec<(bool, u32, usize)> = files
        .iter()
        .enumerate()
        .filter_map(|(at, path)| {
            let whole = pattern.score(Utf32Str::new(path, &mut buf), &mut matcher)?;
            let name = path.rsplit('/').next().unwrap_or(path);
            let named = pattern.score(Utf32Str::new(name, &mut buf), &mut matcher);
            Some((named.is_some(), named.unwrap_or(0).max(whole), at))
        })
        .collect();
    hits.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then(b.1.cmp(&a.1))
            .then(files[a.2].len().cmp(&files[b.2].len()))
            .then(files[a.2].cmp(&files[b.2]))
    });
    hits.into_iter()
        .take(SHOWN_MAX)
        .map(|(_, _, at)| at)
        .collect()
}
