#[cfg(test)]
mod tests;

use std::path::Path;

use crate::link::body::{Body, Part, Sides};
use crate::link::change::Counts;
use crate::server::event::{FileDiff, ToolContent, ToolKind};
use crate::thread::tool_call::run::RunFile;
use crate::thread::tool_call::{Progress, ToolCall};

const IMAGE: &str = "image";
const MOST_IN_SIDES: usize = 1024 * 1024;

#[derive(Clone, Copy, Default)]
pub struct Made<'a> {
    pub counts: Option<&'a Counts>,
    pub patch: Option<&'a String>,
}

fn language_for(path: &Path) -> Option<&'static str> {
    let name = path.file_name()?.to_str()?;
    if name.eq_ignore_ascii_case("Cargo.lock") {
        return Some("toml");
    }
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    Some(match extension.as_str() {
        "rs" => "rust",
        "cs" | "csx" => "csharp",
        "ts" | "mts" | "cts" => "typescript",
        "tsx" => "tsx",
        "js" | "mjs" | "cjs" | "jsx" => "javascript",
        "json" | "jsonc" => "json",
        "toml" => "toml",
        "md" | "markdown" => "markdown",
        "sh" | "bash" | "zsh" => "bash",
        "py" | "pyi" => "python",
        "yaml" | "yml" => "yaml",
        _ => return None,
    })
}

fn language_of(tool: &ToolCall) -> Option<&'static str> {
    match tool.paths.as_slice() {
        [path] if tool.kind == ToolKind::Read && tool.progress() == Progress::Done => {
            language_for(path)
        }
        _ => None,
    }
}

fn too_large(text: &str) -> Option<&str> {
    let path = text.strip_prefix("The change to ")?;
    let path = path.strip_suffix(" was too large to show.")?;
    (!path.contains('\n')).then_some(path)
}

fn is_cut(text: &str) -> bool {
    let last = text.lines().next_back().unwrap_or_default();
    last.starts_with("[Cut here: ") && last.ends_with(" are not shown.]")
}

fn too_large_diff(path: &str) -> Part {
    Part::Diff {
        path: path.to_string(),
        counts: None,
        patch: None,
        sides: None,
        is_too_large: true,
    }
}

fn text(text: &str, language: Option<&str>) -> Part {
    if let Some(path) = too_large(text) {
        return too_large_diff(path);
    }
    Part::Text {
        text: text.to_string(),
        language: language.map(str::to_string),
        is_cut: is_cut(text),
    }
}

fn diff(diff: &FileDiff, made: Made) -> Part {
    let length = diff.old.as_ref().map_or(0, String::len) + diff.new.len();
    let has_sides = made.patch.is_some() && length <= MOST_IN_SIDES;
    Part::Diff {
        path: diff.path.display().to_string(),
        counts: made.counts.cloned(),
        patch: made.patch.cloned(),
        sides: has_sides.then(|| Sides {
            old: diff.old.clone(),
            new: diff.new.clone(),
        }),
        is_too_large: false,
    }
}

fn touched<'a>(file: &RunFile, made: impl FnOnce() -> Made<'a>) -> Part {
    match &file.diff {
        Some(change) => diff(change, made()),
        None => too_large_diff(&file.path.display().to_string()),
    }
}

fn is_image(content: &ToolContent) -> bool {
    matches!(content, ToolContent::Other(what) if what == IMAGE)
}

pub fn body<'a>(
    tool: &ToolCall,
    is_permission: bool,
    made: impl Iterator<Item = Made<'a>>,
) -> Body {
    let language = language_of(tool);
    let mut made = made.fuse();
    let mut kept = tool.images.len();
    let mut parts: Vec<Part> = tool
        .content
        .iter()
        .filter(|content| {
            let is_kept = kept > 0 && is_image(content);
            kept -= usize::from(is_kept);
            !is_kept
        })
        .map(|content| match content {
            ToolContent::Text(said) => text(said, language),
            ToolContent::Diff(change) => diff(change, made.next().unwrap_or_default()),
            ToolContent::Other(what) => Part::Hidden { what: what.clone() },
        })
        .collect();
    let files = tool.run.iter().flat_map(|run| run.files());
    parts.extend(files.map(|file| touched(file, || made.next().unwrap_or_default())));
    let is_named = |path: &String| {
        parts
            .iter()
            .any(|part| matches!(part, Part::Diff { path: named, .. } if named == path))
    };
    let paths = tool.paths.iter().map(|path| path.display().to_string());
    let paths: Vec<String> = paths.filter(|path| !is_named(path)).collect();
    let command = tool.command();
    let is_bare = command.is_none() && paths.is_empty() && parts.is_empty();
    let fields = tool.fields().filter(|_| is_permission || is_bare);
    Body {
        command: command.map(str::to_string),
        fields: fields.map(str::to_string),
        script: tool.run.as_ref().and_then(|run| run.script.clone()),
        paths,
        parts,
    }
}
