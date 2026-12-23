mod config;
mod lines;
#[cfg(test)]
mod tests;
mod text;
#[cfg(test)]
mod text_tests;

use std::path::Path;

pub use config::is_ready;
pub use lines::{LineSpans, fits, highlight};
pub use text::{
    HighlightedText, MAX_BYTES, MAX_LINE_CHARS, TextSpans, highlight_lines, highlight_text,
    is_too_long, spans,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    Rust,
    CSharp,
    TypeScript,
    Tsx,
    JavaScript,
    Json,
    Toml,
    Markdown,
    Bash,
    Python,
    Yaml,
}

impl Lang {
    pub const ALL: [Lang; 11] = [
        Lang::Rust,
        Lang::CSharp,
        Lang::TypeScript,
        Lang::Tsx,
        Lang::JavaScript,
        Lang::Json,
        Lang::Toml,
        Lang::Markdown,
        Lang::Bash,
        Lang::Python,
        Lang::Yaml,
    ];

    pub fn from_fence(info: &str) -> Option<Lang> {
        let ends = |c: char| c.is_whitespace() || matches!(c, ',' | '{' | ':');
        let name = info.trim_start().split(ends).next()?.to_ascii_lowercase();
        let lang = match name.as_str() {
            "rust" => Lang::Rust,
            "csharp" | "c#" => Lang::CSharp,
            "typescript" => Lang::TypeScript,
            "javascript" => Lang::JavaScript,
            "shell" | "console" => Lang::Bash,
            "python" | "python3" => Lang::Python,
            short => return Lang::from_extension(short),
        };
        Some(lang)
    }

    fn from_extension(lowercase: &str) -> Option<Lang> {
        let lang = match lowercase {
            "rs" => Lang::Rust,
            "cs" | "csx" => Lang::CSharp,
            "ts" | "mts" | "cts" => Lang::TypeScript,
            "tsx" => Lang::Tsx,
            "js" | "mjs" | "cjs" | "jsx" => Lang::JavaScript,
            "json" | "jsonc" => Lang::Json,
            "toml" => Lang::Toml,
            "md" | "markdown" => Lang::Markdown,
            "sh" | "bash" | "zsh" => Lang::Bash,
            "py" | "pyi" => Lang::Python,
            "yaml" | "yml" => Lang::Yaml,
            _ => return None,
        };
        Some(lang)
    }
}

pub fn language_for_path(path: &Path) -> Option<Lang> {
    let name = path.file_name()?.to_str()?;
    if name.eq_ignore_ascii_case("Cargo.lock") {
        return Some(Lang::Toml);
    }
    Lang::from_extension(&path.extension()?.to_str()?.to_ascii_lowercase())
}
