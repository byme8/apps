use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::{RecvTimeoutError, sync_channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample};

use crate::audio::PEAK_BUCKET;
use crate::devices;
use crate::flac;

#[derive(Default)]
pub struct Live {
    pub level: AtomicU32,
    pub frames: AtomicU64,
    pub rate: AtomicU32,
    pub device: Mutex<String>,
    pub log: Mutex<Vec<String>>,
    pub peaks: Mutex<Vec<(f32, f32)>>,
}

impl Live {
    fn say(&self, text: String) {
        self.log.lock().unwrap().push(text);
    }

    pub fn take_level(&self) -> f32 {
        f32::from_bits(self.level.swap(0, Ordering::Relaxed))
    }

    pub fn seconds(&self) -> f64 {
        self.frames.load(Ordering::Relaxed) as f64 / self.rate.load(Ordering::Relaxed).max(1) as f64
    }
}

pub struct Part {
    pub path: PathBuf,
    pub device: String,
    pub frames: u64,
    pub rate: u32,
}

pub struct Recording {
    pub live: Arc<Live>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<Vec<Part>>>,
}

impl Recording {
    pub fn start(ranked: Vec<String>, dir: PathBuf, stem: String) -> Result<Self, String> {
        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let live = Arc::new(Live::default());
        let stop = Arc::new(AtomicBool::new(false));
        let (l, s) = (live.clone(), stop.clone());
        let handle = std::thread::Builder::new()
            .name("recorder".into())
            .spawn(move || run(ranked, &dir, &stem, &l, &s))
            .map_err(|e| e.to_string())?;
        Ok(Self {
            live,
            stop,
            handle: Some(handle),
        })
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    pub fn stopping(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    pub fn finished(&mut self) -> Option<Vec<Part>> {
        if !self.handle.as_ref()?.is_finished() {
            return None;
        }
        self.handle.take()?.join().ok()
    }
}

fn run(ranked: Vec<String>, dir: &Path, stem: &str, live: &Live, stop: &AtomicBool) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut broken: HashSet<String> = HashSet::new();
    let mut waiting = false;
    while !stop.load(Ordering::Relaxed) {
        let present = devices::inputs();
        let usable: Vec<String> = ranked
            .iter()
            .filter(|id| !broken.contains(*id))
            .cloned()
            .collect();
        let Some(id) = devices::first_present(&usable, &present) else {
            if !waiting {
                live.say(
                    "No microphone from the priority list is connected. Waiting for one.".into(),
                );
                *live.device.lock().unwrap() = String::new();
                waiting = true;
            }
            std::thread::sleep(Duration::from_millis(300));
            continue;
        };
        waiting = false;
        let name = present
            .iter()
            .find(|m| m.id == id)
            .map(|m| m.name.clone())
            .unwrap_or_default();
        let n = parts.len() + 1;
        let file = if n == 1 {
            format!("{stem}.flac")
        } else {
            format!("{stem} ({n}).flac")
        };
        let path = dir.join(file);
        match record_part(&id, &name, &path, live, stop) {
            Ok((frames, rate)) if frames > 0 => parts.push(Part {
                path,
                device: name.clone(),
                frames,
                rate,
            }),
            Ok(_) => {
                let _ = std::fs::remove_file(&path);
            }
            Err(e) => {
                live.say(e);
                broken.insert(id);
                let _ = std::fs::remove_file(&path);
            }
        }
        if !stop.load(Ordering::Relaxed) {
            live.say(format!("Lost {name}. Switching to the next microphone."));
        }
    }
    parts
}

fn record_part(
    id: &str,
    name: &str,
    path: &Path,
    live: &Live,
    stop: &AtomicBool,
) -> Result<(u64, u32), String> {
    let device = devices::open(id).ok_or_else(|| format!("{name} is no longer available."))?;
    let supported = device
        .default_input_config()
        .map_err(|e| format!("{name} cannot record: {e}"))?;
    let (rate, channels) = (supported.sample_rate(), supported.channels());
    let (tx, rx) = sync_channel::<Vec<f32>>(512);
    let failed = Arc::new(AtomicBool::new(false));
    let failed_cb = failed.clone();
    let stream = device
        .build_input_stream_raw(
            supported.config(),
            supported.sample_format(),
            move |data: &cpal::Data, _: &cpal::InputCallbackInfo| {
                if let Some(block) = to_f32(data) {
                    let _ = tx.try_send(block);
                }
            },
            move |err: cpal::Error| {
                if !matches!(err.kind(), ErrorKind::Xrun | ErrorKind::RealtimeDenied) {
                    failed_cb.store(true, Ordering::Relaxed);
                }
            },
            None,
        )
        .map_err(|e| format!("{name} could not be opened: {e}"))?;
    stream
        .play()
        .map_err(|e| format!("{name} could not start: {e}"))?;
    live.rate.store(rate, Ordering::Relaxed);
    *live.device.lock().unwrap() = name.to_string();
    live.say(format!("Recording from {name} ({rate} Hz, {channels} ch)."));

    let ch = channels as usize;
    flac::write_stream(path, rate, channels, |sink| {
        let mut frames = 0u64;
        let mut bucket = (0.0f32, 0.0f32, 0u64);
        let mut checked = Instant::now();
        let mut take = |block: Vec<f32>, sink: &mut flac::FlacSink| -> Result<(), String> {
            sink.write(&block)?;
            let mut peak = 0.0f32;
            for frame in block.chunks_exact(ch) {
                let v = frame.iter().sum::<f32>() / ch as f32;
                peak = peak.max(v.abs());
                bucket = (bucket.0.min(v), bucket.1.max(v), bucket.2 + 1);
                if bucket.2 == PEAK_BUCKET {
                    live.peaks.lock().unwrap().push((bucket.0, bucket.1));
                    bucket = (0.0, 0.0, 0);
                }
            }
            frames += (block.len() / ch) as u64;
            live.frames
                .fetch_add((block.len() / ch) as u64, Ordering::Relaxed);
            live.level.fetch_max(peak.to_bits(), Ordering::Relaxed);
            Ok(())
        };
        loop {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(block) => take(block, sink)?,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            if stop.load(Ordering::Relaxed) {
                drop(stream);
                while let Ok(block) = rx.try_recv() {
                    take(block, sink)?;
                }
                break;
            }
            if failed.load(Ordering::Relaxed) {
                break;
            }
            if checked.elapsed() > Duration::from_secs(1) {
                checked = Instant::now();
                if !devices::inputs().iter().any(|m| m.id == id) {
                    break;
                }
            }
        }
        Ok((frames, rate))
    })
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
