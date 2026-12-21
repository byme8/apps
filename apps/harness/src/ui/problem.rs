use gpui::{
    AnyElement, App, Context, Div, FontWeight, Rgba, StyledText, TextRun, div, font, prelude::*, px,
};
use ui_kit_gpui::diff_view::mono_family;
use ui_kit_gpui::markdown_view::READING_WIDTH;
use ui_kit_gpui::theme::{self, palette, space, text};
use ui_kit_gpui::widgets::{button, card, labelled};

use super::settings;
use super::shell::Shell;
use crate::harness::{Harness, NEW_FOLDER, NotReady};
use crate::server::event::Failure;
use crate::server::runtime;
use crate::thread::state::Problem;

const STDERR_LINES: usize = 8;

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

pub fn render(
    problem: &Problem,
    agent: &str,
    harness: Option<&Harness>,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let p = palette();
    let words = wording(problem, agent, harness);
    let panel = card()
        .w_full()
        .p(px(space::DIALOG_PAD))
        .gap(px(space::INSET_PAD_Y))
        .text_size(px(text::BODY))
        .line_height(px(text::LINE_BODY))
        .child(line(words.title, p.text_strong, theme::STRONG, cx))
        .child(line(words.detail, p.text, theme::REGULAR, cx))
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
        .child(
            div()
                .flex()
                .gap(px(space::ITEM_X))
                .child(
                    labelled(button("retry", "Retry", true), "Retry")
                        .on_click(cx.listener(|shell, _, _, cx| shell.retry(cx))),
                )
                .when(matches!(problem, Problem::NotReady(_)), |d| {
                    let shell = cx.entity();
                    let open = button("open-settings", "Open Settings", true);
                    d.child(
                        labelled(open, "Open Settings")
                            .on_click(move |_, _, cx| settings::open(&shell, cx)),
                    )
                }),
        );
    div()
        .w_full()
        .flex()
        .flex_none()
        .justify_center()
        .py(px(space::INSET_PAD))
        .child(
            div()
                .w_full()
                .max_w(px(READING_WIDTH))
                .px(px(space::DIALOG_PAD))
                .child(panel),
        )
        .into_any_element()
}
