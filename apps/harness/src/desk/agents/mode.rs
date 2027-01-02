use super::{choice, joined};
use crate::desk::Desk;
use crate::harness::level::Level;
use crate::harness::{Harness, Mode};
use crate::server::event::OptionValue;
use crate::thread::ThreadId;
use crate::thread::opening::offer::Offer;
use crate::thread::options::MODE;

const SO: &str = "so no thread was started";

pub struct Allowed {
    pub own: Option<String>,
    pub level: Level,
    pub default: Option<String>,
}

impl Allowed {
    fn is_default(&self, mode: &Mode) -> bool {
        self.default.as_ref() == Some(&mode.value)
    }

    fn lets(&self, mode: &Mode) -> bool {
        mode.level <= self.level || self.is_default(mode)
    }
}

pub struct Asked<'a> {
    pub harness: &'a Harness,
    pub offer: Option<&'a Offer>,
    pub model: Option<&'a str>,
    pub wished: Option<&'a str>,
    pub is_own: bool,
    pub is_task: bool,
}

impl Asked<'_> {
    fn lacks(&self, mode: &Mode) -> bool {
        let models = choice::models(self.offer);
        let mut models = models.iter();
        let model = models.find(|model| Some(model.value.as_str()) == self.model);
        model.is_some_and(|model| model.lacks.contains(&mode.value))
    }

    fn offers(&self, mode: &Mode) -> bool {
        let options = self.offer.map_or(&[][..], |offer| &offer.options);
        let mut options = options.iter();
        let is_listed = options
            .find(|option| option.id == MODE)
            .is_none_or(|option| {
                mode.is_limited || option.offers(&OptionValue::Choice(mode.value.clone()))
            });
        is_listed && !self.lacks(mode)
    }

    fn named(&self, wanted: &str) -> Option<&Mode> {
        let mut known = self.harness.modes.iter();
        let exact = known.clone().find(|mode| mode.value == wanted.trim());
        exact.or_else(|| {
            known.find(|mode| {
                choice::is_named(&mode.value, wanted) || choice::is_named(&mode.name, wanted)
            })
        })
    }

    fn sorted(&self, allowed: &Allowed) -> (Option<String>, String) {
        let offered = self.harness.modes.iter().filter(|mode| self.offers(mode));
        let mut offered: Vec<&Mode> = offered.collect();
        offered.sort_by_key(|mode| mode.level);
        let (valid, freer): (Vec<&Mode>, Vec<&Mode>) =
            offered.into_iter().partition(|mode| allowed.lets(mode));
        let valid = Some(joined(&names(&valid))).filter(|valid| !valid.is_empty());
        let freer = match names(&freer).as_slice() {
            [] => String::new(),
            [one] => format!(" {one} is freer than this thread."),
            many => format!(" Freer than this thread: {}.", joined(many)),
        };
        (valid, freer)
    }

    fn refusal(&self, lead: &str, allowed: &Allowed) -> String {
        let name = &self.harness.name;
        match self.sorted(allowed) {
            (Some(valid), freer) => format!("{lead}: {valid}.{freer}"),
            (None, freer) => {
                format!("This thread may not start {name} in any of its modes, {SO}.{freer}")
            }
        }
    }

    fn unnamed(&self, allowed: &Allowed) -> Result<&Mode, String> {
        let (taken, whose) = if self.is_own {
            (&allowed.own, "the mode of this thread")
        } else {
            (&allowed.default, "the default mode of the user")
        };
        let mode = taken.as_ref().and_then(|taken| self.harness.mode(taken));
        let Some(mode) = mode else {
            let lead = format!("{} needs a mode", self.harness.name);
            return Err(self.refusal(&lead, allowed));
        };
        if self.offers(mode) {
            return Ok(mode);
        }
        let lead = format!(
            "{}, {whose}, is not offered there, {SO}. Modes to name",
            mode.name
        );
        Err(self.refusal(&lead, allowed))
    }

    fn for_task(&self, allowed: &Allowed) -> Result<&Mode, String> {
        let of_main = allowed.own.as_ref().filter(|_| self.is_own);
        let known = of_main.into_iter().chain(&allowed.default);
        let mut known = known.filter_map(|mode| self.harness.mode(mode));
        if let Some(mode) = known.find(|mode| self.offers(mode)) {
            return Ok(mode);
        }
        let modes = self.harness.modes.iter();
        let strict = modes.filter(|mode| self.offers(mode) && mode.level <= allowed.level);
        let strictest = strict.min_by_key(|mode| (mode.level == Level::Plan, mode.level));
        let lead = format!("{} needs a mode", self.harness.name);
        strictest.ok_or_else(|| self.refusal(&lead, allowed))
    }

    pub fn agreed(&self, allowed: &Allowed) -> Result<&Mode, String> {
        let Some(wanted) = self.wished else {
            return if self.is_task {
                self.for_task(allowed)
            } else {
                self.unnamed(allowed)
            };
        };
        let lead = match self.named(wanted) {
            None => format!(
                "{} has no mode “{wanted}”, {SO}. Its modes",
                self.harness.name
            ),
            Some(mode) if !self.offers(mode) => {
                format!("{} is not offered there, {SO}. Valid modes", mode.name)
            }
            Some(mode) if !allowed.lets(mode) => "No thread was started. Valid modes".to_string(),
            Some(mode) => return Ok(mode),
        };
        Err(self.refusal(&lead, allowed))
    }
}

fn names(modes: &[&Mode]) -> Vec<String> {
    modes.iter().map(|mode| mode.name.clone()).collect()
}

pub fn line(harness: &Harness, offer: &Offer, allowed: &Allowed) -> String {
    let asked = Asked {
        harness,
        offer: Some(offer),
        model: None,
        wished: None,
        is_own: false,
        is_task: false,
    };
    let mut default = harness.modes.iter().filter(|mode| allowed.is_default(mode));
    let default = default.next().map_or_else(String::new, |mode| {
        format!(" The default mode of the user is {}.", mode.name)
    });
    let (valid, freer) = asked.sorted(allowed);
    let valid = valid.unwrap_or_else(|| "none".to_string());
    format!("- Modes: {valid}.{freer}{default}")
}

impl Desk {
    pub(super) fn allowed(&self, creator: ThreadId, harness: &str) -> Allowed {
        let default = self.store.saved().default_modes.get(harness).cloned();
        let unknown = Allowed {
            own: None,
            level: Level::UNKNOWN,
            default,
        };
        let known = self.talks.get(&creator).zip(self.store.thread(creator));
        let Some((talk, record)) = known else {
            return unknown;
        };
        if let Some(level) = talk.thread.mode_due() {
            return Allowed { level, ..unknown };
        }
        let mut agreed = talk.thread.options().agreed().iter();
        let Some(option) = agreed.find(|option| option.id == MODE) else {
            return unknown;
        };
        let running = option.running.iter().filter(|_| talk.thread.in_turn());
        let present = option.value.iter().chain(running);
        let levelled = present.filter_map(|mode| match mode {
            OptionValue::Choice(mode) => Some((self.level_in(&record.harness, mode), mode)),
            OptionValue::Switch(_) => None,
        });
        match levelled.min_by_key(|(level, _)| *level) {
            Some((level, mode)) => Allowed {
                own: Some(mode.clone()),
                level,
                ..unknown
            },
            None => unknown,
        }
    }
}
