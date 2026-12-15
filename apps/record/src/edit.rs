use serde::{Deserialize, Serialize};

use crate::audio::Pcm;
use crate::project::Modification;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    pub start: u64,
    pub end: u64,
}

impl Span {
    pub fn len(&self) -> u64 {
        self.end.saturating_sub(self.start)
    }
}

pub fn keep(frames: u64, mods: &[Modification]) -> Vec<Span> {
    let mut window = Span {
        start: 0,
        end: frames,
    };
    for m in mods {
        if let Modification::Trim { start, end } = *m {
            window = Span {
                start: window.start.max(start),
                end: window.end.min(end),
            };
        }
    }
    let mut kept = vec![window];
    for m in mods {
        if let Modification::Cut { start, end } = *m {
            kept = kept
                .into_iter()
                .flat_map(|s| {
                    [
                        Span {
                            start: s.start,
                            end: s.end.min(start),
                        },
                        Span {
                            start: s.start.max(end),
                            end: s.end,
                        },
                    ]
                })
                .filter(|s| s.len() > 0)
                .collect();
        }
    }
    kept.retain(|s| s.len() > 0);
    kept
}

pub fn length(keep: &[Span]) -> u64 {
    keep.iter().map(Span::len).sum()
}

pub fn boundaries(keep: &[Span]) -> Vec<u64> {
    let mut at = 0;
    let mut out = Vec::new();
    for span in &keep[..keep.len().saturating_sub(1)] {
        at += span.len();
        out.push(at);
    }
    out
}

pub fn slice(keep: &[Span], from: u64, to: u64) -> Vec<Span> {
    let mut out = Vec::new();
    let mut at = 0;
    for span in keep {
        let (a, b) = (at, at + span.len());
        let (lo, hi) = (from.max(a), to.min(b));
        if lo < hi {
            out.push(Span {
                start: span.start + lo - a,
                end: span.start + hi - a,
            });
        }
        at = b;
    }
    out
}

pub fn cuts(keep: &[Span], from: u64, to: u64) -> Vec<Modification> {
    slice(keep, from, to)
        .into_iter()
        .map(|s| Modification::Cut {
            start: s.start,
            end: s.end,
        })
        .collect()
}

pub fn trim(keep: &[Span], from: u64, to: u64) -> Option<Modification> {
    let parts = slice(keep, from, to);
    Some(Modification::Trim {
        start: parts.first()?.start,
        end: parts.last()?.end,
    })
}

pub fn source_at(keep: &[Span], t: u64) -> Option<u64> {
    slice(keep, t, u64::MAX).first().map(|s| s.start)
}

const JOIN_FADE_SECONDS: f32 = 0.004;

pub fn render(keep: &[Span], source: &Pcm) -> Pcm {
    let ch = source.channels as usize;
    let total = source.frames();
    let fade = ((source.rate as f32 * JOIN_FADE_SECONDS) as usize).max(1);
    let mut out = Pcm::new(source.rate, source.channels);
    let joined = keep.len() > 1;
    for span in keep {
        let (a, b) = (span.start.min(total) as usize, span.end.min(total) as usize);
        if a >= b {
            continue;
        }
        let start = out.samples.len();
        out.samples
            .extend_from_slice(&source.samples[a * ch..b * ch]);
        if joined {
            let frames = b - a;
            let n = fade.min(frames / 2);
            for i in 0..n {
                let g = i as f32 / n as f32;
                for c in 0..ch {
                    out.samples[start + i * ch + c] *= g;
                    out.samples[start + (frames - 1 - i) * ch + c] *= g;
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(start: u64, end: u64) -> Span {
        Span { start, end }
    }

    #[test]
    fn cuts_and_trims_combine_regardless_of_order() {
        let a = [
            Modification::Cut { start: 10, end: 20 },
            Modification::Trim { start: 5, end: 90 },
        ];
        let b = [a[1], a[0]];
        assert_eq!(keep(100, &a), vec![s(5, 10), s(20, 90)]);
        assert_eq!(keep(100, &b), keep(100, &a));
    }

    #[test]
    fn removing_a_modification_restores_its_audio() {
        let mods = [
            Modification::Cut { start: 10, end: 20 },
            Modification::Cut { start: 50, end: 60 },
        ];
        assert_eq!(keep(100, &mods[1..]), vec![s(0, 50), s(60, 100)]);
    }

    #[test]
    fn a_timeline_selection_across_a_cut_becomes_source_cuts() {
        let keep = [s(0, 10), s(50, 60)];
        assert_eq!(
            cuts(&keep, 5, 15),
            vec![
                Modification::Cut { start: 5, end: 10 },
                Modification::Cut { start: 50, end: 55 }
            ]
        );
        assert_eq!(
            trim(&keep, 8, 12),
            Some(Modification::Trim { start: 8, end: 52 })
        );
        assert_eq!(source_at(&keep, 10), Some(50));
    }
}
