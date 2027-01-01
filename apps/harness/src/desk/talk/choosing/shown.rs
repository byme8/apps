use crate::desk::talk::Talk;
use crate::harness::Harness;
use crate::link::compose::options::{
    AgentLook, AgentOption, Level, LevelGroup, Options, OtherAgent, Role, Worth,
};
use crate::server::event::{ConfigOption, OptionValue};
use crate::thread::options::{DEFAULT, EFFORT, FAST, MODE, MODEL};

const SUMMARY_IDS: [&str; 2] = [MODEL, EFFORT];
const NOT_PICKED: &str = "not picked";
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

fn without_mode(mut option: ConfigOption) -> ConfigOption {
    if option.id == MODE {
        option.value = None;
        option.running = None;
    }
    option
}

fn running(option: &ConfigOption, is_in_turn: bool) -> Option<&str> {
    option.running_name().filter(|_| is_in_turn)
}

fn shown(option: &ConfigOption, is_in_turn: bool, is_due: bool) -> AgentOption {
    AgentOption {
        id: option.id.clone(),
        name: option.name.clone(),
        description: option.description.clone(),
        role: role(option),
        worth: option.value.clone().map(|value| match value {
            OptionValue::Choice(value) => Worth::Choice { value },
            OptionValue::Switch(is_on) => Worth::Switch { is_on },
        }),
        is_due: is_due && option.id == MODE,
        running: running(option, is_in_turn).map(str::to_string),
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

fn look(harness: &Harness) -> AgentLook {
    AgentLook {
        name: harness.name.clone(),
        colour: harness.colour.clone(),
        icon: harness.icon.clone(),
    }
}

impl Talk {
    pub(super) fn ready_others(&self) -> Vec<OtherAgent> {
        let others = self.offers.others.iter().map(|other| {
            let offer = other.offer.as_ref();
            let mut options = offer.iter().flat_map(|offer| &offer.options);
            let models = options.find(|option| is_column(option, MODEL));
            OtherAgent {
                id: other.harness.id.clone(),
                look: look(&other.harness),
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
        let is_due = self.thread.mode_due().is_some();
        let options = self.thread.options().list().iter().cloned();
        let options = options.map(|option| if is_due { without_mode(option) } else { option });
        let options: Vec<ConfigOption> = options.collect();
        let is_in_turn = self.thread.in_turn();
        let shows_own = others.is_empty() || self.harness().is_none_or(Harness::is_ready);
        let agent = (!others.is_empty()).then(|| self.thread.agent().to_string());
        let named = options.iter().map(|option| {
            if is_due && option.id == MODE {
                return format!("{}: {NOT_PICKED}", option.name);
            }
            let current = format!("{}: {}", option.name, option.current_name());
            match running(option, is_in_turn) {
                Some(running) => format!("{current} from the next turn, {running} until then"),
                None => current,
            }
        });
        let (model, effort) = summary(&options);
        Options {
            model,
            effort,
            about: agent.into_iter().chain(named).collect(),
            blocked,
            agent: self.thread.harness().to_string(),
            look: self.harness().map_or_else(
                || AgentLook {
                    name: self.thread.agent().to_string(),
                    colour: String::new(),
                    icon: None,
                },
                look,
            ),
            shows_own,
            own: options
                .iter()
                .filter(|_| shows_own)
                .map(|option| shown(option, is_in_turn, is_due))
                .collect(),
            others,
        }
    }
}
