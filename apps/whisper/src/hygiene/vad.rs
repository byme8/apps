const SILENCE_DB: f32 = -120.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VadTuning {
    pub frame_seconds: f64,
    pub speech_above_noise_floor_db: f32,
    pub minimum_peak_db: f32,
    pub noise_floor_percentile: f64,
    pub minimum_speech_frames: usize,
    pub continuous_speech_db: f32,
}

impl Default for VadTuning {
    fn default() -> Self {
        VadTuning {
            frame_seconds: 0.030,
            speech_above_noise_floor_db: 8.0,
            minimum_peak_db: -60.0,
            noise_floor_percentile: 0.10,
            minimum_speech_frames: 4,
            continuous_speech_db: -35.0,
        }
    }
}

pub fn has_speech(samples: &[f32], sample_rate: u32) -> bool {
    has_speech_with(samples, sample_rate, &VadTuning::default())
}

pub fn has_speech_with(samples: &[f32], sample_rate: u32, tuning: &VadTuning) -> bool {
    if sample_rate == 0 || tuning.frame_seconds <= 0.0 {
        return false;
    }
    let frame_length = ((sample_rate as f64 * tuning.frame_seconds).round() as usize).max(1);
    if samples.len() < frame_length {
        return false;
    }

    let levels: Vec<f32> = samples.chunks_exact(frame_length).map(level_of).collect();
    let mut sorted = levels.clone();
    sorted.sort_by(f32::total_cmp);
    let last = sorted.len() - 1;
    let position = (last as f64 * tuning.noise_floor_percentile).round() as usize;
    let noise_floor = sorted[position.min(last)];
    let peak = sorted[last];

    let speech_level = noise_floor + tuning.speech_above_noise_floor_db;
    let speech_frames = levels.iter().filter(|l| **l >= speech_level).count();

    let stands_out =
        speech_frames >= tuning.minimum_speech_frames && peak >= tuning.minimum_peak_db;
    let uniformly_loud =
        noise_floor >= tuning.continuous_speech_db && levels.len() >= tuning.minimum_speech_frames;
    stands_out || uniformly_loud
}

fn level_of(frame: &[f32]) -> f32 {
    let sum_of_squares: f64 = frame.iter().map(|s| f64::from(*s) * f64::from(*s)).sum();
    let mean_square = sum_of_squares / frame.len() as f64;
    if mean_square <= 0.0 {
        return SILENCE_DB;
    }
    ((10.0 * mean_square.log10()) as f32).max(SILENCE_DB)
}
