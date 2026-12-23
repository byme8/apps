use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, Rgba, ScrollHandle, Subscription,
    Window,
};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};
use ui_kit_gpui::theme::palette;

use crate::format::live_line;
use crate::groups::{self, Field, GroupDef, NAME_LIMIT, PatternCache};
use crate::shell::Shell;

pub const PATTERN_PLACEHOLDER: &str = r"e.g. ^(cargo|rustc)\.exe$";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stop {
    Name,
    Match,
    Pattern,
    Case,
    Cancel,
    Confirm,
}

impl Stop {
    const ALL: [Stop; 6] = [
        Stop::Name,
        Stop::Match,
        Stop::Pattern,
        Stop::Case,
        Stop::Cancel,
        Stop::Confirm,
    ];

    fn step(self, delta: isize) -> Stop {
        let n = Self::ALL.len() as isize;
        let i = Self::ALL.iter().position(|s| *s == self).unwrap_or(0) as isize;
        Self::ALL[(i + delta).rem_euclid(n) as usize]
    }
}

pub struct GroupDialog {
    pub editing: Option<u64>,
    pub name: Entity<TextField>,
    pub pattern: Entity<TextField>,
    pub field: Field,
    pub case_sensitive: bool,
    pub stop: Stop,
    pub control: FocusHandle,
    pub opened: Option<f64>,
    pub body_scroll: ScrollHandle,
    compiled: PatternCache,
    _subscriptions: [Subscription; 2],
}

pub struct Check {
    pub result: String,
    pub result_color: Rgba,
    pub name_error: Option<String>,
    pub can_confirm: bool,
}

impl GroupDialog {
    pub fn current_stop(&self, window: &Window, cx: &App) -> Stop {
        if self.name.read(cx).is_focused(window) {
            Stop::Name
        } else if self.pattern.read(cx).is_focused(window) {
            Stop::Pattern
        } else {
            self.stop
        }
    }
}

impl Shell {
    pub fn open_group_dialog(
        &mut self,
        editing: Option<u64>,
        def: GroupDef,
        select_name: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.restarting {
            return;
        }
        self.menu = None;
        let name = cx.new(|cx| TextField::new(cx).with_text(def.name).with_label("Name"));
        let pattern = cx.new(|cx| {
            TextField::new(cx)
                .with_text(def.pattern)
                .with_placeholder(PATTERN_PLACEHOLDER)
                .with_label("Pattern")
        });
        let on_event = |shell: &mut Shell,
                        _: &Entity<TextField>,
                        e: &TextFieldEvent,
                        window: &mut Window,
                        cx: &mut Context<Shell>| match e {
            TextFieldEvent::Changed => cx.notify(),
            TextFieldEvent::Submit => shell.confirm_group_dialog(window, cx),
            TextFieldEvent::Cancel => shell.close_group_dialog(window, cx),
        };
        let subscriptions = [
            cx.subscribe_in(&name, window, on_event),
            cx.subscribe_in(&pattern, window, on_event),
        ];
        let handle = name.read(cx).focus_handle(cx);
        window.focus(&handle, cx);
        if select_name {
            name.update(cx, |f, cx| f.select_all(cx));
        }
        self.dialog = Some(GroupDialog {
            editing,
            name,
            pattern,
            field: def.field,
            case_sensitive: def.case_sensitive,
            stop: Stop::Name,
            control: cx.focus_handle(),
            opened: None,
            body_scroll: ScrollHandle::new(),
            compiled: PatternCache::default(),
            _subscriptions: subscriptions,
        });
        cx.notify();
    }

    pub fn close_group_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.take().is_some() {
            window.focus(&self.focus, cx);
            cx.notify();
        }
    }

    pub fn check_group_dialog(&self, d: &GroupDialog, cx: &App) -> Check {
        let p = palette();
        let name = d.name.read(cx).text().trim();
        let pattern = d.pattern.read(cx).text();
        let taken = groups::name_taken(&self.model.groups, d.editing, name);
        let name_error = if taken {
            Some(format!("A group named {name} already exists."))
        } else if name.chars().count() > NAME_LIMIT {
            Some(format!(
                "A group name can be at most {NAME_LIMIT} characters."
            ))
        } else {
            None
        };
        let (result, result_color, valid) = if pattern.is_empty() {
            (
                "Type a pattern to see which processes it matches.".to_owned(),
                p.text_dim,
                false,
            )
        } else {
            match d.compiled.compile(pattern, d.case_sensitive) {
                Err(e) => (format!("Invalid pattern: {e}"), p.danger_text, false),
                Ok(regex) => {
                    let names: Vec<&str> = self
                        .model
                        .tree
                        .nodes
                        .iter()
                        .filter(|proc| groups::is_match(&regex, d.field, proc))
                        .map(|proc| proc.name.as_ref())
                        .collect();
                    let color = if names.is_empty() { p.text_dim } else { p.text };
                    (live_line(&names), color, true)
                }
            }
        };
        Check {
            result,
            result_color,
            can_confirm: valid && !name.is_empty() && name_error.is_none(),
            name_error,
        }
    }

    pub fn confirm_group_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(d) = self.dialog.as_ref() else {
            return;
        };
        if self.restarting || !self.check_group_dialog(d, cx).can_confirm {
            return;
        }
        let def = GroupDef {
            name: d.name.read(cx).text().trim().to_owned(),
            field: d.field,
            pattern: d.pattern.read(cx).text().to_owned(),
            case_sensitive: d.case_sensitive,
            collapsed: false,
            json: Default::default(),
        };
        match d.editing {
            Some(id) => self.model.update_group(id, def),
            None => self.model.add_group(def),
        }
        self.save_groups();
        self.close_group_dialog(window, cx);
        self.reveal_selection();
    }

    pub fn set_dialog_stop(&mut self, stop: Stop, window: &mut Window, cx: &mut Context<Self>) {
        let Some(d) = self.dialog.as_mut() else {
            return;
        };
        d.stop = stop;
        let handle = match stop {
            Stop::Name => d.name.read(cx).focus_handle(cx),
            Stop::Pattern => d.pattern.read(cx).focus_handle(cx),
            _ => d.control.clone(),
        };
        window.focus(&handle, cx);
        cx.notify();
    }

    pub fn step_dialog_focus(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(d) = self.dialog.as_ref() {
            let next = d.current_stop(window, cx).step(delta);
            self.set_dialog_stop(next, window, cx);
        }
    }

    pub fn activate_dialog_stop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(d) = self.dialog.as_mut() else {
            return;
        };
        match d.stop {
            Stop::Case => d.case_sensitive = !d.case_sensitive,
            Stop::Cancel => return self.close_group_dialog(window, cx),
            Stop::Confirm => return self.confirm_group_dialog(window, cx),
            Stop::Name | Stop::Match | Stop::Pattern => {}
        }
        cx.notify();
    }

    pub fn step_dialog_field(&mut self, delta: isize, cx: &mut Context<Self>) {
        let Some(d) = self.dialog.as_mut() else {
            return;
        };
        if d.stop == Stop::Match {
            let all = Field::ALL;
            let i = all.iter().position(|f| *f == d.field).unwrap_or(0) as isize;
            d.field = all[(i + delta).rem_euclid(all.len() as isize) as usize];
            cx.notify();
        }
    }
}
