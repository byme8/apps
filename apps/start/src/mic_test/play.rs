use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};

use super::{Shared, TEST_SECONDS, TestPhase};

const GRACE: Duration = Duration::from_secs(3);

fn set_phase(shared: &Shared, phase: TestPhase) {
    *shared.phase.lock().unwrap() = Some(phase);
}

fn stalled(shared: &Shared, started: Instant, budget: Duration) -> bool {
    shared.closed.load(Ordering::Acquire) || started.elapsed() > budget
}

pub(super) fn run_test(shared: &Shared) {
    let rate = shared.rate.load(Ordering::Relaxed).max(1) as usize;
    let target = rate * TEST_SECONDS;
    let started = Instant::now();
    let budget = Duration::from_secs(TEST_SECONDS as u64) + GRACE;
    loop {
        let have = shared.clip.lock().unwrap().len();
        if have >= target {
            break;
        }
        if stalled(shared, started, budget) {
            shared.recording.store(false, Ordering::Release);
            return;
        }
        set_phase(shared, TestPhase::Recording(have as f32 / target as f32));
        std::thread::sleep(Duration::from_millis(30));
    }
    shared.recording.store(false, Ordering::Release);
    let clip = std::mem::take(&mut *shared.clip.lock().unwrap());
    let _ = play(shared, &clip, rate as u32);
}

fn resample(clip: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to || clip.is_empty() {
        return clip.to_vec();
    }
    let step = from as f64 / to as f64;
    let len = (clip.len() as f64 / step) as usize;
    (0..len)
        .map(|i| {
            let at = i as f64 * step;
            let a = at as usize;
            let b = (a + 1).min(clip.len() - 1);
            let t = (at - a as f64) as f32;
            clip[a] * (1.0 - t) + clip[b] * t
        })
        .collect()
}

fn play(shared: &Shared, clip: &[f32], rate: u32) -> Result<(), String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("No playback device is available.")?;
    let supported = device.default_output_config().map_err(|e| e.to_string())?;
    let samples = Arc::new(resample(clip, rate, supported.sample_rate()));
    let pos = Arc::new(AtomicUsize::new(0));
    let config = supported.config();
    let stream = match supported.sample_format() {
        SampleFormat::F32 => output::<f32>(&device, config, samples.clone(), pos.clone()),
        SampleFormat::I16 => output::<i16>(&device, config, samples.clone(), pos.clone()),
        SampleFormat::I32 => output::<i32>(&device, config, samples.clone(), pos.clone()),
        SampleFormat::U16 => output::<u16>(&device, config, samples.clone(), pos.clone()),
        other => Err(format!("Playback format {other} is not supported.")),
    }?;
    stream.play().map_err(|e| e.to_string())?;
    let total = samples.len().max(1);
    let started = Instant::now();
    let budget =
        Duration::from_secs_f64(total as f64 / supported.sample_rate().max(1) as f64) + GRACE;
    loop {
        let at = pos.load(Ordering::Relaxed);
        if at >= samples.len() || stalled(shared, started, budget) {
            break;
        }
        set_phase(shared, TestPhase::Playing(at as f32 / total as f32));
        std::thread::sleep(Duration::from_millis(30));
    }
    std::thread::sleep(Duration::from_millis(150));
    Ok(())
}

fn output<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    samples: Arc<Vec<f32>>,
    pos: Arc<AtomicUsize>,
) -> Result<cpal::Stream, String> {
    let channels = config.channels.max(1) as usize;
    device
        .build_output_stream::<T, _, _>(
            config,
            move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
                let mut at = pos.load(Ordering::Relaxed);
                for frame in out.chunks_mut(channels) {
                    let v = samples.get(at).copied().unwrap_or(0.0).clamp(-1.0, 1.0);
                    frame.fill(T::from_sample(v));
                    at += 1;
                }
                pos.store(at.min(samples.len()), Ordering::Relaxed);
            },
            |_: cpal::Error| {},
            None,
        )
        .map_err(|e| format!("Playback could not open: {e}"))
}
