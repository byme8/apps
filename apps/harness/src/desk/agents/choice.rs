use super::joined;
use crate::harness::Harness;
use crate::server::event::{NamedValue, OptionValue};
use crate::server::harness_call::Wished;
use crate::thread::opening::Picked;
use crate::thread::opening::offer::Offer;
use crate::thread::options::{EFFORT, MODEL};

pub fn is_named(name: &str, wanted: &str) -> bool {
    name.to_lowercase() == wanted.trim().to_lowercase()
}

pub fn agent<'a>(harnesses: &'a [Harness], wanted: &str, own: &str) -> Result<&'a Harness, String> {
    let mut known = harnesses.iter();
    let is_wanted =
        |harness: &&Harness| is_named(&harness.id, wanted) || is_named(&harness.name, wanted);
    let lead = match known.find(is_wanted) {
        Some(harness) if harness.is_ready() || harness.id == own => return Ok(harness),
        Some(harness) => format!("{} is not ready on this computer", harness.name),
        None => format!("There is no agent “{wanted}”"),
    };
    let ready = harnesses.iter().filter(|harness| harness.is_ready());
    let ready: Vec<String> = ready
        .map(|harness| format!("{} “{}”", harness.id, harness.name))
        .collect();
    Err(format!(
        "{lead}, so no thread was started. Ready are: {}.",
        joined(&ready)
    ))
}

pub fn models(offer: Option<&Offer>) -> Vec<&NamedValue> {
    let options = offer.map_or(&[][..], |offer| &offer.options);
    let models = options.iter().filter(|option| option.id == MODEL);
    models.flat_map(|option| option.values()).collect()
}

fn model_named(models: &[&NamedValue], wanted: &str, agent: &str) -> Result<String, String> {
    if models.is_empty() {
        return Err(format!(
            "{agent} has no models to choose from, so no thread was started. Leave model out."
        ));
    }
    let mut offered = models.iter();
    let exact = offered.clone().find(|model| model.value == wanted.trim());
    let found = exact.or_else(|| {
        offered.find(|model| is_named(&model.value, wanted) || is_named(&model.name, wanted))
    });
    found.map(|model| model.value.clone()).ok_or_else(|| {
        let values: Vec<&str> = models.iter().map(|model| model.value.as_str()).collect();
        format!(
            "{agent} has no model “{wanted}”, so no thread was started. Its models: {}. list_agents shows those of other agents.",
            joined(&values)
        )
    })
}

fn efforts_of_all(models: &[&NamedValue]) -> Option<Vec<String>> {
    let mut all: Vec<String> = Vec::new();
    for model in models {
        for effort in model.efforts.as_ref()? {
            if !all.contains(effort) {
                all.push(effort.clone());
            }
        }
    }
    (!models.is_empty()).then_some(all)
}

fn effort_named(known: Option<&[String]>, wanted: &str, whose: &str) -> Result<String, String> {
    let Some(known) = known else {
        return Ok(wanted.trim().to_string());
    };
    if known.is_empty() {
        return Err(format!(
            "“{whose}” has no efforts, so no thread was started. Leave effort out."
        ));
    }
    let mut offered = known.iter();
    let found = offered.find(|effort| is_named(effort, wanted));
    found.cloned().ok_or_else(|| {
        format!(
            "“{whose}” has no effort “{wanted}”, so no thread was started. Its efforts: {}.",
            joined(known)
        )
    })
}

pub fn chosen<'a>(picks: &'a Picked, option: &str) -> Option<&'a str> {
    match picks.get(option)? {
        OptionValue::Choice(value) => Some(value),
        OptionValue::Switch(_) => None,
    }
}

pub fn picks(
    wished: &Wished,
    mut picks: Picked,
    harness: &Harness,
    offer: Option<&Offer>,
) -> Result<Picked, String> {
    let models = models(offer);
    if let Some(wanted) = &wished.model {
        let model = model_named(&models, wanted, &harness.name)?;
        picks.insert(MODEL.to_string(), OptionValue::Choice(model));
    }
    let current = chosen(&picks, MODEL);
    let model = current.and_then(|value| models.iter().find(|model| model.value == value));
    let (known, whose) = match model {
        Some(model) => (model.efforts.clone(), model.name.as_str()),
        None if current.is_none() => (efforts_of_all(&models), harness.name.as_str()),
        None => (None, harness.name.as_str()),
    };
    if let Some(wanted) = &wished.effort {
        let effort = effort_named(known.as_deref(), wanted, whose)?;
        picks.insert(EFFORT.to_string(), OptionValue::Choice(effort));
    } else if wished.model.is_some()
        && let Some(known) = known
    {
        let has_it = |effort: &str| known.iter().any(|known| known == effort);
        if !chosen(&picks, EFFORT).is_some_and(has_it) {
            picks.remove(EFFORT);
        }
    }
    Ok(picks)
}
