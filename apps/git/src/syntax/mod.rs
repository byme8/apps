mod config;
mod highlight;
#[cfg(test)]
mod tests;

use std::path::Path;

pub use highlight::highlight;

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
}

impl Lang {
    pub const ALL: [Lang; 8] = [
        Lang::Rust,
        Lang::CSharp,
        Lang::TypeScript,
        Lang::Tsx,
        Lang::JavaScript,
        Lang::Json,
        Lang::Toml,
        Lang::Markdown,
    ];
}

pub fn language_for_path(path: &Path) -> Option<Lang> {
    let name = path.file_name()?.to_str()?;
    if name.eq_ignore_ascii_case("Cargo.lock") {
        return Some(Lang::Toml);
    }
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    let lang = match ext.as_str() {
        "rs" => Lang::Rust,
        "cs" | "csx" => Lang::CSharp,
        "ts" | "mts" | "cts" => Lang::TypeScript,
        "tsx" => Lang::Tsx,
        "js" | "mjs" | "cjs" | "jsx" => Lang::JavaScript,
        "json" | "jsonc" => Lang::Json,
        "toml" => Lang::Toml,
        "md" | "markdown" => Lang::Markdown,
        _ => return None,
    };
    Some(lang)
}
