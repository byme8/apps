use gpui::{App, AppContext, Context, Entity, Subscription, Window};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};

use crate::env_vars::{self, Var};
use crate::env_window::{EnvWindow, Note};

pub struct VarRow {
    pub name: Entity<TextField>,
    pub value: Entity<TextField>,
    _events: [Subscription; 2],
}

pub fn field(label: &str, placeholder: &str, text: String, cx: &mut App) -> Entity<TextField> {
    let (label, placeholder) = (label.to_owned(), placeholder.to_owned());
    cx.new(|cx| {
        TextField::new(cx)
            .with_label(label)
            .with_placeholder(placeholder)
            .with_text(text)
    })
}

pub fn on_field(
    w: &mut EnvWindow,
    _: &Entity<TextField>,
    e: &TextFieldEvent,
    window: &mut Window,
    cx: &mut Context<EnvWindow>,
) {
    match e {
        TextFieldEvent::Changed => w.changed(cx),
        TextFieldEvent::Submit => w.save(window, cx),
        TextFieldEvent::Cancel => w.request_close(window, cx),
    }
}

pub fn var_row(var: Var, window: &mut Window, cx: &mut Context<EnvWindow>) -> VarRow {
    let name = field("Name", "Name", var.name, cx);
    let value = field("Value", "Value", var.value, cx);
    let events = [
        cx.subscribe_in(&name, window, on_field),
        cx.subscribe_in(&value, window, on_field),
    ];
    VarRow {
        name,
        value,
        _events: events,
    }
}

pub fn matches(query: &str, name: &str, value: &str) -> bool {
    query.is_empty() || name.to_lowercase().contains(query) || value.to_lowercase().contains(query)
}

pub fn wanted(rows: Vec<Var>, original: &[Var]) -> Vec<Var> {
    rows.into_iter()
        .filter(|v| {
            !v.value.is_empty()
                || original
                    .iter()
                    .any(|o| o.name.eq_ignore_ascii_case(&v.name))
        })
        .collect()
}

pub fn same(a: &[Var], b: &[Var]) -> bool {
    a.len() == b.len() && a.iter().all(|v| b.contains(v))
}

pub fn validate(vars: &[Var]) -> Result<(), String> {
    for (i, v) in vars.iter().enumerate() {
        if v.name.is_empty() {
            return Err("Every variable needs a name.".into());
        }
        if v.name.contains('=') {
            return Err(format!("{} contains =, which a name cannot.", v.name));
        }
        if vars[..i]
            .iter()
            .any(|o| o.name.eq_ignore_ascii_case(&v.name))
        {
            return Err(format!("{} is listed twice.", v.name));
        }
    }
    Ok(())
}

pub fn apply(original: &[Var], wanted: &[Var]) -> Result<(), String> {
    for old in original {
        if !wanted
            .iter()
            .any(|w| w.name.eq_ignore_ascii_case(&old.name))
        {
            env_vars::delete_user(&old.name)?;
        }
    }
    for w in wanted {
        if !original.iter().any(|o| o == w) {
            env_vars::set_user(&w.name, &w.value)?;
        }
    }
    Ok(())
}

impl EnvWindow {
    pub fn on_search(
        &mut self,
        field: &Entity<TextField>,
        e: &TextFieldEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match e {
            TextFieldEvent::Changed => cx.notify(),
            TextFieldEvent::Submit => self.save(window, cx),
            TextFieldEvent::Cancel if !field.read(cx).text().is_empty() => {
                field.update(cx, |f, cx| f.set_text("", cx));
                cx.notify();
            }
            TextFieldEvent::Cancel => self.request_close(window, cx),
        }
    }

    pub fn query(&self, cx: &App) -> String {
        self.search.read(cx).text().trim().to_lowercase()
    }

    fn current(&self, cx: &App) -> Vec<Var> {
        let rows = self
            .rows
            .iter()
            .map(|r| Var {
                name: r.name.read(cx).text().trim().to_owned(),
                value: r.value.read(cx).text().to_owned(),
            })
            .collect();
        wanted(rows, &self.original)
    }

    pub fn dirty(&self, cx: &App) -> bool {
        !same(&self.current(cx), &self.original)
    }

    pub fn changed(&mut self, cx: &mut Context<Self>) {
        self.note = None;
        self.close_armed = false;
        cx.notify();
    }

    pub fn add_var(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let row = var_row(
            Var {
                name: String::new(),
                value: String::new(),
            },
            window,
            cx,
        );
        row.name.update(cx, |f, cx| f.focus(window, cx));
        self.rows.push(row);
        self.search.update(cx, |f, cx| f.set_text("", cx));
        self.scroll.scroll_to_bottom();
        self.changed(cx);
    }

    pub fn remove_var(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if index >= self.rows.len() {
            return;
        }
        if self.path_row() == Some(index) {
            self.path = None;
        }
        self.rows.remove(index);
        window.focus(&self.focus, cx);
        self.changed(cx);
    }

    pub fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.dirty(cx) {
            return;
        }
        let wanted = self.current(cx);
        match validate(&wanted).and_then(|()| apply(&self.original, &wanted)) {
            Ok(()) => {
                env_vars::announce();
                let mut saved = wanted;
                saved.sort_by_key(|v| v.name.to_lowercase());
                self.original = saved;
                self.revert(window, cx);
                self.note = Some(Note {
                    text: "Saved. Programs started from now on see the change.".into(),
                    error: false,
                });
            }
            Err(err) => {
                self.note = Some(Note {
                    text: format!("Not saved: {err}").into(),
                    error: true,
                });
            }
        }
        cx.notify();
    }

    pub fn revert(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let expanded = self.path.is_some();
        self.path = None;
        self.rows = self
            .original
            .clone()
            .into_iter()
            .map(|v| var_row(v, window, cx))
            .collect();
        if expanded {
            self.expand_path(window, cx);
        }
        self.changed(cx);
        window.focus(&self.focus, cx);
    }

    pub fn request_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.dirty(cx) || self.close_armed {
            return window.remove_window();
        }
        self.close_armed = true;
        self.note = Some(Note {
            text: "Unsaved changes. Esc again discards them and closes.".into(),
            error: true,
        });
        cx.notify();
    }
}

#[cfg(test)]
#[path = "env_editor_tests.rs"]
mod tests;
