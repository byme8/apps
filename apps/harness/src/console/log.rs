use gpui::{Context, Div, div, prelude::*, px};
use ui_kit_gpui::theme::{palette, space};

use super::parts::{Look, heading, press, small, strong};
use super::{Console, clock};
use crate::server::manual::{Heard, TurnEnd};
use crate::thread::citation::Citation;
use crate::thread::cited_message;

const KEPT: usize = 200;
const QUOTED_LINES: usize = 4;

struct Entry {
    time: String,
    line: String,
    citations: Vec<Citation>,
    text: String,
    images: u32,
}

#[derive(Default)]
pub struct Log {
    entries: Vec<Entry>,
}

pub fn ending(how: TurnEnd) -> &'static str {
    match how {
        TurnEnd::EndTurn => "Turn ended.",
        TurnEnd::MaxTokens => "Turn ended: token limit.",
        TurnEnd::MaxTurnRequests => "Turn ended: too many turns.",
        TurnEnd::Refusal => "Turn ended: refusal.",
        TurnEnd::Cancelled => "Stopped in Harness.",
        TurnEnd::SignIn => "Turn ended: sign-in error.",
        TurnEnd::Failed => "Turn ended: agent error.",
        TurnEnd::Crashed => "The session has crashed.",
        TurnEnd::Unknown => "Turn ended: unknown reason.",
    }
}

fn quoted(texts: &[String]) -> String {
    let texts = texts.iter().map(|text| format!("\u{201C}{text}\u{201D}"));
    texts.collect::<Vec<_>>().join(", ")
}

pub fn line_for(what: &Heard) -> String {
    match what {
        Heard::Message { .. } => "Message".to_string(),
        Heard::Answer { asked, choice } => format!("{asked} Answered \u{201C}{choice}\u{201D}."),
        Heard::Reply {
            asked,
            answers: Some(answers),
        } => format!("{asked} Answered {}.", quoted(answers)),
        Heard::Reply {
            asked,
            answers: None,
        } => format!("{asked} Declined to answer."),
        Heard::Option { name, value } => format!("{name} set to {value}."),
        Heard::Stop {} => "Stop was pressed.".to_string(),
        Heard::Ended { how } => ending(*how).to_string(),
    }
}

impl Entry {
    fn new(line: impl Into<String>) -> Self {
        Self {
            time: clock::now(),
            line: line.into(),
            citations: Vec::new(),
            text: String::new(),
            images: 0,
        }
    }

    fn message(text: &str, images: u32, steered: bool) -> Self {
        let (citations, text) =
            cited_message::parse(text).unwrap_or_else(|| (Vec::new(), text.to_string()));
        let (line, text) = match (steered, text.is_empty()) {
            (false, _) => ("Message".to_string(), text),
            (true, false) => (format!("Steered: {text}"), String::new()),
            (true, true) => ("Steered".to_string(), text),
        };
        Self {
            citations,
            text,
            images,
            ..Self::new(line)
        }
    }

    fn has_more(&self) -> bool {
        !self.text.is_empty() || !self.citations.is_empty() || self.images > 0
    }
}

fn counted(images: u32) -> String {
    if images == 1 {
        "1 image".to_string()
    } else {
        format!("{images} images")
    }
}

impl Log {
    fn add(&mut self, entry: Entry) {
        if self.entries.len() == KEPT {
            self.entries.remove(0);
        }
        self.entries.push(entry);
    }

    pub fn note(&mut self, line: impl Into<String>) {
        self.add(Entry::new(line));
    }

    pub fn hear(&mut self, what: &Heard) {
        self.add(match what {
            Heard::Message {
                text,
                images,
                steered,
            } => Entry::message(text, *images, *steered),
            _ => Entry::new(line_for(what)),
        });
    }
}

fn citation(cited: &Citation) -> Div {
    div()
        .flex()
        .flex_col()
        .pl(px(space::ITEM_X))
        .border_l_2()
        .border_color(palette().line_strong)
        .child(small(format!("Citation from {}", cited.source.label())))
        .child(
            div()
                .text_color(palette().text_dim)
                .line_clamp(QUOTED_LINES)
                .child(cited.quote.clone()),
        )
        .when(!cited.comment.is_empty(), |d| {
            d.child(cited.comment.clone())
        })
}

fn entry(entry: &Entry) -> Div {
    let said = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(space::MENU_MARGIN))
        .child(if entry.has_more() {
            strong(entry.line.clone())
        } else {
            div().child(entry.line.clone())
        })
        .children(entry.citations.iter().map(citation))
        .when(!entry.text.is_empty(), |d| d.child(entry.text.clone()))
        .when(entry.images > 0, |d| d.child(small(counted(entry.images))));
    div()
        .flex()
        .items_start()
        .gap(px(space::ITEM_X))
        .child(small(entry.time.clone()).flex_none())
        .child(said)
}

impl Console {
    pub fn log_section(&self, cx: &Context<Self>) -> Div {
        let desk = self.desk();
        let unsaved =
            (!desk.state.can_save).then_some("Nothing was done by hand since the last message");
        let save = press(
            Look::Quiet,
            "open-save",
            "Save as scenario",
            unsaved,
            cx,
            Self::open_save,
        );
        let head = div()
            .flex()
            .items_center()
            .justify_between()
            .child(heading("Log"))
            .child(save);
        let empty = desk.log.entries.is_empty();
        div()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_Y))
            .child(head)
            .children(self.save_form(cx))
            .when(empty, |d| {
                d.child(small("What comes from Harness is listed here."))
            })
            .children(desk.log.entries.iter().map(entry))
    }
}
