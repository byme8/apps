use std::sync::OnceLock;

use tree_sitter::Language;
use tree_sitter_highlight::HighlightConfiguration;

use super::Lang;
use crate::syntax::SyntaxRole;

const NAMES: &[(&str, SyntaxRole)] = &[
    ("attribute", SyntaxRole::Attribute),
    ("boolean", SyntaxRole::Constant),
    ("comment", SyntaxRole::Comment),
    ("constant", SyntaxRole::Constant),
    ("constructor", SyntaxRole::Type),
    ("embedded", SyntaxRole::Plain),
    ("escape", SyntaxRole::Escape),
    ("function", SyntaxRole::Function),
    ("function.macro", SyntaxRole::Attribute),
    ("keyword", SyntaxRole::Keyword),
    ("label", SyntaxRole::Constant),
    ("module", SyntaxRole::Type),
    ("none", SyntaxRole::Plain),
    ("number", SyntaxRole::Number),
    ("operator", SyntaxRole::Operator),
    ("property", SyntaxRole::Property),
    ("punctuation", SyntaxRole::Punctuation),
    ("string", SyntaxRole::String),
    ("string.escape", SyntaxRole::Escape),
    ("string.special.key", SyntaxRole::Property),
    ("tag", SyntaxRole::Tag),
    ("text.literal", SyntaxRole::String),
    ("text.reference", SyntaxRole::Function),
    ("text.title", SyntaxRole::Keyword),
    ("text.uri", SyntaxRole::Function),
    ("type", SyntaxRole::Type),
    ("variable", SyntaxRole::Variable),
    ("variable.builtin", SyntaxRole::Keyword),
    ("variable.parameter", SyntaxRole::Parameter),
];

pub fn role(index: usize) -> SyntaxRole {
    NAMES
        .get(index)
        .map_or(SyntaxRole::Plain, |&(_, role)| role)
}

const JSON_KEYS: &str = "(pair key: (_) @string.special.key)\n";
const BASH_ARGUMENTS: &str = "(command argument: [(word) (concatenation)] @string)\n";

const SLOTS: usize = Lang::ALL.len();

static CONFIGS: [OnceLock<Option<HighlightConfiguration>>; SLOTS] =
    [const { OnceLock::new() }; SLOTS];

pub fn config(lang: Lang) -> Option<&'static HighlightConfiguration> {
    CONFIGS[lang as usize].get_or_init(|| build(lang)).as_ref()
}

pub fn is_ready(lang: Lang) -> bool {
    CONFIGS[lang as usize].get().is_some()
}

// BUG: with markdown's injections (inline text, fenced code) tree-sitter-highlight 0.25 emits garbled highlight
// nesting inside fenced code, so markdown is highlighted from its block grammar alone.
fn build(lang: Lang) -> Option<HighlightConfiguration> {
    let (language, name, highlights): (Language, &str, String) = match lang {
        Lang::Rust => (
            tree_sitter_rust::LANGUAGE.into(),
            "rust",
            tree_sitter_rust::HIGHLIGHTS_QUERY.into(),
        ),
        Lang::CSharp => (
            tree_sitter_c_sharp::LANGUAGE.into(),
            "c_sharp",
            tree_sitter_c_sharp::HIGHLIGHTS_QUERY.into(),
        ),
        Lang::TypeScript => (
            tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            "typescript",
            [
                tree_sitter_typescript::HIGHLIGHTS_QUERY,
                tree_sitter_javascript::HIGHLIGHT_QUERY,
            ]
            .concat(),
        ),
        Lang::Tsx => (
            tree_sitter_typescript::LANGUAGE_TSX.into(),
            "tsx",
            [
                tree_sitter_typescript::HIGHLIGHTS_QUERY,
                tree_sitter_javascript::HIGHLIGHT_QUERY,
                tree_sitter_javascript::JSX_HIGHLIGHT_QUERY,
            ]
            .concat(),
        ),
        Lang::JavaScript => (
            tree_sitter_javascript::LANGUAGE.into(),
            "javascript",
            [
                tree_sitter_javascript::HIGHLIGHT_QUERY,
                tree_sitter_javascript::JSX_HIGHLIGHT_QUERY,
            ]
            .concat(),
        ),
        Lang::Json => (
            tree_sitter_json::LANGUAGE.into(),
            "json",
            [tree_sitter_json::HIGHLIGHTS_QUERY, JSON_KEYS].concat(),
        ),
        Lang::Toml => (
            tree_sitter_toml_ng::LANGUAGE.into(),
            "toml",
            tree_sitter_toml_ng::HIGHLIGHTS_QUERY.into(),
        ),
        Lang::Markdown => (
            tree_sitter_md::LANGUAGE.into(),
            "markdown",
            tree_sitter_md::HIGHLIGHT_QUERY_BLOCK.into(),
        ),
        Lang::Bash => (
            tree_sitter_bash::LANGUAGE.into(),
            "bash",
            [BASH_ARGUMENTS, tree_sitter_bash::HIGHLIGHT_QUERY].concat(),
        ),
        Lang::Python => (
            tree_sitter_python::LANGUAGE.into(),
            "python",
            tree_sitter_python::HIGHLIGHTS_QUERY.into(),
        ),
        Lang::Yaml => (
            tree_sitter_yaml::LANGUAGE.into(),
            "yaml",
            tree_sitter_yaml::HIGHLIGHTS_QUERY.into(),
        ),
    };
    let mut config = HighlightConfiguration::new(language, name, &highlights, "", "").ok()?;
    let names: Vec<&str> = NAMES.iter().map(|&(n, _)| n).collect();
    config.configure(&names);
    Some(config)
}
