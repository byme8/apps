use gpui::{
    AnyElement, App, Context, Div, FontWeight, Rgba, StyledText, TextRun, div, font, prelude::*, px,
};
use ui_kit_gpui::diff_view::mono_family;
use ui_kit_gpui::theme::{self, palette, space, text};
use ui_kit_gpui::widgets::{button, card, labelled, primary_button};
use ui_kit_gpui::{glyph, icons};

use super::{Pane, PaneEvent};
use crate::harness::{Harness, NEW_FOLDER, NotReady};
use crate::server::event::Failure;
use crate::server::runtime;
use crate::thread::state::Problem;

const STDERR_LINES: usize = 8;
const GLYPH_SIZE: f32 = 16.0;
const LINE: f32 = 20.0;
const PAD_X: f32 = 14.0;
const EDGE: f32 = 0.32;
const FILL: f32 = 0.04;
const INK: f32 = 0.8;

enum Piece {
    Words(String),
    Code(String),
}

use Piece::{Code, Words};

struct Wording {
    title: Vec<Piece>,
    detail: Vec<Piece>,
    stderr: String,
}

impl Wording {
    fn new(title: Vec<Piece>, detail: Vec<Piece>) -> Self {
        Self {
            title,
            detail,
            stderr: String::new(),
        }
    }

    fn failure(title: String, failure: &Failure) -> Self {
        let lines: Vec<&str> = failure.stderr.lines().collect();
        let shown = lines.len().saturating_sub(STDERR_LINES);
        Self {
            title: vec![Words(title)],
            detail: vec![Words(failure.message.clone())],
            stderr: lines[shown..].join("\n"),
        }
    }
}

fn installed() -> String {
    format!(" in a terminal, then press Retry. {NEW_FOLDER}")
}

fn wording(problem: &Problem, name: &str, harness: Option<&Harness>) -> Wording {
    let told = |command: fn(&Harness) -> &String| harness.map(command).cloned().unwrap_or_default();
    match problem {
        Problem::NotReady(NotReady::RuntimeMissing(survey)) => Wording::new(
            vec![Words("Bun or Node is needed.".into())],
            vec![
                Words(format!("{} Run ", survey.shortfall())),
                Code(runtime::INSTALL_COMMAND.into()),
                Words(installed()),
            ],
        ),
        Problem::NotReady(NotReady::CliMissing) => Wording::new(
            vec![Words(format!("{name} is not installed."))],
            vec![
                Words("It was not found on your PATH. Run ".into()),
                Code(told(|harness| &harness.install_command)),
                Words(installed()),
            ],
        ),
        Problem::NotReady(NotReady::CliUnusable { program, reason }) => Wording::new(
            vec![Words(format!("{name} did not report its version."))],
            vec![
                Code(format!("{} --version", program.display())),
                Words(format!(": {reason}")),
            ],
        ),
        Problem::NotReady(NotReady::CliTooOld { found }) => Wording::new(
            vec![Words(format!("{name} is too old."))],
            vec![
                Words(format!(
                    "Version {found} is installed, {} or newer is needed. Run ",
                    told(|harness| &harness.min_version)
                )),
                Code(told(|harness| &harness.install_command)),
                Words(installed()),
            ],
        ),
        Problem::SignIn(detail) => Wording::new(
            vec![
                Words(format!("{name} is not signed in. Run ")),
                Code(told(|harness| &harness.sign_in_command)),
                Words(" in a terminal, then press Retry.".into()),
            ],
            vec![Words(detail.clone())],
        ),
        Problem::Folder(detail) => Wording::new(
            vec![Words("The folder is missing.".into())],
            vec![Words(detail.clone())],
        ),
        Problem::Gone(why) => Wording::new(
            vec![Words(format!(
                "{name} cannot go on with this conversation."
            ))],
            vec![Words(why.clone())],
        ),
        Problem::Agent(failure) => Wording::failure(format!("{name} reported an error."), failure),
        Problem::Disconnected(failure) => {
            Wording::failure("The connection to the agent server ended.".into(), failure)
        }
    }
}

fn line(pieces: Vec<Piece>, color: Rgba, weight: FontWeight, cx: &App) -> Div {
    let mut shown = String::new();
    let mut runs = Vec::with_capacity(pieces.len());
    for piece in pieces {
        let (words, family) = match piece {
            Words(words) => (words, theme::fonts(cx).body.clone()),
            Code(code) => (code, mono_family(cx)),
        };
        let mut face = font(family);
        face.weight = weight;
        runs.push(TextRun {
            len: words.len(),
            font: face,
            color: color.into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        });
        shown.push_str(&words);
    }
    div().w_full().when(!shown.is_empty(), |d| {
        d.child(StyledText::new(shown).with_runs(runs))
    })
}

fn actions(problem: &Problem, cx: &mut Context<Pane>) -> Div {
    let can_retry = !matches!(problem, Problem::Gone(_));
    let can_remove = matches!(problem, Problem::Gone(_) | Problem::Folder(_));
    let needs_settings = matches!(problem, Problem::NotReady(_));
    let retry = primary_button("retry", "Retry", palette().primary, true);
    let retry = labelled(retry, "Retry").on_click(cx.listener(|pane, _, _, cx| pane.retry(cx)));
    let remove = labelled(button("remove", "Remove", true), "Remove")
        .on_click(cx.listener(|_, _, _, cx| cx.emit(PaneEvent::Remove)));
    let settings = labelled(
        button("open-settings", "Open Settings", true),
        "Open Settings",
    )
    .on_click(cx.listener(|_, _, _, cx| cx.emit(PaneEvent::OpenSettings)));
    div()
        .flex()
        .gap(px(space::ITEM_X))
        .when(can_retry, |d| d.child(retry))
        .when(can_remove, |d| d.child(remove))
        .when(needs_settings, |d| d.child(settings))
}

pub fn render(
    problem: &Problem,
    agent: &str,
    harness: Option<&Harness>,
    cx: &mut Context<Pane>,
) -> AnyElement {
    let actions = actions(problem, cx);
    panel(wording(problem, agent, harness), actions, cx)
}

pub fn unreadable(error: &str, cx: &mut Context<Pane>) -> AnyElement {
    let title = format!("This conversation cannot be read: {error}");
    let retry = primary_button("read-again", "Retry", palette().primary, true);
    let retry = labelled(retry, "Retry").on_click(cx.listener(|pane, _, _, cx| pane.read_copy(cx)));
    let actions = div().flex().child(retry);
    panel(Wording::new(vec![Words(title)], Vec::new()), actions, cx)
}

fn panel(words: Wording, actions: Div, cx: &App) -> AnyElement {
    let p = palette();
    let has_detail = !words.detail.is_empty();
    let ink = theme::tint(p.danger_text, INK);
    let title = line(words.title, ink, theme::MEDIUM, cx).flex_1().min_w_0();
    let mark = icons::glyph(glyph::WARNING_CIRCLE, GLYPH_SIZE, p.danger_text, cx);
    let heading = div()
        .w_full()
        .flex()
        .items_start()
        .gap(px(space::ITEM_X))
        .child(mark.mt(px((LINE - GLYPH_SIZE) / 2.0)))
        .child(title);
    let panel = card()
        .w_full()
        .px(px(PAD_X))
        .py(px(space::INSET_PAD))
        .gap(px(space::INSET_PAD_Y))
        .border_color(theme::tint(p.danger, EDGE))
        .bg(theme::lerp(p.canvas, p.danger, FILL))
        .shadow(Vec::new())
        .text_size(px(text::READING))
        .line_height(px(LINE))
        .child(heading)
        .when(has_detail, |d| {
            d.child(line(words.detail, p.text, theme::REGULAR, cx))
        })
        .when(!words.stderr.is_empty(), |d| {
            d.child(
                div()
                    .w_full()
                    .font_family(mono_family(cx))
                    .text_size(px(text::SMALL))
                    .line_height(px(text::LINE_SMALL))
                    .text_color(p.text_dim)
                    .child(words.stderr),
            )
        })
        .child(actions);
    div()
        .w_full()
        .flex_none()
        .px(px(space::GUTTER))
        .pb(px(space::GUTTER))
        .child(panel)
        .into_any_element()
}
