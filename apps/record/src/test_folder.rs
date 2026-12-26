use std::path::{Path, PathBuf};

use crate::audio::Pcm;

pub struct Folder(PathBuf);

impl Folder {
    pub fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("a-record-test-{name}-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    pub fn wav(&self, name: &str, pcm: &Pcm) {
        let spec = hound::WavSpec {
            channels: pcm.channels,
            sample_rate: pcm.rate,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        };
        let mut writer = hound::WavWriter::create(self.file(name), spec).unwrap();
        for &sample in &pcm.samples {
            writer.write_sample(sample).unwrap();
        }
        writer.finalize().unwrap();
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
