use std::sync::Arc;

use crate::audio::Pcm;

pub struct Voice {
    pub track: u64,
    pub audio: Option<Arc<Pcm>>,
    pub spans: Vec<(u64, u64)>,
    pub offset: i64,
    pub takeover: Option<Takeover>,
}

#[derive(Clone)]
pub struct Takeover {
    pub from: Option<Arc<Pcm>>,
    pub at: u64,
}

#[derive(Clone, Copy, Default)]
pub struct Fades {
    pub join: u64,
    pub takeover: u64,
}

fn sample(audio: Option<&Pcm>, frame: u64, channel: usize) -> f32 {
    let Some(pcm) = audio else { return 0.0 };
    let channels = pcm.channels.max(1) as usize;
    let at = frame as usize * channels + channel.min(channels - 1);
    pcm.samples.get(at).copied().unwrap_or(0.0)
}

pub fn mix_voice(voice: &Voice, pos: u64, out: &mut [f32], ch: usize, fades: Fades) {
    let frames = (out.len() / ch) as i64;
    let local = pos as i64 - voice.offset;
    let audio = voice.audio.as_deref();
    let joined = voice.spans.len() > 1;
    let mut at = 0i64;
    for &(s, e) in &voice.spans {
        let len = e.saturating_sub(s) as i64;
        let (lo, hi) = (local.max(at), (local + frames).min(at + len));
        for t in lo..hi {
            let j = (t - at) as u64;
            let src = s + j;
            let gain = if joined {
                let edge = j.min(len as u64 - 1 - j);
                (edge as f32 / fades.join as f32).min(1.0)
            } else {
                1.0
            };
            let o = (t - local) as usize;
            let arrived = voice.takeover.as_ref().map(|takeover| {
                let since = (pos + o as u64).saturating_sub(takeover.at);
                let share = (since as f32 / fades.takeover as f32).min(1.0);
                (takeover.from.as_deref(), share)
            });
            for (c, slot) in out[o * ch..(o + 1) * ch].iter_mut().enumerate() {
                let new = sample(audio, src, c);
                let value = match arrived {
                    Some((from, share)) if share < 1.0 => {
                        sample(from, src, c) * (1.0 - share) + new * share
                    }
                    _ => new,
                };
                *slot += value * gain;
            }
        }
        at += len;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_voice_plays_its_spans_at_its_offset_with_faded_joins() {
        let audio = Arc::new(Pcm {
            rate: 100,
            channels: 1,
            samples: (0..100).map(|i| i as f32).collect(),
        });
        let voice = Voice {
            track: 1,
            audio: Some(audio),
            spans: vec![(10, 20), (50, 60)],
            offset: 5,
            takeover: None,
        };
        let mut out = vec![0.0; 2 * 30];
        let fades = Fades {
            join: 1,
            takeover: 1,
        };
        mix_voice(&voice, 0, &mut out, 2, fades);
        assert_eq!(&out[..10], &[0.0; 10]);
        assert_eq!((out[10], out[11]), (0.0, 0.0));
        assert_eq!((out[12], out[13]), (11.0, 11.0));
        assert_eq!(out[2 * 15 + 2], 51.0);
        assert_eq!(&out[2 * 25..], &[0.0; 10]);
    }
}
