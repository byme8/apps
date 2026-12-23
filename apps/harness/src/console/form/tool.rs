use std::path::PathBuf;

use gpui::{App, Context, Div, div, prelude::*, px};
use serde_json::{Value, json};
use ui_kit_gpui::dialog::checkbox;
use ui_kit_gpui::theme::space;
use ui_kit_gpui::widgets::{Segment, segmented};

use crate::console::Console;
use crate::console::kinds::Kind;
use crate::console::parts::{Field, area, chosen, line, named, small, text_of, wrapping_row};
use crate::server::event::{FileDiff, ToolContent, ToolInput, ToolKind};
use crate::server::manual::{Act, Finish, HandTool, Use};

const FILE: &str = "src/list.ts";
const NEW_FILE: &str = "src/measure.ts";
const BEFORE: &str = "export function resize(width: number) {\n  view.width = width;\n}";
const AFTER: &str =
    "export function resize(width: number) {\n  view.width = width;\n  measureRows();\n}";
const CREATED: &str = "export function measureRows() {\n  return rows.map((row) => row.height);\n}";
const CHANGED_SINCE: &str = "The file has changed since it was read.";
const FINISHES: [Finish; 3] = [Finish::Completed, Finish::Failed, Finish::Later];

struct Part {
    label: &'static str,
    field: Field,
}

pub struct ToolForm {
    kind: Kind,
    parts: Vec<Part>,
    asks: bool,
    finish: Finish,
}

fn texts_for(kind: Kind) -> &'static [(&'static str, &'static str)] {
    match kind {
        Kind::Read => &[("File", FILE), ("What the file says", BEFORE)],
        Kind::Edit => &[
            ("File", FILE),
            ("Text before", BEFORE),
            ("Text after", AFTER),
        ],
        Kind::Create => &[("File", NEW_FILE), ("Text", CREATED)],
        Kind::Command => &[
            ("Command", "bun test"),
            ("Description", "Run the tests"),
            ("Output", "12 pass\n0 fail\nRan 12 tests in 84 ms."),
        ],
        Kind::Search => &[
            ("Search for", "measureRows"),
            ("What was found", "src/list.ts:3\nsrc/measure.ts:1"),
        ],
        Kind::Fetch => &[
            ("Address", "https://example.com/docs/lists"),
            ("What the page says", "# Lists\nEach row is measured once."),
        ],
        Kind::Other | Kind::Think | Kind::Question | Kind::Plan => &[
            ("Name", "Check the calendar"),
            ("What it is given", "{\n  \"day\": \"Monday\"\n}"),
            ("Output", "Monday\nNothing is planned."),
        ],
    }
}

fn fields(value: &Value) -> Vec<ToolInput> {
    let shown = serde_json::to_string_pretty(value).map(ToolInput::Fields);
    shown.into_iter().collect()
}

fn output(text: &str) -> Vec<ToolContent> {
    if text.is_empty() {
        Vec::new()
    } else {
        vec![ToolContent::Text(text.to_string())]
    }
}

fn changing(title: &str, path: &str, diff: FileDiff, failed: bool) -> HandTool {
    let before = vec![ToolContent::Diff(diff)];
    let mut after = before.clone();
    if failed {
        after.push(ToolContent::Text(CHANGED_SINCE.to_string()));
    }
    HandTool {
        title: format!("{title} {path}"),
        kind: ToolKind::Edit,
        path: Some(path.to_string()),
        input: Vec::new(),
        before,
        after,
    }
}

impl ToolForm {
    pub fn new(kind: Kind, cx: &mut Context<Console>) -> Self {
        let parts = texts_for(kind).iter().map(|&(label, text)| Part {
            label,
            field: if text.contains('\n') {
                area(label, text, cx)
            } else {
                line(label, text, cx)
            },
        });
        Self {
            kind,
            parts: parts.collect(),
            asks: matches!(kind, Kind::Edit | Kind::Create | Kind::Command),
            finish: Finish::Completed,
        }
    }

    pub fn first(&self) -> Option<&Field> {
        self.parts.first().map(|part| &part.field)
    }

    pub fn button(&self) -> &'static str {
        match (self.asks, self.finish) {
            (true, _) => "Ask for permission",
            (false, Finish::Later) => "Start",
            (false, Finish::Completed | Finish::Failed) => "Run",
        }
    }

    fn tool(&self, texts: &[String]) -> HandTool {
        let text = |at: usize| texts.get(at).map_or("", String::as_str);
        let main = text(0).trim();
        let failed = self.finish == Finish::Failed;
        let diff = |old: Option<&str>, new: &str| FileDiff {
            path: PathBuf::from(main),
            old: old.map(str::to_string),
            new: new.to_string(),
        };
        let simple = |title: String, kind, input: Value| HandTool {
            title,
            kind,
            path: None,
            input: fields(&input),
            before: Vec::new(),
            after: output(text(1)),
        };
        match self.kind {
            Kind::Edit => changing("Edit", main, diff(Some(text(1)), text(2)), failed),
            Kind::Create => changing("Write", main, diff(None, text(1)), failed),
            Kind::Read => HandTool {
                title: format!("Read {main}"),
                kind: ToolKind::Read,
                path: Some(main.to_string()),
                input: Vec::new(),
                before: Vec::new(),
                after: output(text(1)),
            },
            Kind::Search => simple(
                format!("Search for \u{201C}{main}\u{201D}"),
                ToolKind::Search,
                json!({ "pattern": main }),
            ),
            Kind::Fetch => simple(
                format!("Fetch {main}"),
                ToolKind::Fetch,
                json!({ "url": main }),
            ),
            Kind::Command => HandTool {
                title: main.to_string(),
                kind: ToolKind::Execute,
                path: None,
                input: vec![ToolInput::Command(main.to_string())],
                before: output(text(1)),
                after: output(text(2)),
            },
            Kind::Other | Kind::Think | Kind::Question | Kind::Plan => HandTool {
                title: main.to_string(),
                kind: ToolKind::Other,
                path: None,
                input: vec![ToolInput::Fields(text(1).to_string())],
                before: Vec::new(),
                after: output(text(2)),
            },
        }
    }

    pub fn act(&self, cx: &App) -> Result<Act, String> {
        let texts: Vec<String> = self
            .parts
            .iter()
            .map(|part| text_of(&part.field, cx))
            .collect();
        if let (Some(part), Some(first)) = (self.parts.first(), texts.first())
            && first.trim().is_empty()
        {
            return Err(format!("Fill in \u{201C}{}\u{201D} first.", part.label));
        }
        let used = Use {
            tool: self.tool(&texts),
            finish: self.finish,
        };
        Ok(if self.asks {
            Act::Ask(used)
        } else {
            Act::Tool(used)
        })
    }

    pub fn render(&self, cx: &Context<Console>) -> Div {
        let asks = self.asks;
        let toggle = checkbox("ask-first", "Ask for permission first", asks)
            .ml_0()
            .on_click(cx.listener(move |console, _, _, cx| {
                if let Some(form) = console.tool_form() {
                    form.asks = !asks;
                }
                cx.notify();
            }));
        let finishes = [
            Segment::new("Done").tooltip("The tool ends well"),
            Segment::new("Failed").tooltip("The tool ends with an error"),
            Segment::new("Later").tooltip("The tool goes on until you finish it under Running"),
        ];
        let at = FINISHES.iter().position(|known| *known == self.finish);
        let finish = segmented(
            "finish",
            finishes,
            at.unwrap_or(0),
            chosen(cx, |console, at| {
                if let (Some(form), Some(finish)) = (console.tool_form(), FINISHES.get(at)) {
                    form.finish = *finish;
                }
            }),
        );
        let finish = div()
            .flex()
            .items_center()
            .gap(px(space::ITEM_X))
            .child(small("Finish"))
            .child(finish);
        div()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_X))
            .children(
                self.parts
                    .iter()
                    .map(|part| named(part.label, part.field.clone())),
            )
            .child(wrapping_row().justify_between().child(toggle).child(finish))
    }
}
