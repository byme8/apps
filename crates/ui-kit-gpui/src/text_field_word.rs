use unicode_segmentation::UnicodeSegmentation;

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
