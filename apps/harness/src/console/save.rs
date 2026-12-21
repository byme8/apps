use gpui::{Context, Div, Focusable, Subscription, Window, div, prelude::*, px};
use ui_kit_gpui::settings_page::card;
use ui_kit_gpui::text_field::TextFieldEvent;
use ui_kit_gpui::theme::space;

use super::Console;
use super::parts::{Field, Look, line, named, press, problem, strong, text_of};
use crate::server::command::Command;
use crate::server::manual::Group;

pub struct SaveForm {
    name: Field,
    about: Field,
    pub problem: Option<String>,
    _subscriptions: [Subscription; 2],
}

fn name_problem(name: &str) -> Option<&'static str> {
    if name.is_empty() {
        return Some("Give the scenario a name.");
    }
    let is_valid = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    (!is_valid).then_some("Use letters, digits and dashes only.")
}

impl Console {
    pub fn open_save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = line("Name", "", cx);
        let about = line("Description", "", cx);
        let submits = [&name, &about].map(|field| {
            cx.subscribe(field, |console, _, event, cx| match event {
                TextFieldEvent::Submit => console.save(cx),
                TextFieldEvent::Changed => {
                    if let Some(save) = &mut console.save {
                        save.problem = None;
                    }
                    cx.notify();
                }
                TextFieldEvent::Cancel => {
                    console.save = None;
                    cx.notify();
                }
            })
        });
        window.focus(&name.focus_handle(cx), cx);
        self.save = Some(SaveForm {
            name,
            about,
            problem: None,
            _subscriptions: submits,
        });
        self.show_log();
        cx.notify();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let Some(save) = &mut self.save else {
            return;
        };
        let name = text_of(&save.name, cx).trim().to_string();
        let about = text_of(&save.about, cx).trim().to_string();
        let taken = self.scenarios.list.iter().any(|known| known.name == name);
        let refused = name_problem(&name)
            .or_else(|| taken.then_some("A scenario with this name already exists."))
            .or_else(|| {
                about
                    .is_empty()
                    .then_some("Say in a few words what it shows.")
            });
        save.problem = refused.map(str::to_string);
        if refused.is_none() {
            let thread = self.shell.read(cx).thread_id();
            self.send(
                Command::SaveScenario {
                    thread,
                    name,
                    about,
                },
                cx,
            );
        }
        cx.notify();
    }

    pub fn saved(&mut self, cx: &Context<Self>) {
        if let Some(save) = self.save.take() {
            let name = text_of(&save.name, cx);
            let name = name.trim();
            self.note(format!("Saved as {name}. It is listed under Saved."));
            self.scenarios.unfold(Group::Saved);
        }
    }

    pub fn save_form(&self, cx: &Context<Self>) -> Option<Div> {
        let save = self.save.as_ref()?;
        let cancel = press(
            Look::Plain,
            "cancel-save",
            "Cancel",
            None,
            cx,
            |console, _, cx| {
                console.save = None;
                cx.notify();
            },
        );
        let go = press(
            Look::Primary,
            "save-scenario",
            "Save scenario",
            self.why_blocked(),
            cx,
            |console, _, cx| console.save(cx),
        );
        let actions = div()
            .flex()
            .justify_end()
            .gap(px(space::ITEM_X))
            .child(cancel)
            .child(go);
        Some(
            card()
                .p(px(space::INSET_PAD))
                .gap(px(space::ITEM_X))
                .child(strong("Save as scenario"))
                .child(named("Name", save.name.clone()))
                .children(save.problem.clone().map(problem))
                .child(named("Description", save.about.clone()))
                .child(actions),
        )
    }
}
