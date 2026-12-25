use crate::server::event::{ConfigOption, NamedValue, OptionValue};

pub const MODEL: &str = "model";
pub const EFFORT: &str = "effort";
pub const FAST: &str = "fast";
pub const MODE: &str = "mode";

pub struct Offer<'a> {
    pub models: Option<&'a ConfigOption>,
    pub effort: Option<&'a ConfigOption>,
    pub switches: Vec<&'a ConfigOption>,
    pub choices: Vec<&'a ConfigOption>,
}

pub fn column<'a>(options: &'a [ConfigOption], id: &str) -> Option<&'a ConfigOption> {
    options
        .iter()
        .find(|option| option.id == id && !option.is_switch() && option.values().next().is_some())
}

impl<'a> Offer<'a> {
    pub fn of(options: &'a [ConfigOption]) -> Self {
        let models = column(options, MODEL);
        let effort = column(options, EFFORT);
        let is_column = |option: &ConfigOption| {
            let mut columns = models.into_iter().chain(effort);
            columns.any(|column| std::ptr::eq(column, option))
        };
        let rest = options.iter().filter(|option| !is_column(option));
        let (switches, choices) = rest.partition(|option| option.is_switch());
        Self {
            models,
            effort,
            switches,
            choices,
        }
    }

    pub fn has_foot(&self) -> bool {
        !self.switches.is_empty() || !self.choices.is_empty()
    }
}

pub enum Found<'a> {
    Group(&'a str),
    Value(&'a NamedValue),
}

pub fn finds(names: &[&str], query: &str) -> bool {
    let sought = names.join(" ").to_lowercase();
    query.split_whitespace().all(|word| sought.contains(word))
}

pub fn lines<'a>(option: &'a ConfigOption, query: &str, agent: Option<&str>) -> Vec<Found<'a>> {
    let mut lines = Vec::new();
    for group in &option.groups {
        let name = group.name.as_deref();
        let around = [name.unwrap_or_default(), agent.unwrap_or_default()];
        let mut shown = group
            .values
            .iter()
            .filter(|named| finds(&[&named.name, around[0], around[1]], query))
            .peekable();
        if shown.peek().is_some() {
            lines.extend(name.map(Found::Group));
        }
        lines.extend(shown.map(Found::Value));
    }
    lines
}

pub fn is_current(option: &ConfigOption, named: &NamedValue) -> bool {
    matches!(&option.value, Some(OptionValue::Choice(value)) if *value == named.value)
}
