use std::path::PathBuf;

use gpui::prelude::*;
use gpui::{AppContext, ClickEvent, Context, Div, Entity, Stateful, Subscription, Window, div};
use ui_kit_gpui::dialog::{actions, confirm_panel, subtitle};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};
use ui_kit_gpui::theme::palette;
use ui_kit_gpui::widgets::{button, primary_button};

use super::dialogs::{Dialog, body};
use super::shell::Shell;
use crate::git::identity::{self, Setting};

pub struct IdentityEdit {
    pub path: PathBuf,
    pub name: Entity<TextField>,
    pub email: Entity<TextField>,
    pub error: Option<String>,
    _events: [Subscription; 2],
}

fn own(s: Option<&Setting>) -> String {
    s.filter(|s| s.is_local())
        .map(|s| s.value.clone())
        .unwrap_or_default()
}

fn placeholder(label: &str, s: Option<&Setting>) -> String {
    match s.filter(|s| !s.is_local()) {
        Some(s) => format!("{} ({} config)", s.value, s.scope),
        None => label.to_string(),
    }
}

impl Shell {
    pub fn open_identity(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let id = self
            .start
            .identities
            .get(&path)
            .cloned()
            .unwrap_or_default();
        let field = |cx: &mut Context<Self>, label: &'static str, s: Option<&Setting>| {
            let (text, hint) = (own(s), placeholder(label, s));
            cx.new(|cx| {
                TextField::new(cx)
                    .with_text(text)
                    .with_placeholder(hint)
                    .with_label(label)
            })
        };
        let name = field(cx, "Name", id.name.as_ref());
        let email = field(cx, "Email", id.email.as_ref());
        let on_event = |shell: &mut Self,
                        _: &Entity<TextField>,
                        e: &TextFieldEvent,
                        w: &mut Window,
                        cx: &mut Context<Self>| match e {
            TextFieldEvent::Cancel => {
                shell.close_overlay(w, cx);
            }
            TextFieldEvent::Changed => {
                if let Some(Dialog::Identity(d)) = &mut shell.ops.dialog {
                    d.error = None;
                }
                cx.notify();
            }
            TextFieldEvent::Submit => shell.save_identity(w, cx),
        };
        let events = [
            cx.subscribe_in(&name, window, on_event),
            cx.subscribe_in(&email, window, on_event),
        ];
        let edit = IdentityEdit {
            path,
            name,
            email,
            error: None,
            _events: events,
        };
        self.ask(Dialog::Identity(edit), window, cx);
    }

    fn save_identity(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Dialog::Identity(d)) = &mut self.ops.dialog else {
            return;
        };
        let (name, email) = (
            d.name.read(cx).text().to_string(),
            d.email.read(cx).text().to_string(),
        );
        match identity::write_local(&d.path, &name, &email) {
            Ok(id) => {
                let path = d.path.clone();
                self.start.identities.set(path, id);
                self.close_overlay(window, cx);
            }
            Err(e) => d.error = Some(format!("Could not save the author: {e}")),
        }
        cx.notify();
    }

    pub(super) fn identity_panel(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let Some(Dialog::Identity(d)) = &self.ops.dialog else {
            return confirm_panel("identity-dialog", "");
        };
        let p = palette();
        let note = format!(
            "Saved to {} only. Leave a field empty to use the global setting.",
            d.path.display()
        );
        let (name, email, error) = (d.name.clone(), d.email.clone(), d.error.clone());
        let initial = self.cancel_focus();
        confirm_panel("identity-dialog", "Commit author")
            .child(subtitle(note))
            .child(body(name))
            .child(body(email))
            .when_some(error, |panel, e| {
                panel.child(body(div().text_color(p.danger_text).child(e)))
            })
            .child(
                actions()
                    .child(
                        button("dialog-cancel", "Cancel", true)
                            .when_some(initial, |b, h| b.track_focus(&h))
                            .on_click(cx.listener(|shell, _: &ClickEvent, window, cx| {
                                shell.close_overlay(window, cx);
                            })),
                    )
                    .child(
                        primary_button("identity-save", "Save", p.accent, true).on_click(
                            cx.listener(|shell, _: &ClickEvent, window, cx| {
                                shell.save_identity(window, cx)
                            }),
                        ),
                    ),
            )
    }
}
