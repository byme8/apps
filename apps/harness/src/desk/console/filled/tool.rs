use std::path::PathBuf;

use serde_json::{Value, json};

use super::{text_at, written};
use crate::link::beside::console::{Filled, Kind};
use crate::server::event::{FileDiff, ToolContent, ToolInput, ToolKind};
use crate::server::manual::{Act, Finish, HandTool, Use};

const CHANGED_SINCE: &str = "The file has changed since it was read.";

fn fields(value: &Value) -> Vec<ToolInput> {
    let shown = serde_json::to_string_pretty(value).map(ToolInput::Fields);
    shown.into_iter().collect()
}

fn output(text: &str) -> Vec<ToolContent> {
    if text.is_empty() {
        Vec::new()
    } else {
        vec![ToolContent::Text(text.to_string())]
    }
}

fn plain(title: String, kind: ToolKind, after: &str) -> HandTool {
    HandTool {
        title,
        kind,
        path: None,
        input: Vec::new(),
        before: Vec::new(),
        after: output(after),
    }
}

fn asking(title: String, kind: ToolKind, input: &Value, after: &str) -> HandTool {
    HandTool {
        input: fields(input),
        ..plain(title, kind, after)
    }
}

fn changing(title: &str, diff: FileDiff, failed: bool) -> HandTool {
    let path = diff.path.display().to_string();
    let before = vec![ToolContent::Diff(diff)];
    let mut after = before.clone();
    if failed {
        after.push(ToolContent::Text(CHANGED_SINCE.to_string()));
    }
    HandTool {
        title: format!("{title} {path}"),
        kind: ToolKind::Edit,
        path: Some(path),
        input: Vec::new(),
        before,
        after,
    }
}

fn tool(filled: &Filled, main: &str) -> HandTool {
    let text = |at| text_at(filled, at);
    let failed = filled.finish == Finish::Failed;
    let diff = |old: Option<&str>, new: &str| FileDiff {
        path: PathBuf::from(main),
        old: old.map(str::to_string),
        new: new.to_string(),
    };
    match filled.kind {
        Kind::Edit => changing("Edit", diff(Some(text(1)), text(2)), failed),
        Kind::Create => changing("Write", diff(None, text(1)), failed),
        Kind::Read => HandTool {
            path: Some(main.to_string()),
            ..plain(format!("Read {main}"), ToolKind::Read, text(1))
        },
        Kind::Search => asking(
            format!("Search for \u{201C}{main}\u{201D}"),
            ToolKind::Search,
            &json!({ "pattern": main }),
            text(1),
        ),
        Kind::Fetch => asking(
            format!("Fetch {main}"),
            ToolKind::Fetch,
            &json!({ "url": main }),
            text(1),
        ),
        Kind::Command => HandTool {
            input: vec![ToolInput::Command(main.to_string())],
            before: output(text(1)),
            ..plain(main.to_string(), ToolKind::Execute, text(2))
        },
        _ => HandTool {
            input: vec![ToolInput::Fields(text(1).to_string())],
            ..plain(main.to_string(), ToolKind::Other, text(2))
        },
    }
}

pub fn act(filled: &Filled) -> Result<Act, String> {
    let used = Use {
        tool: tool(filled, written(filled, 0)?.trim()),
        finish: filled.finish,
    };
    Ok(if filled.asks {
        Act::Ask(used)
    } else {
        Act::Tool(used)
    })
}
