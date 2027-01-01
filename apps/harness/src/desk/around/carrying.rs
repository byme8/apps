use super::switching::Switch;
use crate::desk::asking::DialogKind;
use crate::desk::{Desk, WindowName};
use crate::harness::level::{Level, as_strict};
use crate::harness::{Harness, Mode};
use crate::link::intent::Decision;
use crate::link::threads::Dialog;
use crate::server::event::OptionValue;
use crate::thread::options::{MODE, MODEL};

const LESS_FREE: Level = Level::Reviewed;
const ANOTHER: &str = "Pick another mode";

pub struct Carried {
    pub gone: String,
    pub level: Level,
    pub mode: Option<Mode>,
    pub is_equal: bool,
}

impl Desk {
    fn mode_name(&self, harness: &str, mode: &str) -> String {
        let mut known = self.harnesses.iter();
        let harness = known.find(|known| known.id == harness);
        let named = harness.and_then(|harness| harness.mode(mode));
        named.map_or(mode, |mode| &mode.name).to_string()
    }

    pub(in crate::desk) fn level_in(&self, harness: &str, mode: &str) -> Level {
        let mut known = self.harnesses.iter();
        let harness = known.find(|known| known.id == harness);
        harness.map_or(Level::UNKNOWN, |harness| harness.level_of(mode))
    }

    fn lacking(&self, switch: &Switch, harness: &Harness) -> Vec<String> {
        let kept = self.store.thread(switch.thread);
        let kept = kept.and_then(|record| record.picks.get(&harness.id)?.get(MODEL).cloned());
        let named = switch.model.clone().map(OptionValue::Choice);
        let Some(OptionValue::Choice(model)) = named.or(kept) else {
            return Vec::new();
        };
        let talk = self.talks.get(&switch.thread);
        talk.map_or_else(Vec::new, |talk| talk.lacks(&harness.id, &model))
    }

    pub(super) fn carried(&self, switch: &Switch, harness: &Harness) -> Option<Carried> {
        let (thread, left) = (switch.thread, self.store.thread(switch.thread)?);
        let due = self.talks.get(&thread)?.thread.mode_due();
        let present = match self.present_options(thread).remove(MODE) {
            Some(OptionValue::Choice(mode)) => Some(mode),
            Some(OptionValue::Switch(_)) | None => None,
        };
        let level = match (due, &present) {
            (Some(due), _) => due,
            (None, Some(mode)) => self.level_in(&left.harness, mode),
            (None, None) => return None,
        };
        let is_kept = level < Level::Free || switch.keeps_free;
        let level = if is_kept { level } else { LESS_FREE };
        let lacking = self.lacking(switch, harness);
        let modes = harness.modes.iter();
        let modes = modes.filter(|mode| !lacking.contains(&mode.value));
        let mode = as_strict(modes, level).cloned();
        Some(Carried {
            gone: present.map_or_else(String::new, |mode| self.mode_name(&left.harness, &mode)),
            level,
            is_equal: !is_kept || mode.as_ref().is_some_and(|mode| mode.level == level),
            mode,
        })
    }

    pub(in crate::desk) fn ask_or_hand_over(&mut self, window: WindowName, switch: Switch) {
        let Some(harness) = self.switchable(&switch).cloned() else {
            return;
        };
        let keeping = Switch {
            keeps_free: true,
            ..switch.clone()
        };
        let free = self.carried(&keeping, &harness);
        let free = free.and_then(|carried| carried.mode);
        let Some(free) = free.filter(|mode| mode.level == Level::Free) else {
            self.hand_over(&switch);
            return;
        };
        let instead = self.carried(&switch, &harness);
        let instead = instead.and_then(|carried| carried.mode);
        let instead =
            instead.map_or_else(|| ANOTHER.to_string(), |mode| format!("Use {}", mode.name));
        self.ask(window, DialogKind::Carry(switch), |number| {
            Dialog::Confirm {
                number,
                title: format!("Use {} in {}?", free.name, harness.name),
                about: None,
                sentences: vec![format!(
                    "This thread runs without asking. {} would never ask you there either.",
                    harness.name
                )],
                listed: Vec::new(),
                confirm: format!("Use {}", free.name),
                only_this: Some(instead),
                is_destructive: true,
            }
        });
    }

    pub(in crate::desk) fn decided_carry(&mut self, switch: Switch, choice: Decision) {
        match choice {
            Decision::Confirm => self.hand_over(&Switch {
                keeps_free: true,
                ..switch
            }),
            Decision::OnlyThis => self.hand_over(&switch),
            Decision::Cancel => {}
        }
    }

    pub(super) fn default_mode_of(&self, harness: &str) -> Option<OptionValue> {
        let default = self.store.saved().default_modes.get(harness);
        default.cloned().map(OptionValue::Choice)
    }
}

pub fn chosen(mode: &Mode) -> OptionValue {
    OptionValue::Choice(mode.value.clone())
}
