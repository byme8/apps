use gpui::{Context, Div, prelude::*};
use ui_kit_gpui::glyph;
use ui_kit_gpui::theme::palette;
use ui_kit_gpui::widgets::{labelled, quiet_glyph_button, tip};

use super::Console;
use super::parts::wrapping_row;

const PENCIL_SIMPLE: char = '\u{E3B4}';
const FILE_TEXT: char = '\u{E23A}';
const MAGNIFYING_GLASS: char = '\u{E30C}';
const TERMINAL_WINDOW: char = '\u{EAE8}';
const BRAIN: char = '\u{E74E}';
const GLOBE: char = '\u{E288}';
const WRENCH: char = '\u{E5D4}';
const QUESTION: char = '\u{E3E8}';

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Think,
    Read,
    Edit,
    Create,
    Command,
    Search,
    Fetch,
    Other,
    Question,
    Plan,
}

impl Kind {
    const ALL: [Self; 10] = [
        Self::Think,
        Self::Read,
        Self::Edit,
        Self::Create,
        Self::Command,
        Self::Search,
        Self::Fetch,
        Self::Other,
        Self::Question,
        Self::Plan,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Think => "Think",
            Self::Read => "Read",
            Self::Edit => "Edit",
            Self::Create => "Create",
            Self::Command => "Command",
            Self::Search => "Search",
            Self::Fetch => "Fetch",
            Self::Other => "Other tool",
            Self::Question => "Question",
            Self::Plan => "Plan",
        }
    }

    fn glyph(self) -> char {
        match self {
            Self::Think => BRAIN,
            Self::Read => FILE_TEXT,
            Self::Edit => PENCIL_SIMPLE,
            Self::Create => glyph::FILE_PLUS,
            Self::Command => TERMINAL_WINDOW,
            Self::Search => MAGNIFYING_GLASS,
            Self::Fetch => GLOBE,
            Self::Other => WRENCH,
            Self::Question => QUESTION,
            Self::Plan => glyph::LIST,
        }
    }

    fn about(self) -> &'static str {
        match self {
            Self::Think => "Show a thought of the agent",
            Self::Read => "Read a file",
            Self::Edit => "Change a file",
            Self::Create => "Create a file",
            Self::Command => "Run a command",
            Self::Search => "Search in the files",
            Self::Fetch => "Fetch a page",
            Self::Other => "Use a tool of any name",
            Self::Question => "Ask the person in Harness",
            Self::Plan => "Show a plan and how far it is",
        }
    }
}

impl Console {
    pub fn kinds(&self, cx: &Context<Self>) -> Div {
        let p = palette();
        let why = self.why_not_act();
        let open = self.desk().form.as_ref().map(|form| form.kind);
        wrapping_row().children(Kind::ALL.into_iter().enumerate().map(|(at, kind)| {
            let made = quiet_glyph_button(("kind", at), kind.glyph(), kind.label(), why.is_none());
            labelled(made, kind.label())
                .when(why.is_some() || open != Some(kind), |b| {
                    b.hoverable_tooltip(tip(why.unwrap_or(kind.about())))
                })
                .when(open == Some(kind), |b| {
                    b.bg(p.control_active).text_color(p.text_strong)
                })
                .when(why.is_none(), |b| {
                    b.on_click(cx.listener(move |console, _, window, cx| {
                        console.toggle_form(kind, window, cx);
                    }))
                })
        }))
    }
}
