use super::offer::{Found, MODEL, Offer, column, finds, is_current, lines};
use crate::harness::Harness;
use crate::server::event::ConfigOption;
use crate::thread::Thread;
use crate::thread::opening::offer;

const DEFAULT_MODEL: &str = "Default model";
const LABEL: &str = "Model";

pub struct Other {
    pub harness: Harness,
    pub offer: Option<offer::Offer>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub harness: String,
    pub value: Option<String>,
}

pub struct Shown<'a> {
    pub choice: Choice,
    pub name: &'a str,
    pub agent: Option<&'a str>,
    pub about: Option<&'a str>,
    pub is_current: bool,
    pub number: Option<usize>,
    pub is_blocked: bool,
}

pub enum Line<'a> {
    Agent(&'a str),
    Blocked(String),
    Group(&'a str),
    Value(Shown<'a>),
}

struct Agent<'a> {
    id: &'a str,
    name: &'a str,
    models: Option<&'a ConfigOption>,
    is_own: bool,
}

pub struct Agents<'a> {
    pub own: Offer<'a>,
    list: Vec<Agent<'a>>,
    has_others: bool,
    blocked: Option<String>,
}

impl<'a> Agents<'a> {
    pub fn of(thread: &'a Thread, harness: Option<&'a Harness>, others: &'a [Other]) -> Self {
        let has_others = !others.is_empty();
        let shows_own = !has_others || harness.is_none_or(Harness::is_ready);
        let options = if shows_own {
            thread.options().list()
        } else {
            &[]
        };
        let own = Offer::of(options);
        let first = shows_own.then(|| Agent {
            id: thread.harness(),
            name: thread.agent(),
            models: own.models,
            is_own: true,
        });
        let others = others.iter().map(|Other { harness, offer }| {
            let offer = offer.as_ref();
            Agent {
                id: &harness.id,
                name: &harness.name,
                models: offer.and_then(|offer| column(&offer.options, MODEL)),
                is_own: false,
            }
        });
        let reason = || format!("Can be picked when {} has finished.", thread.agent());
        Self {
            list: first.into_iter().chain(others).collect(),
            own,
            has_others,
            blocked: (!thread.can_switch()).then(reason),
        }
    }

    pub fn has_models(&self) -> bool {
        self.own.models.is_some() || self.has_others
    }

    pub fn label(&self) -> &'a str {
        self.own.models.map_or(LABEL, |models| &models.name)
    }

    pub fn blocked(&self) -> Option<&str> {
        self.blocked.as_deref()
    }

    pub fn order(&self) -> Vec<String> {
        self.list.iter().map(|agent| agent.id.to_string()).collect()
    }

    pub fn models(&self, order: &[String], query: &str) -> Vec<Line<'a>> {
        let place = |agent: &&Agent| order.iter().position(|id| id == agent.id);
        let mut agents: Vec<&Agent> = self.list.iter().collect();
        agents.sort_by_key(|agent| place(agent).unwrap_or(usize::MAX));
        let mut shown = Vec::new();
        let mut count = 0;
        for agent in agents {
            let name = self.has_others.then_some(agent.name);
            let blocked = self.blocked.as_ref().filter(|_| !agent.is_own);
            let mut found = agent.lines(query, name);
            if found.is_empty() {
                continue;
            }
            for line in &mut found {
                if let Line::Value(value) = line {
                    value.is_blocked = blocked.is_some();
                    value.number = blocked.is_none().then_some(count);
                    count += usize::from(blocked.is_none());
                }
            }
            shown.extend(name.map(Line::Agent));
            shown.extend(blocked.cloned().map(Line::Blocked));
            shown.extend(found);
        }
        shown
    }

    pub fn efforts(&self) -> Vec<Line<'a>> {
        let own = self.list.iter().find(|agent| agent.is_own);
        let found = own.zip(self.own.effort);
        found.map_or_else(Vec::new, |(own, effort)| own.values(effort, "", None))
    }
}

impl<'a> Agent<'a> {
    fn lines(&self, query: &str, name: Option<&'a str>) -> Vec<Line<'a>> {
        if let Some(models) = self.models {
            return self.values(models, query, name);
        }
        let is_shown = name.is_some() && finds(&[DEFAULT_MODEL, self.name], query);
        let default = is_shown.then(|| Line::Value(self.shown(None, DEFAULT_MODEL, name)));
        default.into_iter().collect()
    }

    fn shown(&self, value: Option<String>, name: &'a str, agent: Option<&'a str>) -> Shown<'a> {
        Shown {
            is_current: self.is_own && value.is_none(),
            choice: Choice {
                harness: self.id.to_string(),
                value,
            },
            name,
            agent,
            about: None,
            number: None,
            is_blocked: false,
        }
    }

    fn values(
        &self,
        option: &'a ConfigOption,
        query: &str,
        name: Option<&'a str>,
    ) -> Vec<Line<'a>> {
        let found = lines(option, query, name).into_iter();
        let found = found.map(|found| match found {
            Found::Group(group) => Line::Group(group),
            Found::Value(named) => Line::Value(Shown {
                is_current: self.is_own && is_current(option, named),
                about: named.description.as_deref(),
                ..self.shown(Some(named.value.clone()), &named.name, name)
            }),
        });
        found.collect()
    }
}
