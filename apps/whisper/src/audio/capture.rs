use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample};
use rubato::audioadapter_buffers::owned::InterleavedOwned;
use rubato::{Fft, FixedSync, Resampler};

use crate::audio::InputDevice;
use crate::audio::devices::open_device;
use crate::tuning;

pub type LevelCallback = Box<dyn Fn(f32) + Send + 'static>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CaptureError {
    DeviceMissing,
    Stream(String),
}

impl fmt::Display for CaptureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CaptureError::DeviceMissing => write!(f, "the input device is not connected"),
            CaptureError::Stream(detail) => write!(f, "{detail}"),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recording {
    pub samples: Vec<f32>,
    pub disconnected: bool,
}

pub struct AudioSource {
    stream: Option<cpal::Stream>,
    buffer: Arc<Mutex<Vec<f32>>>,
    disconnected: Arc<AtomicBool>,
    rate: u32,
    channels: usize,
}

impl AudioSource {
    pub fn start(
        device: &InputDevice,
        on_level: LevelCallback,
    ) -> Result<AudioSource, CaptureError> {
        let handle = open_device(&device.id).ok_or(CaptureError::DeviceMissing)?;
        let supported = handle
            .default_input_config()
            .map_err(|e| CaptureError::Stream(format!("{} cannot record: {e}", device.name)))?;
        let rate = supported.sample_rate();
        let channels = supported.channels() as usize;
        let limit = rate as usize * channels * tuning::MAX_RECORDING.as_secs() as usize;
        let buffer = Arc::new(Mutex::new(Vec::with_capacity(
            rate as usize * channels * 10,
        )));
        let disconnected = Arc::new(AtomicBool::new(false));
        let (sink, flag) = (buffer.clone(), disconnected.clone());
        let stream = handle
            .build_input_stream_raw(
                supported.config(),
                supported.sample_format(),
                move |data: &cpal::Data, _: &cpal::InputCallbackInfo| {
                    let Some(block) = to_f32(data) else { return };
                    on_level(rms(&block));
                    let mut samples = sink.lock().unwrap();
                    if samples.len() < limit {
                        samples.extend_from_slice(&block);
                    }
                },
                move |err: cpal::Error| {
                    if !matches!(err.kind(), ErrorKind::Xrun | ErrorKind::RealtimeDenied) {
                        flag.store(true, Ordering::Relaxed);
                    }
                },
                None,
            )
            .map_err(|e| {
                CaptureError::Stream(format!("{} could not be opened: {e}", device.name))
            })?;
        stream
            .play()
            .map_err(|e| CaptureError::Stream(format!("{} could not start: {e}", device.name)))?;
        Ok(AudioSource {
            stream: Some(stream),
            buffer,
            disconnected,
            rate,
            channels,
        })
    }

    pub fn stop(mut self) -> Recording {
        self.stream.take();
        let interleaved = std::mem::take(&mut *self.buffer.lock().unwrap());
        let mono = downmix(&interleaved, self.channels);
        let mut samples = resample(mono, self.rate).unwrap_or_default();
        samples.truncate(tuning::SAMPLE_RATE as usize * tuning::MAX_RECORDING.as_secs() as usize);
        Recording {
            samples,
            disconnected: self.disconnected.load(Ordering::Relaxed),
        }
    }
}

fn rms(block: &[f32]) -> f32 {
    if block.is_empty() {
        return 0.0;
    }
    let sum: f32 = block.iter().map(|s| s * s).sum();
    (sum / block.len() as f32).sqrt().min(1.0)
}

fn downmix(interleaved: &[f32], channels: usize) -> Vec<f32> {
    if channels <= 1 {
        return interleaved.to_vec();
    }
    interleaved
        .chunks_exact(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
        .collect()
}

fn resample(mono: Vec<f32>, rate: u32) -> Result<Vec<f32>, String> {
    if rate == tuning::SAMPLE_RATE || mono.is_empty() {
        return Ok(mono);
    }
    let frames = mono.len();
    let mut resampler = Fft::<f32>::new(
        rate as usize,
        tuning::SAMPLE_RATE as usize,
        1024,
        1,
        FixedSync::Input,
    )
    .map_err(|e| format!("resampler setup failed: {e}"))?;
    let input = InterleavedOwned::new_from(mono, 1, frames)
        .map_err(|e| format!("resampler input: {e:?}"))?;
    let output = resampler
        .process_all(&input, frames, None)
        .map_err(|e| format!("resampling failed: {e}"))?;
    Ok(output.take_data())
}

fn convert<T: SizedSample>(data: &cpal::Data) -> Option<Vec<f32>>
where
    f32: FromSample<T>,
{
    Some(
        data.as_slice::<T>()?
            .iter()
            .map(|s| s.to_sample::<f32>())
            .collect(),
    )
}

fn to_f32(data: &cpal::Data) -> Option<Vec<f32>> {
    match data.sample_format() {
        SampleFormat::F32 => convert::<f32>(data),
        SampleFormat::I16 => convert::<i16>(data),
        SampleFormat::I32 => convert::<i32>(data),
        SampleFormat::U16 => convert::<u16>(data),
        SampleFormat::I8 => convert::<i8>(data),
        SampleFormat::U8 => convert::<u8>(data),
        SampleFormat::F64 => convert::<f64>(data),
        _ => None,
    }
}
