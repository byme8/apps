mod actor;
mod backoff;
mod calls;
mod docs;
mod encoding;
mod find;
mod hub;
mod incoming;
mod init;
mod launch;
mod nav;
pub mod projects;
mod scope;
mod start;
mod status;
mod stop;
mod symbols;
mod transport;

use std::path::{Path, PathBuf};

use ui_kit_gpui::highlight::{Lang, language_for_path};

pub use backoff::crash_is_permanent;
pub use hub::Hub;
pub use scope::Scope;
pub use status::Status;
pub use symbols::{Symbol, SymbolsResult};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ServerKind {
    Rust,
    TypeScript,
    CSharp,
}

impl ServerKind {
    pub const ALL: [ServerKind; 3] = [ServerKind::Rust, ServerKind::TypeScript, ServerKind::CSharp];

    pub fn for_lang(lang: Lang) -> Option<ServerKind> {
        match lang {
            Lang::Rust => Some(ServerKind::Rust),
            Lang::TypeScript | Lang::Tsx | Lang::JavaScript => Some(ServerKind::TypeScript),
            Lang::CSharp => Some(ServerKind::CSharp),
            Lang::Json | Lang::Toml | Lang::Markdown | Lang::Bash | Lang::Python | Lang::Yaml => {
                None
            }
        }
    }

    pub fn for_path(path: &Path) -> Option<ServerKind> {
        language_for_path(path).and_then(Self::for_lang)
    }

    pub fn program(self) -> &'static str {
        match self {
            ServerKind::Rust => "rust-analyzer",
            ServerKind::TypeScript => "typescript-language-server",
            ServerKind::CSharp => "csharp-ls",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            ServerKind::Rust => "rust",
            ServerKind::TypeScript => "typescript",
            ServerKind::CSharp => "csharp",
        }
    }

    pub fn args(self) -> &'static [&'static str] {
        match self {
            ServerKind::TypeScript => &["--stdio"],
            ServerKind::Rust | ServerKind::CSharp => &[],
        }
    }
}

pub fn language_id(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    match ext.as_str() {
        "rs" => "rust",
        "tsx" => "typescriptreact",
        "jsx" => "javascriptreact",
        "js" | "mjs" | "cjs" => "javascript",
        "cs" | "csx" => "csharp",
        _ => "typescript",
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Location {
    pub path: PathBuf,
    pub line: u32,
    pub offset: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavKind {
    Definition,
    References,
    Implementation,
}
