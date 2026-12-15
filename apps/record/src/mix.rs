use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use crate::app::Loaded;
use crate::audio::Pcm;
use crate::edit;
use crate::project::Track;

pub const MIX_RATE: u32 = 48_000;
const MIX_CHANNELS: u16 = 2;

pub fn track_audio(track: &Track, source: &Pcm) -> Pcm {
    edit::render(&track.keep(), source)
}

pub fn mix(
    tracks: &[(Track, PathBuf)],
    sources: &HashMap<PathBuf, Arc<Loaded>>,
    from: f64,
) -> Result<Pcm, String> {
    let mut out = Pcm::new(MIX_RATE, MIX_CHANNELS);
    for (track, path) in tracks {
        let Some(loaded) = sources.get(path) else {
            continue;
        };
        let pcm = track_audio(track, &loaded.pcm)
            .remix(MIX_CHANNELS)
            .resample(MIX_RATE)?;
        let start = ((track.offset - from) * MIX_RATE as f64).round() as i64;
        let ch = MIX_CHANNELS as usize;
        let skip = (-start).max(0) as usize * ch;
        if skip >= pcm.samples.len() {
            continue;
        }
        let at = start.max(0) as usize * ch;
        let needed = at + pcm.samples.len() - skip;
        if out.samples.len() < needed {
            out.samples.resize(needed, 0.0);
        }
        for (o, s) in out.samples[at..needed].iter_mut().zip(&pcm.samples[skip..]) {
            *o += s;
        }
    }
    for s in &mut out.samples {
        *s = s.clamp(-1.0, 1.0);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Modification;

    fn constant(value: f32, frames: usize) -> Arc<Loaded> {
        let pcm = Pcm {
            rate: MIX_RATE,
            channels: 1,
            samples: vec![value; frames],
        };
        Arc::new(Loaded {
            peaks: Vec::new(),
            pcm: Arc::new(pcm),
        })
    }

    #[test]
    fn tracks_sum_at_their_offsets_with_modifications_applied() {
        let mut sources = HashMap::new();
        sources.insert(PathBuf::from("a"), constant(0.25, 48_000));
        sources.insert(PathBuf::from("b"), constant(0.5, 48_000));
        let a = Track::new("a".into(), "g".into(), "a".into(), MIX_RATE, 48_000);
        let mut b = Track::new("b".into(), "g".into(), "b".into(), MIX_RATE, 48_000);
        b.offset = 0.5;
        b.mods.push(Modification::Trim {
            start: 0,
            end: 24_000,
        });
        let out = mix(&[(a, "a".into()), (b, "b".into())], &sources, 0.0).unwrap();
        assert_eq!(out.frames(), 48_000);
        assert_eq!(out.frame(1_000), &[0.25, 0.25]);
        assert_eq!(out.frame(30_000), &[0.75, 0.75]);
    }
}
