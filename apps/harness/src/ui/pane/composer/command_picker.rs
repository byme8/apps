use std::ops::Range;

use super::picker::Row;
use crate::server::event::AgentCommand;

const SLASH: char = '/';

pub fn at(text: &str, caret: usize) -> Option<Range<usize>> {
    let written = text.strip_prefix(SLASH)?;
    let length = written.find(char::is_whitespace).unwrap_or(written.len());
    let end = SLASH.len_utf8() + length;
    (SLASH.len_utf8()..=end).contains(&caret).then_some(0..end)
}

pub fn typed(text: &str, caret: usize) -> String {
    text.get(SLASH.len_utf8()..caret)
        .unwrap_or_default()
        .to_string()
}

pub fn rows(commands: &[AgentCommand], typed: &str) -> Vec<Row> {
    let typed = typed.to_lowercase();
    let names = commands
        .iter()
        .map(|command| (command, command.name.to_lowercase()));
    let (first, rest): (Vec<_>, Vec<_>) = names
        .filter(|(_, name)| name.contains(&typed))
        .partition(|(_, name)| name.starts_with(&typed));
    first
        .into_iter()
        .chain(rest)
        .map(|(command, _)| row(command))
        .collect()
}

fn row(command: &AgentCommand) -> Row {
    let written = format!("{SLASH}{}", command.name);
    let description: Vec<&str> = command.description.split_whitespace().collect();
    Row {
        name: written.clone().into(),
        detail: description.join(" ").into(),
        written: written.into(),
    }
}

pub fn hint(text: &str, commands: &[AgentCommand]) -> Option<String> {
    let (name, rest) = text.strip_prefix(SLASH)?.split_once(char::is_whitespace)?;
    let command = commands.iter().find(|command| command.name == name)?;
    command.hint.clone().filter(|_| rest.trim().is_empty())
}
