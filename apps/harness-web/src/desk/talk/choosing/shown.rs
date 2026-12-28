use crate::desk::talk::Talk;
use crate::harness::Harness;
use crate::link::compose::options::{
    AgentOption, Level, LevelGroup, Options, OtherAgent, Role, Worth,
};
use crate::server::event::{ConfigOption, OptionValue};
use crate::thread::options::{DEFAULT, EFFORT, FAST, MODE, MODEL};

const SUMMARY_IDS: [&str; 2] = [MODEL, EFFORT];
const NOTHING_SUMMARISED: &str = "Options";

fn is_column(option: &ConfigOption, id: &str) -> bool {
    option.id == id && !option.is_switch() && option.values().next().is_some()
}

fn role(option: &ConfigOption) -> Role {
    if is_column(option, MODEL) {
        Role::Model
    } else if is_column(option, EFFORT) {
        Role::Effort
    } else if option.id == FAST && option.is_switch() {
        Role::Fast
    } else if option.id == MODE && !option.is_switch() {
        Role::Mode
    } else {
        Role::Other
    }
}

fn groups(option: &ConfigOption) -> Vec<LevelGroup> {
    let groups = option.groups.iter().map(|group| LevelGroup {
        name: group.name.clone(),
        levels: group
            .values
            .iter()
            .map(|named| Level {
                value: named.value.clone(),
                name: named.name.clone(),
                description: named.description.clone(),
            })
            .collect(),
    });
    groups.collect()
}

fn shown(option: &ConfigOption) -> AgentOption {
    AgentOption {
        id: option.id.clone(),
        name: option.name.clone(),
        description: option.description.clone(),
        role: role(option),
        worth: option.value.clone().map(|value| match value {
            OptionValue::Choice(value) => Worth::Choice { value },
            OptionValue::Switch(is_on) => Worth::Switch { is_on },
        }),
        groups: groups(option),
    }
}

fn summary(options: &[ConfigOption]) -> (String, Option<String>) {
    if options.is_empty() {
        return (DEFAULT.to_string(), None);
    }
    let ids = SUMMARY_IDS.iter();
    let shown = ids.filter_map(|id| options.iter().find(|option| option.id == *id));
    let shown: Vec<&ConfigOption> = shown.collect();
    let Some((first, rest)) = shown.split_first() else {
        return (NOTHING_SUMMARISED.to_string(), None);
    };
    let picked = rest.iter().filter(|option| option.value.is_some());
    let picked: Vec<&str> = picked.map(|option| option.current_name()).collect();
    (
        first.current_name().to_string(),
        (!picked.is_empty()).then(|| picked.join(" ")),
    )
}

impl Talk {
    pub(super) fn ready_others(&self) -> Vec<OtherAgent> {
        let others = self.offers.others.iter().map(|other| {
            let offer = other.offer.as_ref();
            let mut options = offer.iter().flat_map(|offer| &offer.options);
            let models = options.find(|option| is_column(option, MODEL));
            OtherAgent {
                id: other.harness.id.clone(),
                name: other.harness.name.clone(),
                models: models.map(groups).unwrap_or_default(),
            }
        });
        others.collect()
    }

    pub(super) fn shown_options(
        &self,
        others: Vec<OtherAgent>,
        blocked: Option<String>,
    ) -> Options {
        let options = self.thread.options().list();
        let shows_own = others.is_empty() || self.harness().is_none_or(Harness::is_ready);
        let agent = (!others.is_empty()).then(|| self.thread.agent().to_string());
        let named = options
            .iter()
            .map(|option| format!("{}: {}", option.name, option.current_name()));
        let (model, effort) = summary(options);
        Options {
            model,
            effort,
            about: agent.into_iter().chain(named).collect(),
            blocked,
            agent: self.thread.harness().to_string(),
            shows_own,
            own: options.iter().filter(|_| shows_own).map(shown).collect(),
            others,
        }
    }
}
