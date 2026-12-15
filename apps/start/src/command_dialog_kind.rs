use crate::item::Target;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandKind {
    Url,
    Program,
    Shell,
    Status,
}

impl CommandKind {
    pub const ALL: [CommandKind; 4] = [
        CommandKind::Url,
        CommandKind::Program,
        CommandKind::Shell,
        CommandKind::Status,
    ];

    pub fn id(self) -> &'static str {
        match self {
            CommandKind::Url => "url",
            CommandKind::Program => "program",
            CommandKind::Shell => "shell",
            CommandKind::Status => "status",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CommandKind::Url => "URL",
            CommandKind::Program => "Program",
            CommandKind::Shell => "Shell",
            CommandKind::Status => "Status",
        }
    }

    pub fn target_label(self) -> &'static str {
        match self {
            CommandKind::Url => "Address",
            CommandKind::Program => "Program path, then arguments",
            CommandKind::Shell | CommandKind::Status => "Command line",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            CommandKind::Url => {
                "For example https://github.com. Without a scheme, https:// is added."
            }
            CommandKind::Program => {
                "Quote a path with spaces to pass arguments after it: \"C:\\Tools\\app.exe\" --new"
            }
            CommandKind::Shell => {
                "Runs through cmd /c in a hidden window, for example explorer %TEMP%."
            }
            CommandKind::Status => {
                "Runs in the background whenever the row shows; its output fills the row."
            }
        }
    }
}

pub const DISPLAY_HINT: &str =
    "{devices.0.level} takes a value from JSON output. Empty shows the first output line.";

pub fn display_of(target: &Target) -> &str {
    match target {
        Target::Status { display, .. } => display,
        _ => "",
    }
}

pub fn build(kind: CommandKind, text: &str, display: &str) -> Target {
    let text = text.trim();
    match kind {
        CommandKind::Url if has_scheme(text) => Target::Url { url: text.into() },
        CommandKind::Url => {
            let host = text.split([':', '/', '?', '#']).next().unwrap_or("");
            let local = host.eq_ignore_ascii_case("localhost") || host == "127.0.0.1";
            let scheme = if local { "http" } else { "https" };
            Target::Url {
                url: format!("{scheme}://{text}"),
            }
        }
        CommandKind::Program => {
            let quoted = text.strip_prefix('"').and_then(|rest| rest.split_once('"'));
            match quoted {
                Some((path, args)) => Target::Program {
                    path: path.into(),
                    args: args.trim().into(),
                },
                None => Target::Program {
                    path: text.into(),
                    args: String::new(),
                },
            }
        }
        CommandKind::Shell => Target::Shell { line: text.into() },
        CommandKind::Status => Target::Status {
            line: text.into(),
            display: display.trim().into(),
        },
    }
}

fn has_scheme(text: &str) -> bool {
    text.split_once(':').is_some_and(|(scheme, rest)| {
        scheme.len() > 1
            && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
            && (rest.starts_with("//") || rest.starts_with(|c: char| !c.is_ascii_digit()))
    })
}

pub fn describe(target: &Target) -> (CommandKind, String) {
    match target {
        Target::Url { url } => (CommandKind::Url, url.clone()),
        Target::Program { path, args } if args.is_empty() => (CommandKind::Program, path.clone()),
        Target::Program { path, args } => (CommandKind::Program, format!("\"{path}\" {args}")),
        Target::Shell { line } => (CommandKind::Shell, line.clone()),
        Target::Status { line, .. } => (CommandKind::Status, line.clone()),
        Target::App { path } => (CommandKind::Program, path.clone()),
        Target::SuiteApp { dir, .. } => (CommandKind::Program, dir.clone()),
        Target::StoreApp { aumid } => (
            CommandKind::Shell,
            format!("explorer shell:AppsFolder\\{aumid}"),
        ),
    }
}

#[cfg(test)]
#[path = "command_dialog_kind_tests.rs"]
mod tests;
