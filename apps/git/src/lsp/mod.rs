mod actor;
mod docs;
mod encoding;
mod find;
mod hub;
mod incoming;
mod init;
mod launch;
mod nav;
mod status;
mod stop;
mod transport;

use std::path::{Path, PathBuf};

use crate::syntax::{Lang, language_for_path};

pub use hub::Hub;
pub use status::Status;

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
            Lang::Json | Lang::Toml | Lang::Markdown => None,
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
