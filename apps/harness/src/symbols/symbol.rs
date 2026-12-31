use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Function,
    Method,
    Struct,
    Class,
    Interface,
    Enum,
    Union,
    Trait,
    Impl,
    Mod,
    Namespace,
    Const,
    Static,
    Variable,
    Type,
    Macro,
    Call,
    Imports,
    Rest,
}

impl Kind {
    pub fn word(self) -> &'static str {
        match self {
            Self::Function => "function",
            Self::Method => "method",
            Self::Struct => "struct",
            Self::Class => "class",
            Self::Interface => "interface",
            Self::Enum => "enum",
            Self::Union => "union",
            Self::Trait => "trait",
            Self::Impl => "impl",
            Self::Mod => "mod",
            Self::Namespace => "namespace",
            Self::Const => "const",
            Self::Static => "static",
            Self::Variable => "variable",
            Self::Type => "type",
            Self::Macro => "macro",
            Self::Call => "call",
            Self::Imports => "imports",
            Self::Rest => "rest",
        }
    }

    pub fn is_named(self) -> bool {
        !matches!(self, Self::Imports | Self::Rest)
    }
}

#[derive(Clone, Debug)]
pub struct Symbol {
    pub name: String,
    pub short: String,
    pub kind: Kind,
    pub head: usize,
    pub own: Vec<Range<usize>>,
    pub members: Vec<Symbol>,
}

impl Symbol {
    pub fn new(name: String, kind: Kind, head: usize) -> Self {
        Self {
            short: name.clone(),
            name,
            kind,
            head,
            own: Vec::new(),
            members: Vec::new(),
        }
    }

    pub fn pieces(&self) -> Vec<Range<usize>> {
        let mut pieces = self.own.clone();
        for member in &self.members {
            pieces.extend(member.pieces());
        }
        pieces.sort_by_key(|piece| piece.start);
        pieces
    }

    pub fn whole(&self, source: &str) -> String {
        joined(&self.pieces(), source)
    }

    pub fn own_text(&self, source: &str) -> String {
        joined(&self.own, source)
    }
}

fn joined(pieces: &[Range<usize>], source: &str) -> String {
    let text: String = pieces.iter().map(|piece| &source[piece.clone()]).collect();
    let text = text.trim_end();
    let blank = text.len() - text.trim_start().len();
    let start = text[..blank].rfind('\n').map_or(0, |at| at + 1);
    text[start..].to_string()
}
