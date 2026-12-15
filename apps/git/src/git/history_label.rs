use super::history::{Known, Op};
use super::history_git::{Reflog, Stash};
use super::history_scan::Scan;

fn short(id: &str) -> &str {
    id.get(..8).unwrap_or(id)
}

fn is_id(text: &str) -> bool {
    text.len() >= 40 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

fn moves(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix("checkout: moving from ")?
        .split_once(" to ")
}

fn noise(text: &str) -> bool {
    text == "reset: moving to HEAD" || moves(text).is_some_and(|(from, to)| from == to)
}

fn part_of_rebase(text: &str) -> bool {
    let command = text.split(':').next().unwrap_or(text);
    command.starts_with("rebase")
        || (command.starts_with("pull")
            && ["(start)", "(pick)", "(finish)"]
                .iter()
                .any(|part| command.ends_with(part)))
}

fn name(entry: &Reflog) -> String {
    let text = entry.text.as_str();
    if let Some((_, to)) = moves(text) {
        let to = if is_id(to) { short(to) } else { to };
        return format!("Switched to {to}");
    }
    if part_of_rebase(text) && text.starts_with("rebase") {
        return "Rebased".into();
    }
    if text.starts_with("pull") {
        return "Pulled".into();
    }
    if text.starts_with("reset:") {
        return format!("Reset to {}", short(&entry.hash));
    }
    let (command, subject) = text.split_once(": ").unwrap_or((text, ""));
    match command {
        "commit" | "commit (initial)" | "commit (merge)" => format!("Committed: {subject}"),
        "commit (amend)" => format!("Amended: {subject}"),
        "commit (cherry-pick)" | "cherry-pick" => format!("Cherry-picked: {subject}"),
        _ => match command.strip_prefix("merge ") {
            Some(what) => format!("Merged {}", what.trim_start_matches("refs/heads/")),
            None => text.to_string(),
        },
    }
}

pub fn moved(known: &Known, scan: &Scan, reflog: &[Reflog]) -> String {
    let new: Vec<&Reflog> = reflog
        .iter()
        .take_while(|e| Some(&e.key) != known.reflog_top.as_ref())
        .filter(|e| !noise(&e.text))
        .collect();
    let Some(first) = new.first().filter(|e| !e.text.is_empty()) else {
        return match (&scan.head, &scan.branch) {
            (Some(head), _) => format!("HEAD moved to {}", short(head)),
            (None, Some(branch)) => format!("Switched to {branch}"),
            (None, None) => "HEAD moved".into(),
        };
    };
    let groups = new
        .iter()
        .enumerate()
        .filter(|(i, e)| *i == 0 || !(part_of_rebase(&e.text) && part_of_rebase(&new[i - 1].text)))
        .count();
    let label = name(first);
    match groups {
        0 | 1 => label,
        n => format!("{label} and {} more", n - 1),
    }
}

pub fn stashed(known: &Known, scan: &Scan, stashes: &[Stash]) -> Option<&'static str> {
    let top = stashes.first().map(|s| &s.id);
    if top == known.stash.as_ref() {
        return None;
    }
    if let Some(old) = &known.stash
        && !stashes.iter().any(|s| s.id == *old)
    {
        return Some("Stash applied");
    }
    let new = stashes.first()?;
    let branch = scan.branch.as_deref().unwrap_or("(no branch)");
    let ours = ["WIP on ", "On "].iter().any(|p| {
        new.text
            .strip_prefix(p)
            .and_then(|t| t.strip_prefix(branch))
            .is_some_and(|t| t.starts_with(':'))
    });
    (ours && Some(&new.parent) == scan.head.as_ref()).then_some("Stashed")
}

pub fn stopped(op: &Op, scan: &Scan) -> &'static str {
    match (op, scan.conflicted()) {
        (Op::Pull, true) => "Pull stopped with conflicts",
        (Op::Pull, false) => "Pull failed",
        (Op::CherryPick, true) => "Cherry-pick stopped with conflicts",
        (Op::CherryPick, false) => "Cherry-pick stopped",
        (Op::CherryPickAbort, _) => "Cherry-pick aborted",
        (Op::Merge, true) => "Merge stopped with conflicts",
        (Op::Merge, false) => "Merge failed",
        (Op::Commit, _) => "Commit failed",
        (Op::Checkout, _) => "Checkout failed",
        (Op::Restore { .. }, _) => "Restored",
    }
}
