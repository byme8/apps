use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};

#[path = "mic_test/play.rs"]
mod play;

const TEST_SECONDS: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mic {
    pub id: String,
    pub name: String,
    pub default: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TestPhase {
    Idle,
    Recording(f32),
    Playing(f32),
}

#[derive(Default)]
struct Shared {
    peak: AtomicU32,
    rate: AtomicU32,
    recording: AtomicBool,
    closed: AtomicBool,
    clip: Mutex<Vec<f32>>,
    phase: Mutex<Option<TestPhase>>,
}

impl Shared {
    fn finish(&self) {
        *self.phase.lock().unwrap() = None;
    }
}

pub struct Listen {
    shared: Arc<Shared>,
    stop: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

fn id_of(d: &cpal::Device) -> Option<String> {
    Some(d.id().ok()?.to_string())
}

pub fn inputs() -> Vec<Mic> {
    let host = cpal::default_host();
    let default = host.default_input_device().and_then(|d| id_of(&d));
    let Ok(devices) = host.input_devices() else {
        return Vec::new();
    };
    let mut mics: Vec<Mic> = devices
        .filter_map(|d| {
            let id = id_of(&d)?;
            let name = d
                .description()
                .map(|x| x.name().to_string())
                .unwrap_or_else(|_| id.clone());
            let default = default.as_deref() == Some(id.as_str());
            Some(Mic { id, name, default })
        })
        .collect();
    mics.sort_by_key(|m| !m.default);
    mics
}

fn open_input(id: Option<&str>) -> Result<cpal::Device, String> {
    let host = cpal::default_host();
    match id {
        Some(id) => host
            .device_by_id(&id.parse().map_err(|_| "Unknown microphone.".to_string())?)
            .ok_or_else(|| "The microphone is no longer available.".to_string()),
        None => host
            .default_input_device()
            .ok_or_else(|| "No microphone found.".to_string()),
    }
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

fn build_input(id: Option<&str>, shared: Arc<Shared>) -> Result<cpal::Stream, String> {
    let device = open_input(id)?;
    let supported = device
        .default_input_config()
        .map_err(|e| format!("The microphone cannot record: {e}"))?;
    let channels = supported.channels().max(1) as usize;
    shared
        .rate
        .store(supported.sample_rate(), Ordering::Relaxed);
    let stream = device
        .build_input_stream_raw(
            supported.config(),
            supported.sample_format(),
            move |data: &cpal::Data, _: &cpal::InputCallbackInfo| {
                let Some(block) = to_f32(data) else { return };
                let mut peak = 0.0f32;
                let mut mono = Vec::with_capacity(block.len() / channels);
                for frame in block.chunks_exact(channels) {
                    let v = frame.iter().sum::<f32>() / channels as f32;
                    peak = peak.max(frame.iter().fold(0.0f32, |a, s| a.max(s.abs())));
                    mono.push(v);
                }
                shared
                    .peak
                    .fetch_max(peak.min(1.0).to_bits(), Ordering::Relaxed);
                if shared.recording.load(Ordering::Acquire)
                    && let Ok(mut clip) = shared.clip.try_lock()
                {
                    clip.extend_from_slice(&mono);
                }
            },
            |_: cpal::Error| {},
            None,
        )
        .map_err(|e| format!("The microphone could not be opened: {e}"))?;
    stream
        .play()
        .map_err(|e| format!("The microphone could not start: {e}"))?;
    Ok(stream)
}

impl Listen {
    pub fn start(id: Option<&str>) -> Result<Listen, String> {
        let shared = Arc::new(Shared::default());
        let (stop, stopped) = channel::<()>();
        let (ready_tx, ready) = channel::<Result<(), String>>();
        let id = id.map(str::to_string);
        let thread_shared = shared.clone();
        let thread = std::thread::spawn(move || match build_input(id.as_deref(), thread_shared) {
            Ok(stream) => {
                let _ = ready_tx.send(Ok(()));
                let _ = stopped.recv();
                drop(stream);
            }
            Err(e) => {
                let _ = ready_tx.send(Err(e));
            }
        });
        match ready.recv() {
            Ok(Ok(())) => Ok(Listen {
                shared,
                stop: Some(stop),
                thread: Some(thread),
            }),
            Ok(Err(e)) => {
                let _ = thread.join();
                Err(e)
            }
            Err(_) => Err("The microphone thread failed.".into()),
        }
    }

    pub fn level(&self) -> f32 {
        f32::from_bits(self.shared.peak.swap(0, Ordering::Relaxed))
    }

    pub fn phase(&self) -> TestPhase {
        (*self.shared.phase.lock().unwrap()).unwrap_or(TestPhase::Idle)
    }

    pub fn test(&self) {
        {
            let mut phase = self.shared.phase.lock().unwrap();
            if phase.is_some() {
                return;
            }
            *phase = Some(TestPhase::Recording(0.0));
        }
        self.shared.clip.lock().unwrap().clear();
        self.shared.recording.store(true, Ordering::Release);
        let shared = self.shared.clone();
        std::thread::spawn(move || {
            play::run_test(&shared);
            shared.finish();
        });
    }
}

impl Drop for Listen {
    fn drop(&mut self) {
        self.shared.closed.store(true, Ordering::Release);
        self.stop.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
