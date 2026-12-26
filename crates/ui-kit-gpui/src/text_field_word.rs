use unicode_segmentation::UnicodeSegmentation;

use crate::text_field_rows::{line_end, line_start};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Word,
    Space,
    Punct,
}

fn class(ch: char) -> Class {
    if ch.is_alphanumeric() || ch == '_' {
        Class::Word
    } else if ch.is_whitespace() {
        Class::Space
    } else {
        Class::Punct
    }
}

fn cluster_class(cluster: &str) -> Class {
    cluster.chars().next().map_or(Class::Space, class)
}

pub fn word_at(text: &str, offset: usize) -> std::ops::Range<usize> {
    let clusters: Vec<(usize, &str)> = text.grapheme_indices(true).collect();
    let Some(hit) = clusters.iter().rposition(|&(i, _)| i <= offset) else {
        return 0..0;
    };
    let run = cluster_class(clusters[hit].1);
    let mut first = hit;
    while first > 0 && cluster_class(clusters[first - 1].1) == run {
        first -= 1;
    }
    let mut last = hit;
    while last + 1 < clusters.len() && cluster_class(clusters[last + 1].1) == run {
        last += 1;
    }
    clusters[first].0..clusters[last].0 + clusters[last].1.len()
}

struct Run {
    start: usize,
    end: usize,
    class: Class,
    clusters: usize,
}

fn runs(line: &str) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    for (start, cluster) in line.grapheme_indices(true) {
        let class = cluster_class(cluster);
        let end = start + cluster.len();
        match runs.last_mut() {
            Some(run) if run.class == class => {
                run.end = end;
                run.clusters += 1;
            }
            _ => runs.push(Run {
                start,
                end,
                class,
                clusters: 1,
            }),
        }
    }
    runs
}

fn joins_next_word(runs: &[Run], at: usize) -> bool {
    runs[at].class == Class::Punct
        && runs[at].clusters == 1
        && runs
            .get(at + 1)
            .is_some_and(|next| next.class == Class::Word)
}

fn word_start_before(line: &str, offset: usize) -> usize {
    let runs = runs(line);
    let before = |offset: usize| {
        runs.iter()
            .rposition(|run| run.class != Class::Space && run.start < offset)
    };
    let word = before(offset).and_then(|at| {
        if joins_next_word(&runs, at) {
            before(runs[at].start)
        } else {
            Some(at)
        }
    });
    word.map_or(0, |at| runs[at].start)
}

fn word_end_after(line: &str, offset: usize) -> usize {
    let runs = runs(line);
    let word = runs
        .iter()
        .position(|run| run.class != Class::Space && run.end > offset);
    word.map_or(line.len(), |at| {
        let joined = usize::from(joins_next_word(&runs, at));
        runs[at + joined].end
    })
}

pub fn previous_word_stop(text: &str, offset: usize) -> usize {
    let from = if line_start(text, offset) == offset {
        offset.saturating_sub(1)
    } else {
        offset
    };
    let start = line_start(text, from);
    start + word_start_before(&text[start..line_end(text, from)], from - start)
}

pub fn next_word_end(text: &str, offset: usize) -> usize {
    let from = if line_end(text, offset) == offset {
        (offset + 1).min(text.len())
    } else {
        offset
    };
    let start = line_start(text, from);
    start + word_end_after(&text[start..line_end(text, from)], from - start)
}

pub fn next_word_start(text: &str, offset: usize) -> usize {
    let mut clusters = text[offset..].grapheme_indices(true).peekable();
    if let Some(&(_, first)) = clusters.peek() {
        let run = cluster_class(first);
        if run != Class::Space {
            while clusters
                .next_if(|&(_, g)| cluster_class(g) == run)
                .is_some()
            {}
        }
    }
    while clusters
        .next_if(|&(_, g)| cluster_class(g) == Class::Space)
        .is_some()
    {}
    clusters.peek().map_or(text.len(), |&(i, _)| offset + i)
}

pub fn previous_word_start(text: &str, offset: usize) -> usize {
    let mut clusters = text[..offset].grapheme_indices(true).rev().peekable();
    while clusters
        .next_if(|&(_, g)| cluster_class(g) == Class::Space)
        .is_some()
    {}
    let Some(&(mut start, last)) = clusters.peek() else {
        return 0;
    };
    let run = cluster_class(last);
    while let Some((i, _)) = clusters.next_if(|&(_, g)| cluster_class(g) == run) {
        start = i;
    }
    start
}
