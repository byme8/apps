use gpui::Rgba;

use crate::theme::{hex, palette};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SyntaxRole {
    Plain,
    Keyword,
    Type,
    Function,
    String,
    Number,
    Constant,
    Comment,
    Variable,
    Parameter,
    Property,
    Operator,
    Punctuation,
    Attribute,
    Tag,
    Escape,
}

impl SyntaxRole {
    pub const ALL: [SyntaxRole; 16] = [
        SyntaxRole::Plain,
        SyntaxRole::Keyword,
        SyntaxRole::Type,
        SyntaxRole::Function,
        SyntaxRole::String,
        SyntaxRole::Number,
        SyntaxRole::Constant,
        SyntaxRole::Comment,
        SyntaxRole::Variable,
        SyntaxRole::Parameter,
        SyntaxRole::Property,
        SyntaxRole::Operator,
        SyntaxRole::Punctuation,
        SyntaxRole::Attribute,
        SyntaxRole::Tag,
        SyntaxRole::Escape,
    ];

    pub fn name(self) -> &'static str {
        match self {
            SyntaxRole::Plain => "plain",
            SyntaxRole::Keyword => "keyword",
            SyntaxRole::Type => "type",
            SyntaxRole::Function => "function",
            SyntaxRole::String => "string",
            SyntaxRole::Number => "number",
            SyntaxRole::Constant => "constant",
            SyntaxRole::Comment => "comment",
            SyntaxRole::Variable => "variable",
            SyntaxRole::Parameter => "parameter",
            SyntaxRole::Property => "property",
            SyntaxRole::Operator => "operator",
            SyntaxRole::Punctuation => "punctuation",
            SyntaxRole::Attribute => "attribute",
            SyntaxRole::Tag => "tag",
            SyntaxRole::Escape => "escape",
        }
    }

    pub fn min_contrast(self) -> f32 {
        match self {
            SyntaxRole::Comment => 3.0,
            _ => 4.5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SyntaxColors {
    pub keyword: Rgba,
    pub ty: Rgba,
    pub function: Rgba,
    pub string: Rgba,
    pub number: Rgba,
    pub constant: Rgba,
    pub comment: Rgba,
    pub variable: Rgba,
    pub parameter: Rgba,
    pub property: Rgba,
    pub operator: Rgba,
    pub punctuation: Rgba,
    pub attribute: Rgba,
    pub tag: Rgba,
    pub escape: Rgba,
}

impl SyntaxColors {
    pub const DARK: SyntaxColors = SyntaxColors {
        keyword: hex(0xC4A5FF),
        ty: hex(0x7DD3E8),
        function: hex(0x8FB4FF),
        string: hex(0xA9DC8C),
        number: hex(0xFFB07A),
        constant: hex(0xFF9EC7),
        comment: hex(0x8A80A6),
        variable: hex(0xE7E1F8),
        parameter: hex(0xF0C9E6),
        property: hex(0xA6C6F2),
        operator: hex(0xC9BFE6),
        punctuation: hex(0xA89DC6),
        attribute: hex(0xE8C77A),
        tag: hex(0xFF8FA8),
        escape: hex(0xF5D28A),
    };

    pub const LIGHT: SyntaxColors = SyntaxColors {
        keyword: hex(0x6A3CCF),
        ty: hex(0x00687F),
        function: hex(0x2A55C4),
        string: hex(0x3A7215),
        number: hex(0x9E4600),
        constant: hex(0xAB2668),
        comment: hex(0x6F6788),
        variable: hex(0x3E315F),
        parameter: hex(0x8A2F78),
        property: hex(0x2C5A8C),
        operator: hex(0x53476F),
        punctuation: hex(0x5F5578),
        attribute: hex(0x815800),
        tag: hex(0xB0244A),
        escape: hex(0x8C4F00),
    };

    pub fn color(&self, role: SyntaxRole, plain_text: Rgba) -> Rgba {
        match role {
            SyntaxRole::Plain => plain_text,
            SyntaxRole::Keyword => self.keyword,
            SyntaxRole::Type => self.ty,
            SyntaxRole::Function => self.function,
            SyntaxRole::String => self.string,
            SyntaxRole::Number => self.number,
            SyntaxRole::Constant => self.constant,
            SyntaxRole::Comment => self.comment,
            SyntaxRole::Variable => self.variable,
            SyntaxRole::Parameter => self.parameter,
            SyntaxRole::Property => self.property,
            SyntaxRole::Operator => self.operator,
            SyntaxRole::Punctuation => self.punctuation,
            SyntaxRole::Attribute => self.attribute,
            SyntaxRole::Tag => self.tag,
            SyntaxRole::Escape => self.escape,
        }
    }
}

pub fn syntax(role: SyntaxRole) -> Rgba {
    crate::theme::syntax_colors().color(role, palette().text)
}
