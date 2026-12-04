use std::sync::Arc;

use flume::Receiver;
use gpui::SharedString;

use crate::elevation::{self, Launch};
use crate::end_task::{self, Outcome};
use crate::sample::{Identity, SampleResult, Sampler};
use crate::settings::Settings;

pub trait Effects: Send + Sync {
    fn end_all(&self, targets: Vec<(Identity, SharedString)>) -> Vec<(SharedString, Outcome)>;
    fn open_location(&self, path: &str) -> Result<(), String>;
    fn restart_elevated(&self, owner: isize) -> Result<Launch, String>;
}

pub struct System;

impl Effects for System {
    fn end_all(&self, targets: Vec<(Identity, SharedString)>) -> Vec<(SharedString, Outcome)> {
        end_task::end_all(targets)
    }

    fn open_location(&self, path: &str) -> Result<(), String> {
        end_task::open_location(path)
    }

    fn restart_elevated(&self, owner: isize) -> Result<Launch, String> {
        elevation::restart_elevated(owner)
    }
}

pub struct Boot {
    pub elevated: bool,
    pub settings: Settings,
    pub notice: Option<String>,
    pub sampler: Sampler,
    pub results: Receiver<SampleResult>,
    pub effects: Arc<dyn Effects>,
    pub scripted_clock: bool,
}

impl Boot {
    pub fn system(elevated: bool) -> Boot {
        let (settings, notice) = Settings::load();
        let (sampler, results) = Sampler::start(settings.speed.interval());
        Boot {
            elevated,
            settings,
            notice,
            sampler,
            results,
            effects: Arc::new(System),
            scripted_clock: false,
        }
    }
}
