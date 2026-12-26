use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use super::Loaded;
use crate::audio::{self, Pcm};
use crate::flow::denoise::clean;
use crate::flow::key::RenderKey;
use crate::flow::render::{Control, Failure, render};

pub struct Finished {
    pub loaded: Arc<Loaded>,
    pub device: Option<(u32, Arc<Pcm>)>,
}

pub enum Outcome {
    Denoised(Arc<Pcm>),
    Rendered(Finished),
}

fn guarded<T>(run: impl FnOnce() -> Result<T, Failure>) -> Result<T, Failure> {
    catch_unwind(AssertUnwindSafe(run))
        .unwrap_or_else(|_| Err(Failure::Failed("the filters stopped unexpectedly".into())))
}

fn filtered(
    source: &Pcm,
    key: &RenderKey,
    models: &[Arc<Pcm>],
    control: &Control,
) -> Result<Pcm, Failure> {
    let kept = key.kept.as_deref().unwrap_or_default();
    render(source, &key.filters, kept, models, control)
}

pub fn denoise(
    source: &Pcm,
    key: &RenderKey,
    models: &[Arc<Pcm>],
    control: &Control,
) -> Result<Arc<Pcm>, Failure> {
    guarded(|| {
        let dry = filtered(source, key, models, control)?;
        clean(dry, control).map(Arc::new)
    })
}

fn finish(
    source: &Pcm,
    key: &RenderKey,
    models: &[Arc<Pcm>],
    device_rate: Option<u32>,
    control: &Control,
) -> Result<Finished, Failure> {
    let pcm = Arc::new(filtered(source, key, models, control)?);
    let peaks = audio::peaks(&pcm);
    control.check()?;
    let device = match device_rate {
        Some(rate) if rate == pcm.rate => Some((rate, pcm.clone())),
        Some(rate) => {
            let resampled = Pcm::clone(&pcm).resample(rate).map_err(Failure::Failed)?;
            Some((rate, Arc::new(resampled)))
        }
        None => None,
    };
    Ok(Finished {
        loaded: Arc::new(Loaded { pcm, peaks }),
        device,
    })
}

pub fn work(
    source: &Pcm,
    key: &RenderKey,
    models: &[Arc<Pcm>],
    device_rate: Option<u32>,
    control: &Control,
) -> Result<Finished, Failure> {
    guarded(|| finish(source, key, models, device_rate, control))
}
