use super::super::address::{self, Address};
use super::super::project::Project;
use super::super::symbol::Symbol;
use super::super::{Files, read};
use super::Change;
use super::refusal::Problem;
use super::space::{self, Runs};
use super::splice::Splice;

const LINES_MAX: usize = 10;

struct Target<'a> {
    inside: String,
    source: &'a str,
    symbol: &'a Symbol,
    shown: String,
    whole: String,
    address: String,
    around: Vec<String>,
}

pub fn resolve(
    project: &Project,
    files: &Files,
    change: &Change,
) -> Result<(String, Vec<Splice>), Problem> {
    match change {
        Change::Replace { address, text } => {
            let target = target(project, files, address, true)?;
            let splices = replace(&target, text)?;
            Ok((target.inside, splices))
        }
        Change::Text { address, old, new } => {
            let target = target(project, files, address, true)?;
            let splice = swap(&target, old, new)?;
            Ok((target.inside, vec![splice]))
        }
        Change::Delete { address } => {
            let target = target(project, files, address, true)?;
            let mut splices = delete(&target, space::runs(target.symbol, target.source));
            if let Some(first) = splices.first_mut() {
                first.deleted = Some(target.symbol.name.clone());
            }
            Ok((target.inside, splices))
        }
        Change::Insert {
            address,
            place,
            text,
        } => {
            let target = target(project, files, address, false)?;
            filled(text, &target.address)?;
            let long = target.symbol.kind.is_named() && target.whole.contains('\n');
            let runs = space::runs(target.symbol, target.source);
            let (at, text, body) = space::placed(target.source, &runs, *place, text, long);
            let splice = Splice {
                range: at..at,
                text,
                body: Some(body),
                of: target.address,
                in_container: !target.around.is_empty(),
                around: target.around,
                deleted: None,
                symbol: None,
            };
            Ok((target.inside, vec![splice]))
        }
        Change::Create { path, .. } => Err(format!("{path} is not a symbol.").into()),
    }
}

fn target<'a>(
    project: &Project,
    files: &'a Files,
    address: &str,
    needs_mark: bool,
) -> Result<Target<'a>, Problem> {
    let shown = read::read(project, files, address, 0)?;
    let asked = Address::parse(address)?;
    let inside = project.within_root(&project.locate(&asked.path)?)?;
    let file = files.get(project, &inside)?;
    let symbol = read::find(&file.symbols, &asked.name)
        .ok_or_else(|| format!("{address} is not there any more."))?;
    let whole = symbol.whole(&file.source);
    let plain = Address {
        path: project.shown(&inside),
        name: symbol.name.clone(),
        mark: None,
    }
    .to_string();
    match &asked.mark {
        None if needs_mark => {
            return Err(format!(
                "{plain} came without its mark. Read the symbol, then give the address with the \
                 mark that the read shows."
            )
            .into());
        }
        Some(mark) if !mark.eq_ignore_ascii_case(&address::mark(&whole)) => {
            return Err(Problem::Stale {
                address: plain,
                text: shown,
            });
        }
        _ => {}
    }
    let mut around = Vec::new();
    containers(&file.symbols, &symbol.name, &mut around);
    Ok(Target {
        inside,
        source: &file.source,
        symbol,
        shown,
        whole,
        address: plain,
        around,
    })
}

fn containers(symbols: &[Symbol], name: &str, around: &mut Vec<String>) -> bool {
    symbols.iter().any(|symbol| {
        if symbol.name == name {
            return true;
        }
        let holds = containers(&symbol.members, name, around);
        if holds {
            around.push(symbol.name.clone());
        }
        holds
    })
}

fn filled(text: &str, address: &str) -> Result<(), String> {
    if text.trim().is_empty() {
        return Err(format!("The new text for {address} is empty."));
    }
    Ok(())
}

fn replace(target: &Target, text: &str) -> Result<Vec<Splice>, Problem> {
    let address = &target.address;
    if !target.symbol.members.is_empty() {
        return Err(format!(
            "{address} is a container and cannot be replaced as a whole. Change a text inside \
             it, or edit its members by their own addresses."
        )
        .into());
    }
    if !target.shown.ends_with(&target.whole) {
        return Err(format!(
            "{address} is so long that it is read in parts, and cannot be replaced as a whole. \
             Change texts inside it."
        )
        .into());
    }
    filled(text, address)?;
    let mut runs = space::runs(target.symbol, target.source);
    let first = space::trimmed(target.source, &runs.remove(0));
    let text = space::with_ending(space::stripped(text), space::ending(target.source));
    let mut splices = vec![Splice {
        symbol: Some(first.clone()),
        range: first,
        body: Some(0..text.len()),
        text,
        of: address.clone(),
        around: target.around.clone(),
        in_container: !target.around.is_empty(),
        deleted: None,
    }];
    splices.extend(delete(target, runs));
    Ok(splices)
}

fn delete(target: &Target, runs: Runs) -> Vec<Splice> {
    runs.into_iter()
        .map(|range| Splice {
            range,
            text: String::new(),
            body: None,
            of: target.address.clone(),
            around: target.around.clone(),
            in_container: false,
            deleted: None,
            symbol: None,
        })
        .collect()
}

fn swap(target: &Target, old: &str, new: &str) -> Result<Splice, Problem> {
    let address = &target.address;
    if old.is_empty() {
        return Err(format!("The text to change in {address} is empty.").into());
    }
    let source = target.source;
    let mut places: Vec<_> = space::runs(target.symbol, source)
        .into_iter()
        .flat_map(|run| {
            space::matches(source, &run, old)
                .into_iter()
                .map(move |place| (place, run.clone()))
        })
        .collect();
    if places.len() > 1 {
        let mut lines: Vec<String> = places
            .iter()
            .take(LINES_MAX)
            .map(|(place, _)| space::line(source, place.start).to_string())
            .collect();
        lines.dedup();
        return Err(format!(
            "The text to change occurs {} times in {address}, in the file's lines {}. Give more \
             of the text around it.",
            places.len(),
            lines.join(", ")
        )
        .into());
    }
    let Some((range, run)) = places.pop() else {
        return Err(format!(
            "The text to change does not occur in {address}. Give it exactly as the read shows it."
        )
        .into());
    };
    let text = space::with_ending(new, space::ending(source));
    let mut around = target.around.clone();
    around.push(target.symbol.name.clone());
    Ok(Splice {
        range,
        body: Some(0..text.len()),
        text,
        of: address.clone(),
        around,
        in_container: !target.around.is_empty(),
        deleted: None,
        symbol: Some(run),
    })
}
