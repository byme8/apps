use std::path::Path;

use gpui::{Context, Div, Rgba, SharedString, div, prelude::*, px};
use ui_kit_gpui::diff_view::mono_family;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::settings_page::{CELL_PAD, card, dim, page, row, section};
use ui_kit_gpui::theme::{STRONG, palette, radius, space, text};
use ui_kit_gpui::widgets::{button, labelled};

use super::SettingsWindow;
use crate::harness::{Harness, HarnessState, NEW_FOLDER};
use crate::server::ServerState;
use crate::server::runtime::{self, Survey};

const NOT_ON_PATH: &str = "It was not found on your PATH.";

struct Program<'a> {
    id: String,
    name: &'a str,
    version: Option<&'a str>,
    paths: Vec<&'a Path>,
    state: &'static str,
    trouble: Option<Trouble<'a>>,
}

struct Trouble<'a> {
    sentence: String,
    command: Option<&'a str>,
}

fn server_program<'a>(server: &'a ServerState, survey: &'a Survey) -> Program<'a> {
    let chosen = survey.chosen();
    let (state, trouble) = match server {
        ServerState::RuntimeMissing => (
            "Runtime missing",
            Some(Trouble {
                sentence: survey.shortfall(),
                command: Some(runtime::INSTALL_COMMAND),
            }),
        ),
        ServerState::Starting => ("Starting", None),
        ServerState::Running => ("Running", None),
        ServerState::Failed(reason) => (
            "Failed",
            Some(Trouble {
                sentence: if reason.is_empty() {
                    "The agent server has stopped.".into()
                } else {
                    reason.clone()
                },
                command: None,
            }),
        ),
    };
    let paths = match chosen {
        Some(runtime) => vec![runtime.path.as_path()],
        None => survey.found.iter().map(|r| r.path.as_path()).collect(),
    };
    Program {
        id: "server".into(),
        name: chosen.map_or("Bun or Node", |runtime| runtime.name),
        version: chosen.and_then(|runtime| runtime.version.as_deref()),
        paths,
        state,
        trouble,
    }
}

fn harness_program(harness: &Harness) -> Program<'_> {
    let (state, version, path, sentence) = match &harness.state {
        HarnessState::Ready { path, version } => ("Ready", Some(version), Some(path), None),
        HarnessState::Missing => ("CLI missing", None, None, Some(NOT_ON_PATH.to_string())),
        HarnessState::TooOld { path, version } => (
            "CLI too old",
            Some(version),
            Some(path),
            Some(format!(
                "Version {version} is installed, {} or newer is needed.",
                harness.min_version
            )),
        ),
        HarnessState::Unusable { path, reason } => (
            "CLI not working",
            None,
            Some(path),
            Some(format!("It did not report its version: {reason}.")),
        ),
    };
    Program {
        id: harness.id.clone(),
        name: &harness.name,
        version: version.map(String::as_str),
        paths: path.into_iter().map(|path| path.as_path()).collect(),
        state,
        trouble: sentence.map(|sentence| Trouble {
            sentence,
            command: Some(&harness.install_command),
        }),
    }
}

fn head(program: &Program, state_color: Rgba) -> Div {
    let name = div()
        .flex_none()
        .font_weight(STRONG)
        .text_color(palette().text_strong)
        .child(SharedString::from(program.name.to_string()));
    let version = program.version.map(|version| dim(version.to_string()));
    div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(space::ITEM_X))
        .child(name)
        .child(div().flex_1().min_w_0().children(version))
        .child(
            div()
                .flex_none()
                .text_color(state_color)
                .child(program.state),
        )
}

impl SettingsWindow {
    pub fn harnesses_page(&self, cx: &mut Context<Self>) -> Div {
        let shell = self.shell.read(cx);
        let (server, survey) = (shell.server.clone(), shell.survey.clone());
        let (harnesses, checking) = (shell.harnesses.clone(), shell.checking());
        let server_card = card().child(self.row(true, server_program(&server, &survey), cx));
        let lacking = server == ServerState::RuntimeMissing
            || harnesses.iter().any(|harness| harness.problem().is_some());
        let answers = matches!(server, ServerState::Starting | ServerState::Running);
        let harness_card = if answers && !harnesses.is_empty() {
            let mut rows = card();
            for (at, harness) in harnesses.iter().enumerate() {
                rows = rows.child(self.row(at == 0, harness_program(harness), cx));
            }
            rows
        } else {
            card().child(row(true).child(dim("Checked once the agent server runs.")))
        };
        let label = if checking { "Checking" } else { "Check again" };
        let again = labelled(button("check-again", label, !checking), label).when(!checking, |b| {
            b.on_click(cx.listener(|settings, _, _, cx| {
                settings.shell.update(cx, |shell, cx| shell.check_again(cx));
            }))
        });
        page()
            .line_height(px(text::LINE_BODY))
            .child(
                section("Agent server", None)
                    .child(server_card)
                    .inspect_as("agent server"),
            )
            .child(
                section("Harnesses", None)
                    .child(harness_card)
                    .inspect_as("harnesses"),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(space::ITEM_X))
                    .child(div().flex_none().child(again))
                    .children(lacking.then(|| div().flex_1().min_w_0().child(dim(NEW_FOLDER)))),
            )
    }

    fn row(&self, first: bool, program: Program, cx: &mut Context<Self>) -> Div {
        let p = palette();
        let state_color = if program.trouble.is_some() {
            p.danger_text
        } else {
            p.text_dim
        };
        let paths = program.paths.iter().map(|path| {
            div()
                .w_full()
                .font_family(mono_family(cx))
                .text_size(px(text::MONOSPACE))
                .text_color(p.text_dim)
                .child(path.display().to_string())
        });
        let mut body = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_Y))
            .child(head(&program, state_color))
            .children(paths);
        if let Some(trouble) = &program.trouble {
            body = body.child(div().w_full().child(trouble.sentence.clone()));
            if let Some(command) = trouble.command {
                body = body.child(self.command(&program, command, cx));
            }
        }
        row(first).py(px(CELL_PAD)).child(body)
    }

    fn command(&self, program: &Program, command: &str, cx: &mut Context<Self>) -> Div {
        let shown = if self.was_copied(&program.id) {
            "Copied"
        } else {
            "Copy"
        };
        let label = format!("{shown} the command for {}", program.name);
        let (id, copied) = (program.id.clone(), command.to_string());
        let copy = button(SharedString::from(format!("copy-{id}")), shown, true);
        let copy = labelled(copy, label).on_click(cx.listener(move |settings, _, _, cx| {
            settings.copy(id.clone(), copied.clone(), cx);
        }));
        let code = div()
            .flex_1()
            .min_w_0()
            .px(px(space::INSET_PAD))
            .py(px(space::ITEM_Y))
            .rounded(px(radius::ROW))
            .bg(palette().raised)
            .font_family(mono_family(cx))
            .text_size(px(text::MONOSPACE))
            .child(command.to_string());
        div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(space::ITEM_X))
            .child(code)
            .child(div().flex_none().child(copy))
    }
}
