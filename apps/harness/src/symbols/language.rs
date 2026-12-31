use std::path::Path;

use tree_sitter::{Node, Parser, Tree};

use super::parse;
use super::symbol::{Kind, Symbol};
use super::{rust, typescript};

pub struct Item<'tree> {
    pub kind: Kind,
    pub name: String,
    pub scope: String,
    pub head: usize,
    pub body: Option<Node<'tree>>,
}

pub enum Role<'tree> {
    Lead { bound: bool },
    Import,
    Item(Item<'tree>),
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Rust,
    TypeScript,
    Tsx,
}

impl Language {
    pub fn of(path: &str) -> Option<Self> {
        match Path::new(path).extension()?.to_str()? {
            "rs" => Some(Self::Rust),
            "ts" | "mts" | "cts" => Some(Self::TypeScript),
            "tsx" => Some(Self::Tsx),
            _ => None,
        }
    }

    pub fn is_comment(self, node: Node) -> bool {
        match self {
            Self::Rust => rust::is_comment(node),
            Self::TypeScript | Self::Tsx => node.kind() == "comment",
        }
    }

    pub fn role<'tree>(self, node: Node<'tree>, source: &str, in_type: bool) -> Role<'tree> {
        match self {
            Self::Rust => rust::role(node, source, in_type),
            Self::TypeScript | Self::Tsx => typescript::role(node, source),
        }
    }

    fn grammar(self) -> tree_sitter::Language {
        match self {
            Self::Rust => tree_sitter_rust::LANGUAGE.into(),
            Self::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            Self::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
        }
    }
}

#[derive(Default)]
pub struct Parsers {
    made: Vec<(Language, Parser)>,
}

impl Parsers {
    pub fn parse(&mut self, path: &str, source: &str) -> Result<Vec<Symbol>, String> {
        let language = language(path)?;
        let tree = self.tree(path, source)?;
        Ok(parse::symbols(language, &tree, source))
    }

    pub fn tree(&mut self, path: &str, source: &str) -> Result<Tree, String> {
        self.parser(language(path)?)?
            .parse(source, None)
            .ok_or_else(|| format!("{path} could not be parsed."))
    }

    fn parser(&mut self, language: Language) -> Result<&mut Parser, String> {
        let at = match self.made.iter().position(|(made, _)| *made == language) {
            Some(at) => at,
            None => {
                let mut parser = Parser::new();
                parser
                    .set_language(&language.grammar())
                    .map_err(|error| format!("The {language:?} grammar cannot be used: {error}"))?;
                self.made.push((language, parser));
                self.made.len() - 1
            }
        };
        Ok(&mut self.made[at].1)
    }
}

fn language(path: &str) -> Result<Language, String> {
    Language::of(path).ok_or_else(|| format!("{path} is not a Rust or TypeScript file."))
}

pub fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
