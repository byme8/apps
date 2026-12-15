use std::fs::File;
use std::io::{BufWriter, Write};
use std::num::{NonZeroU8, NonZeroU32};
use std::path::Path;

use mp3lame_encoder::{Bitrate, Builder, FlushNoGap, InterleavedPcm, MonoPcm, Quality};
use vorbis_rs::{VorbisBitrateManagementStrategy, VorbisEncoderBuilder};

use crate::audio::Pcm;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Mp3,
    Ogg,
    Flac,
    Wav,
}

impl Format {
    pub const ALL: [Format; 4] = [Format::Mp3, Format::Ogg, Format::Flac, Format::Wav];

    pub fn extension(self) -> &'static str {
        match self {
            Format::Mp3 => "mp3",
            Format::Ogg => "ogg",
            Format::Flac => "flac",
            Format::Wav => "wav",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Format::Mp3 => "MP3, 192 kbps",
            Format::Ogg => "Ogg Vorbis, quality 6",
            Format::Flac => "FLAC, lossless",
            Format::Wav => "WAV, 24-bit",
        }
    }
}

pub fn write(path: &Path, pcm: Pcm, format: Format) -> Result<(), String> {
    let result = match format {
        Format::Mp3 => write_mp3(path, pcm),
        Format::Ogg => write_ogg(path, &pcm),
        Format::Flac => write_flac(path, &pcm),
        Format::Wav => write_wav(path, &pcm),
    };
    result.map_err(|e| format!("Writing {} failed: {e}", path.display()))
}

fn to_i24(v: f32) -> i32 {
    (v.clamp(-1.0, 1.0) * 8_388_607.0).round() as i32
}

fn write_flac(path: &Path, pcm: &Pcm) -> Result<(), String> {
    crate::flac::write_stream(path, pcm.rate, pcm.channels, |sink| {
        for chunk in pcm.samples.chunks(4096 * pcm.channels as usize) {
            sink.write(chunk)?;
        }
        Ok(())
    })
}

fn write_wav(path: &Path, pcm: &Pcm) -> Result<(), String> {
    let spec = hound::WavSpec {
        channels: pcm.channels,
        sample_rate: pcm.rate,
        bits_per_sample: 24,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, spec).map_err(|e| e.to_string())?;
    for &s in &pcm.samples {
        writer.write_sample(to_i24(s)).map_err(|e| e.to_string())?;
    }
    writer.finalize().map_err(|e| e.to_string())
}

const MP3_RATES: [u32; 9] = [8000, 11025, 12000, 16000, 22050, 24000, 32000, 44100, 48000];

fn write_mp3(path: &Path, pcm: Pcm) -> Result<(), String> {
    let pcm = if pcm.channels > 2 { pcm.remix(2) } else { pcm };
    let pcm = if MP3_RATES.contains(&pcm.rate) {
        pcm
    } else {
        pcm.resample(48_000)?
    };
    let mut builder = Builder::new().ok_or("LAME could not start")?;
    builder
        .set_num_channels(pcm.channels as u8)
        .map_err(|e| e.to_string())?;
    builder
        .set_sample_rate(pcm.rate)
        .map_err(|e| e.to_string())?;
    builder
        .set_brate(Bitrate::Kbps192)
        .map_err(|e| e.to_string())?;
    builder
        .set_quality(Quality::NearBest)
        .map_err(|e| e.to_string())?;
    let mut encoder = builder.build().map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    let block = 4096 * pcm.channels as usize;
    for chunk in pcm.samples.chunks(block) {
        out.reserve(mp3lame_encoder::max_required_buffer_size(chunk.len()));
        let result = if pcm.channels == 1 {
            encoder.encode_to_vec(MonoPcm(chunk), &mut out)
        } else {
            encoder.encode_to_vec(InterleavedPcm(chunk), &mut out)
        };
        result.map_err(|e| e.to_string())?;
    }
    out.reserve(7200);
    encoder
        .flush_to_vec::<FlushNoGap>(&mut out)
        .map_err(|e| e.to_string())?;
    std::fs::write(path, out).map_err(|e| e.to_string())
}

fn write_ogg(path: &Path, pcm: &Pcm) -> Result<(), String> {
    let file = BufWriter::new(File::create(path).map_err(|e| e.to_string())?);
    let rate = NonZeroU32::new(pcm.rate).ok_or("Sample rate is zero")?;
    let channels = NonZeroU8::new(pcm.channels as u8).ok_or("No channels")?;
    let serial = (pcm.samples.len() as i32) ^ 0x5a17;
    let mut encoder = VorbisEncoderBuilder::new_with_serial(rate, channels, file, serial)
        .bitrate_management_strategy(VorbisBitrateManagementStrategy::QualityVbr {
            target_quality: 0.6,
        })
        .build()
        .map_err(|e| e.to_string())?;
    let ch = pcm.channels as usize;
    let mut planes: Vec<Vec<f32>> = vec![Vec::new(); ch];
    for chunk in pcm.samples.chunks(1024 * ch) {
        for plane in planes.iter_mut() {
            plane.clear();
        }
        for frame in chunk.chunks_exact(ch) {
            for (c, &s) in frame.iter().enumerate() {
                planes[c].push(s);
            }
        }
        encoder
            .encode_audio_block(&planes)
            .map_err(|e| e.to_string())?;
    }
    let mut file = encoder.finish().map_err(|e| e.to_string())?;
    file.flush().map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::decode_file;

    fn tone(rate: u32, channels: u16, seconds: f32) -> Pcm {
        let frames = (rate as f32 * seconds) as usize;
        let mut samples = Vec::with_capacity(frames * channels as usize);
        for i in 0..frames {
            let v = (i as f32 * 440.0 * std::f32::consts::TAU / rate as f32).sin() * 0.5;
            samples.extend(std::iter::repeat_n(v, channels as usize));
        }
        Pcm {
            rate,
            channels,
            samples,
        }
    }

    fn out_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("audio-test-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn every_format_round_trips_through_the_decoder() {
        let dir = out_dir("formats");
        let source = tone(48_000, 2, 1.5);
        for format in Format::ALL {
            let path = dir.join(format!("tone.{}", format.extension()));
            write(&path, source.clone(), format).unwrap();
            let back = decode_file(&path).unwrap();
            assert_eq!((back.rate, back.channels), (48_000, 2), "{format:?}");
            let diff = back.frames().abs_diff(source.frames());
            assert!(
                diff < 2_400,
                "{format:?}: {} frames back, {} written",
                back.frames(),
                source.frames()
            );
            let peak = back.samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
            assert!((0.4..0.6).contains(&peak), "{format:?}: peak {peak}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn streamed_flac_is_sample_exact_across_partial_writes() {
        let dir = out_dir("flac");
        let source = tone(44_100, 1, 0.7);
        let path = dir.join("stream.flac");
        crate::flac::write_stream(&path, 44_100, 1, |sink| {
            for chunk in source.samples.chunks(333) {
                sink.write(chunk)?;
            }
            Ok(())
        })
        .unwrap();
        let back = decode_file(&path).unwrap();
        assert_eq!(back.frames(), source.frames());
        let worst = back
            .samples
            .iter()
            .zip(&source.samples)
            .fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        assert!(worst < 1e-6, "max error {worst}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
