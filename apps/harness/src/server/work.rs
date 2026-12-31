use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TaskKind {
    Command,
    Monitor,
    Worker,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TaskState {
    Working,
    Done,
    Failed,
    Stopped,
    Ended,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Task {
    pub id: String,
    pub kind: TaskKind,
    pub name: String,
    pub command: Option<String>,
    pub agent: Option<String>,
    pub state: TaskState,
    pub started: u64,
    pub ended: Option<u64>,
    pub until: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ShellLook {
    pub marks: Vec<String>,
    pub before: String,
}

impl ShellLook {
    pub fn fits(&self, arguments: &[String]) -> bool {
        let has = |mark: &String| arguments.iter().any(|argument| argument.contains(mark));
        self.marks.iter().any(has)
    }

    pub fn command_in(&self, arguments: &[String]) -> Option<String> {
        let mut found = arguments
            .iter()
            .filter_map(|argument| argument.split_once(&self.before));
        found.next().map(|(_, rest)| unquoted(rest))
    }
}

fn unquoted(text: &str) -> String {
    const QUOTES: [&str; 2] = ["\"'\"'", "\\''"];
    let mut command = String::new();
    let mut rest = text;
    while let Some((part, after)) = rest.split_once('\'') {
        command.push_str(part);
        let Some(next) = QUOTES.iter().find_map(|quote| after.strip_prefix(quote)) else {
            return command;
        };
        command.push('\'');
        rest = next;
    }
    command.push_str(rest);
    command
}
