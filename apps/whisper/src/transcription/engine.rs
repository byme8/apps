use std::fmt;
use std::path::{Path, PathBuf};

use whisper_rs::{
    FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperError,
    WhisperState,
};

use crate::language::Language;
use crate::transcription::prompt::{Prompt, vocabulary_prompt};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    MetalCoreMl,
    Metal,
    Vulkan,
    Cuda,
    Cpu,
}

impl Backend {
    pub fn label(self) -> &'static str {
        match self {
            Backend::MetalCoreMl => "Metal + Core ML",
            Backend::Metal => "Metal",
            Backend::Vulkan => "Vulkan",
            Backend::Cuda => "CUDA",
            Backend::Cpu => "CPU",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscribeError(pub String);

impl fmt::Display for TranscribeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<WhisperError> for TranscribeError {
    fn from(error: WhisperError) -> Self {
        TranscribeError(error.to_string())
    }
}

pub struct Transcriber {
    context: WhisperContext,
    state: WhisperState,
    backend: Backend,
}

const SAMPLE_RATE: usize = 16_000;
const WINDOW_SECONDS: usize = 30;

impl Transcriber {
    pub fn load(model_path: &Path) -> Result<Transcriber, TranscribeError> {
        let mut gpu = WhisperContextParameters::default();
        gpu.use_gpu(true).flash_attn(true);
        let mut cpu = WhisperContextParameters::default();
        cpu.use_gpu(false);
        let (context, backend) = match WhisperContext::new_with_params(model_path, gpu) {
            Ok(context) if has_gpu_device() => (context, gpu_backend(model_path)),
            Ok(context) => (context, Backend::Cpu),
            Err(_) => (
                WhisperContext::new_with_params(model_path, cpu)?,
                Backend::Cpu,
            ),
        };
        let state = context.create_state()?;
        Ok(Transcriber {
            context,
            state,
            backend,
        })
    }

    pub fn backend(&self) -> Backend {
        self.backend
    }

    pub fn prompt(&self, vocabulary: &[String]) -> Prompt {
        let terms: Vec<String> = vocabulary
            .iter()
            .map(|term| term.replace('\0', ""))
            .collect();
        let budget = usize::try_from(self.context.n_text_ctx() / 2 - 1).unwrap_or(0);
        vocabulary_prompt(&terms, budget, &|text| {
            self.count_tokens(&decoder_prompt(text))
        })
    }

    fn count_tokens(&self, text: &str) -> usize {
        self.context
            .tokenize(text, text.len() + 1)
            .map_or(usize::MAX, |tokens| tokens.len())
    }

    pub fn transcribe(
        &mut self,
        samples: &[f32],
        language: Language,
        vocabulary: &[String],
    ) -> Result<String, TranscribeError> {
        let prompt = self
            .prompt(vocabulary)
            .text
            .map(|text| decoder_prompt(&text));
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_n_threads(thread_count());
        params.set_language(Some(language.code()));
        params.set_detect_language(false);
        params.set_translate(false);
        params.set_no_context(true);
        params.set_no_timestamps(samples.len() <= WINDOW_SECONDS * SAMPLE_RATE);
        params.set_temperature(0.0);
        params.set_temperature_inc(0.0);
        params.set_suppress_blank(true);
        params.set_suppress_nst(true);
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        if let Some(prompt) = &prompt {
            params.set_initial_prompt(prompt);
        }
        self.state.full(params, samples)?;
        let mut text = String::new();
        for segment in self.state.as_iter() {
            text.push_str(&segment.to_str_lossy()?);
        }
        Ok(text.trim().to_owned())
    }
}

fn decoder_prompt(text: &str) -> String {
    format!(" {}", text.trim())
}

fn thread_count() -> i32 {
    std::thread::available_parallelism().map_or(4, |count| count.get().clamp(1, 8) as i32)
}

#[cfg(target_os = "windows")]
fn has_gpu_device() -> bool {
    !whisper_rs::vulkan::list_devices().is_empty()
}

#[cfg(not(target_os = "windows"))]
fn has_gpu_device() -> bool {
    cfg!(target_os = "macos") || cfg!(feature = "cuda")
}

fn gpu_backend(model_path: &Path) -> Backend {
    if cfg!(target_os = "macos") {
        if coreml_encoder_dir(model_path).is_dir() {
            Backend::MetalCoreMl
        } else {
            Backend::Metal
        }
    } else if cfg!(feature = "cuda") {
        Backend::Cuda
    } else if cfg!(target_os = "windows") {
        Backend::Vulkan
    } else {
        Backend::Cpu
    }
}

fn coreml_encoder_dir(model_path: &Path) -> PathBuf {
    model_path.with_file_name(format!(
        "{}-encoder.mlmodelc",
        model_path.file_stem().unwrap_or_default().to_string_lossy()
    ))
}
