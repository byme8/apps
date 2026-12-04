use gpui::{ClickEvent, Context, Div, Stateful, Window, div, prelude::*, px};
use ui_kit_gpui::columns::empty_note;
use ui_kit_gpui::dialog::{actions, confirm_panel, subtitle};
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{button, primary_button};

use super::dialogs::{body as dialog_body, inset, row};
use super::propagate::{moved, steps_label, summary};
use super::shell::Shell;
use crate::git::flow_merge::{Merged, Report, StopReason};
use crate::git::flow_plan::Step;

fn commits(n: u32) -> String {
    if n == 1 {
        "1 commit".into()
    } else {
        format!("{n} commits")
    }
}

fn outcome(report: Option<&Report>, i: usize) -> Option<(String, bool)> {
    let report = report?;
    if let Some((_, _, kind)) = report.merged.get(i) {
        let text = match kind {
            Merged::UpToDate => "already up to date",
            Merged::FastForward => "merged: fast-forward",
            Merged::MergeCommit => "merged: merge commit",
        };
        return Some((text.into(), false));
    }
    match &report.stopped {
        Some(stop) if stop.index == i => Some(match &stop.reason {
            StopReason::Conflicts(_) => ("stopped here: conflicts".into(), true),
            StopReason::Failed(e) => (format!("stopped here: {e}"), true),
        }),
        _ => Some(("not run".into(), false)),
    }
}

fn step_row(i: usize, step: &Step, report: Option<&Report>) -> Div {
    let p = palette();
    let detail = if step.commits_brought == 0 {
        "up to date".to_string()
    } else {
        let kind = if step.ff_possible {
            "fast-forward"
        } else {
            "merge"
        };
        format!("{kind} · {}", commits(step.commits_brought))
    };
    let mut step_row = div().flex().flex_col().child(
        row()
            .justify_between()
            .gap(px(space::ITEM_X))
            .child(
                div()
                    .min_w_0()
                    .text_color(p.text_strong)
                    .child(format!("{} → {}", step.from, step.to)),
            )
            .child(div().flex_none().text_color(p.text_dim).child(detail)),
    );
    if !step.conflicts.is_empty() {
        step_row = step_row.child(
            row()
                .id(("step-conflicts", i))
                .text_color(p.danger_text)
                .child(format!("Conflicts in {}", step.conflicts.join(", "))),
        );
    }
    if let Some((text, bad)) = outcome(report, i) {
        let color = if bad { p.danger_text } else { p.text_dim };
        step_row = step_row.child(row().text_color(color).child(text));
    }
    step_row
}

impl Shell {
    pub fn propagate_accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.propagate() {
            Some(d) if d.report.is_some() => {
                self.close_overlay(window, cx);
            }
            Some(d) if d.pending() > 0 => self.run_propagate(cx),
            _ => {}
        }
    }

    pub fn propagate_panel(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = palette();
        let busy = self.busy();
        let Some(dialog) = self.propagate() else {
            return confirm_panel("propagate-dialog", "");
        };
        let title = dialog.title.clone();
        let pending = dialog.pending();
        let report = dialog.report.clone();
        let conflicted =
            matches!(&dialog.plan, Some(Ok(s)) if s.iter().any(|s| !s.conflicts.is_empty()));
        let body = match &dialog.plan {
            None => dialog_body(empty_note("Working out the merges...")),
            Some(Err(e)) => dialog_body(div().text_color(p.danger_text).child(e.clone())),
            Some(Ok(steps)) if steps.is_empty() => {
                dialog_body(empty_note("No branch in the flow follows this one."))
            }
            Some(Ok(steps)) => inset(
                "propagate-steps",
                &self.chrome.dialog.scroll,
                steps
                    .iter()
                    .enumerate()
                    .map(|(i, step)| step_row(i, step, report.as_ref()).into_any_element())
                    .collect::<Vec<_>>(),
            ),
        };
        let note: String = match report.as_ref().map(summary) {
            Some((_, false)) => "Merged locally. Push each branch when you are ready.".into(),
            Some((text, true)) if report.as_ref().is_some_and(|r| moved(r) > 0) => {
                format!("{text} The steps before it stay merged locally. Nothing is pushed.")
            }
            Some((text, true)) => text,
            None if conflicted => "Merging goes step by step and stops at the first conflict; the steps before it stay merged. Nothing is pushed.".into(),
            None => "Each step fast-forwards when it can and makes a merge commit otherwise. Nothing is pushed.".into(),
        };
        let mut buttons = actions();
        if report.is_none() {
            buttons = buttons
                .child(
                    button("propagate-cancel", "Cancel", true).on_click(cx.listener(
                        |shell, _: &ClickEvent, window, cx| {
                            shell.close_overlay(window, cx);
                        },
                    )),
                )
                .child(
                    primary_button(
                        "propagate-run",
                        format!("Merge {}", steps_label(pending)),
                        p.accent,
                        pending > 0 && !busy,
                    )
                    .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| shell.run_propagate(cx))),
                );
        } else {
            buttons = buttons.child(
                primary_button("propagate-close", "Close", p.accent, true).on_click(cx.listener(
                    |shell, _: &ClickEvent, window, cx| {
                        shell.close_overlay(window, cx);
                    },
                )),
            );
        }
        confirm_panel("propagate-dialog", title)
            .child(subtitle(note))
            .child(body)
            .child(buttons)
    }
}
