use std::path::{Component, Path};

use crate::server::event::ToolKind;
use crate::thread::tool_call::{Progress, ToolCall};

fn is_page(path: &Path) -> bool {
    let is_html = path.extension().is_some_and(|ending| ending == "html");
    let is_hidden = |part: Component| part.as_os_str().to_string_lossy().starts_with('.');
    path.is_absolute() && is_html && !path.components().any(is_hidden)
}

pub fn opens(tool: &ToolCall) -> Option<String> {
    let is_written = tool.kind == ToolKind::Edit && tool.progress() == Progress::Done;
    let path = tool
        .main_path()
        .filter(|path| is_written && is_page(path))?;
    Some(path.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_page_that_is_not_hidden_can_be_opened() {
        assert!(is_page(Path::new("/project/build.html")));
        for path in [
            "build.html",
            "/project/build.htm",
            "/a/.cache/b.html",
            "/a/.b.html",
        ] {
            assert!(!is_page(Path::new(path)), "{path}");
        }
    }
}
