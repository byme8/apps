use std::fs::File;
use std::path::Path;

use rubato::audioadapter_buffers::owned::InterleavedOwned;
use rubato::{Fft, FixedSync, Resampler};
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error as SymError;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

#[derive(Clone, Debug, Default)]
pub struct Pcm {
    pub rate: u32,
    pub channels: u16,
    pub samples: Vec<f32>,
}

impl Pcm {
    pub fn new(rate: u32, channels: u16) -> Self {
        Self {
            rate,
            channels,
            samples: Vec::new(),
        }
    }

    pub fn frames(&self) -> u64 {
        (self.samples.len() / self.channels.max(1) as usize) as u64
    }

    #[cfg(test)]
    pub fn frame(&self, index: u64) -> &[f32] {
        let ch = self.channels as usize;
        let i = index as usize * ch;
        &self.samples[i..i + ch]
    }

    pub fn remix(self, channels: u16) -> Pcm {
        if channels == self.channels {
            return self;
        }
        let (from, to) = (self.channels as usize, channels as usize);
        let mut out = Vec::with_capacity(self.samples.len() / from * to);
        for frame in self.samples.chunks_exact(from) {
            let mono = frame.iter().sum::<f32>() / from as f32;
            if from >= to && to > 1 {
                out.extend_from_slice(&frame[..to]);
            } else {
                out.extend(std::iter::repeat_n(mono, to));
            }
        }
        Pcm {
            rate: self.rate,
            channels,
            samples: out,
        }
    }

    pub fn resample(self, rate: u32) -> Result<Pcm, String> {
        if rate == self.rate || self.samples.is_empty() {
            return Ok(Pcm { rate, ..self });
        }
        let ch = self.channels as usize;
        let frames = self.samples.len() / ch;
        let mut resampler = Fft::<f32>::new(
            self.rate as usize,
            rate as usize,
            1024,
            ch,
            FixedSync::Input,
        )
        .map_err(|e| format!("Resampler setup failed: {e}"))?;
        let input = InterleavedOwned::new_from(self.samples, ch, frames)
            .map_err(|e| format!("Resampler input: {e:?}"))?;
        let output = resampler
            .process_all(&input, frames, None)
            .map_err(|e| format!("Resampling failed: {e}"))?;
        Ok(Pcm {
            rate,
            channels: self.channels,
            samples: output.take_data(),
        })
    }
}

pub fn decode_file(path: &Path) -> Result<Pcm, String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let mut format = symphonia::default::get_probe()
        .probe(
            &hint,
            mss,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(|e| format!("Unsupported file {}: {e}", path.display()))?;
    let track = format
        .default_track(TrackType::Audio)
        .ok_or_else(|| format!("No audio track in {}", path.display()))?;
    let params = track
        .codec_params
        .as_ref()
        .and_then(|p| p.audio())
        .ok_or_else(|| format!("No audio parameters in {}", path.display()))?;
    let mut options = AudioDecoderOptions::default();
    options.gapless = true;
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(params, &options)
        .map_err(|e| format!("No decoder for {}: {e}", path.display()))?;
    let track_id = track.id;

    let mut pcm = Pcm::default();
    let mut block: Vec<f32> = Vec::new();
    loop {
        let packet = match format.next_packet() {
            Ok(Some(p)) => p,
            Ok(None) => break,
            Err(SymError::IoError(_)) => break,
            Err(e) => return Err(format!("Reading {} failed: {e}", path.display())),
        };
        if packet.track_id != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(buf) => {
                if pcm.rate == 0 {
                    pcm.rate = buf.spec().rate();
                    pcm.channels = buf.spec().channels().count() as u16;
                }
                block.resize(buf.samples_interleaved(), 0.0);
                buf.copy_to_slice_interleaved(&mut block);
                pcm.samples.extend_from_slice(&block);
            }
            Err(SymError::DecodeError(_)) => {}
            Err(e) => return Err(format!("Decoding {} failed: {e}", path.display())),
        }
    }
    if pcm.rate == 0 || pcm.channels == 0 {
        return Err(format!("{} contains no audio", path.display()));
    }
    Ok(pcm)
}

pub const PEAK_BUCKET: u64 = 256;

pub fn peaks(pcm: &Pcm) -> Vec<(f32, f32)> {
    let ch = pcm.channels.max(1) as usize;
    pcm.samples
        .chunks(PEAK_BUCKET as usize * ch)
        .map(|chunk| {
            chunk
                .chunks_exact(ch)
                .fold((0.0f32, 0.0f32), |(lo, hi), f| {
                    let v = f.iter().sum::<f32>() / ch as f32;
                    (lo.min(v), hi.max(v))
                })
        })
        .collect()
}
