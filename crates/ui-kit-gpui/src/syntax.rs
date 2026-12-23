use std::ops::Range;

use gpui::{HighlightStyle, Rgba};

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

    pub fn from_name(name: &str) -> Option<SyntaxRole> {
        SyntaxRole::ALL.into_iter().find(|role| role.name() == name)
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
        keyword: hex(0xBE9AFF),
        ty: hex(0x00BCDB),
        function: hex(0x83ABFF),
        string: hex(0x77BE46),
        number: hex(0xFF8F35),
        constant: hex(0xFF84BB),
        comment: hex(0x7A7A7A),
        variable: hex(0xE6E6E6),
        parameter: hex(0xD09CC3),
        property: hex(0x87AEE5),
        operator: hex(0xACACAC),
        punctuation: hex(0x969696),
        attribute: hex(0xD6A500),
        tag: hex(0xFF87A3),
        escape: hex(0xCAA85F),
    };

    pub const LIGHT: SyntaxColors = SyntaxColors {
        keyword: hex(0x9431FD),
        ty: hex(0x00798E),
        function: hex(0x205EFF),
        string: hex(0x407C00),
        number: hex(0xAC5700),
        constant: hex(0xD40082),
        comment: hex(0x6F6F6F),
        variable: hex(0x303030),
        parameter: hex(0x9F5390),
        property: hex(0x2F6EC0),
        operator: hex(0x5C5C5C),
        punctuation: hex(0x686868),
        attribute: hex(0x8A6900),
        tag: hex(0xD90061),
        escape: hex(0x8C6800),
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

    pub fn set(&mut self, role: SyntaxRole, color: Rgba) {
        let slot = match role {
            SyntaxRole::Plain => return,
            SyntaxRole::Keyword => &mut self.keyword,
            SyntaxRole::Type => &mut self.ty,
            SyntaxRole::Function => &mut self.function,
            SyntaxRole::String => &mut self.string,
            SyntaxRole::Number => &mut self.number,
            SyntaxRole::Constant => &mut self.constant,
            SyntaxRole::Comment => &mut self.comment,
            SyntaxRole::Variable => &mut self.variable,
            SyntaxRole::Parameter => &mut self.parameter,
            SyntaxRole::Property => &mut self.property,
            SyntaxRole::Operator => &mut self.operator,
            SyntaxRole::Punctuation => &mut self.punctuation,
            SyntaxRole::Attribute => &mut self.attribute,
            SyntaxRole::Tag => &mut self.tag,
            SyntaxRole::Escape => &mut self.escape,
        };
        *slot = color;
    }
}

pub fn syntax(role: SyntaxRole) -> Rgba {
    crate::theme::syntax_colors().color(role, palette().text)
}

pub fn role_styles(
    spans: &[(Range<usize>, SyntaxRole)],
) -> impl Iterator<Item = (Range<usize>, HighlightStyle)> {
    let (colors, text) = (crate::theme::syntax_colors(), palette().text);
    spans.iter().map(move |(range, role)| {
        let style = HighlightStyle::color(colors.color(*role, text).into());
        (range.clone(), style)
    })
}
