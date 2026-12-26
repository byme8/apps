use std::path::{Path, PathBuf};

use super::{Filter, Kind};
use crate::edit::Span;
use crate::project::{Project, Track};

#[derive(Clone, Debug, PartialEq)]
pub struct RenderKey {
    pub source: PathBuf,
    pub filters: Vec<Filter>,
    pub kept: Option<Vec<Span>>,
}

impl RenderKey {
    pub fn of(project: &Project, track: &Track, filters: &[Filter]) -> Option<Self> {
        let filters: Vec<Filter> = filters.iter().filter(|f| f.enabled).cloned().collect();
        if filters.is_empty() {
            return None;
        }
        let source = project.resolve(&track.source);
        let kept = measures(&filters).then(|| project.kept(&source));
        Some(Self {
            source,
            filters,
            kept,
        })
    }

    fn before(&self, at: usize) -> Self {
        let filters = self.filters[..at].to_vec();
        let kept = self.kept.clone().filter(|_| measures(&filters));
        Self {
            source: self.source.clone(),
            filters,
            kept,
        }
    }

    pub fn model_keys(&self) -> Vec<Self> {
        self.filters
            .iter()
            .enumerate()
            .filter(|(_, filter)| needs_model(filter))
            .map(|(at, _)| self.before(at))
            .collect()
    }
}

fn needs_model(filter: &Filter) -> bool {
    match filter.kind {
        Kind::Denoise { max_reduction_db } => filter.enabled && max_reduction_db > 0.0,
        _ => false,
    }
}

fn measures(filters: &[Filter]) -> bool {
    filters
        .iter()
        .any(|f| matches!(f.kind, Kind::Loudness { .. } | Kind::Leveler { .. }))
}

impl Project {
    pub fn kept(&self, source: &Path) -> Vec<Span> {
        let mut spans: Vec<Span> = self
            .tracks
            .iter()
            .filter(|t| self.resolve(&t.source) == source)
            .flat_map(Track::keep)
            .collect();
        spans.sort_by_key(|s| s.start);
        let mut merged: Vec<Span> = Vec::with_capacity(spans.len());
        for span in spans {
            match merged.last_mut() {
                Some(last) if span.start <= last.end => last.end = last.end.max(span.end),
                _ => merged.push(span),
            }
        }
        merged
    }
}
