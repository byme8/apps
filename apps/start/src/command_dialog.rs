use gpui::{App, Context, Entity, SharedString, Subscription, Window, prelude::*};
use ui_kit_gpui::dialog_focus::DialogFocus;
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};

use crate::command_dialog_kind::{CommandKind, build, describe, display_of};
use crate::commands::{Command, Store};

pub struct CommandDialog {
    pub name: Entity<TextField>,
    pub target: Entity<TextField>,
    pub display: Entity<TextField>,
    pub kind: CommandKind,
    pub editing: Option<Command>,
    pub error: Option<SharedString>,
    _events: [Subscription; 3],
}

pub struct DialogSlot {
    pub dialog: Option<CommandDialog>,
    pub focus: DialogFocus,
    pub opened: Option<f64>,
}

impl DialogSlot {
    pub fn new(cx: &mut App) -> Self {
        Self {
            dialog: None,
            focus: DialogFocus::new(cx),
            opened: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.dialog.is_some()
    }
}

pub trait CommandHost: Sized + 'static {
    fn slot(&mut self) -> &mut DialogSlot;
    fn store(&self) -> &Entity<Store>;
    fn clock(&self) -> f64;
    fn dialog_saved(
        &mut self,
        result: Result<(), String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    );
    fn dialog_closed(&mut self, window: &mut Window, cx: &mut Context<Self>);
}

pub fn edit_store<R>(store: &Entity<Store>, cx: &mut App, f: impl FnOnce(&mut Store) -> R) -> R {
    store.update(cx, |s, cx| {
        let r = f(s);
        cx.notify();
        r
    })
}

pub fn delete_command(
    store: &Entity<Store>,
    key: &Command,
    cx: &mut App,
) -> Option<Result<(), String>> {
    edit_store(store, cx, |s| s.remove(key).map(|_| s.save()))
}

pub fn open<H: CommandHost>(
    host: &mut H,
    editing: Option<Command>,
    window: &mut Window,
    cx: &mut Context<H>,
) {
    if host.slot().is_open() {
        return;
    }
    let existing = editing.clone();
    let (kind, target_text) = existing
        .as_ref()
        .map_or((CommandKind::Url, String::new()), |c| describe(&c.target));
    let display_text = existing
        .as_ref()
        .map_or("", |c| display_of(&c.target))
        .to_owned();
    let name_text = existing.map(|c| c.name).unwrap_or_default();
    let name = cx.new(|cx| {
        TextField::new(cx)
            .with_label("Name")
            .with_placeholder("What you type to find it, for example gh")
            .with_text(name_text)
    });
    let target = cx.new(|cx| {
        TextField::new(cx)
            .with_label("Target")
            .with_placeholder("Address, program or command line")
            .with_text(target_text)
    });
    let display = cx.new(|cx| {
        TextField::new(cx)
            .with_label("Display")
            .with_placeholder("Text to show, for example {devices.0.battery.level}%")
            .with_text(display_text)
    });
    let events = [
        cx.subscribe_in(&name, window, on_field::<H>),
        cx.subscribe_in(&target, window, on_field::<H>),
        cx.subscribe_in(&display, window, on_field::<H>),
    ];
    host.slot().dialog = Some(CommandDialog {
        name,
        target,
        display,
        kind,
        editing,
        error: None,
        _events: events,
    });
    cx.notify();
}

fn on_field<H: CommandHost>(
    host: &mut H,
    _: &Entity<TextField>,
    e: &TextFieldEvent,
    window: &mut Window,
    cx: &mut Context<H>,
) {
    match e {
        TextFieldEvent::Changed => {
            if let Some(d) = &mut host.slot().dialog {
                d.error = None;
            }
            cx.notify();
        }
        TextFieldEvent::Submit => save(host, window, cx),
        TextFieldEvent::Cancel => close(host, window, cx),
    }
}

pub fn set_kind<H: CommandHost>(host: &mut H, kind: CommandKind, cx: &mut Context<H>) {
    if let Some(d) = &mut host.slot().dialog {
        d.kind = kind;
        d.error = None;
    }
    cx.notify();
}

pub fn save<H: CommandHost>(host: &mut H, window: &mut Window, cx: &mut Context<H>) {
    let store = host.store().clone();
    let Some(d) = &mut host.slot().dialog else {
        return;
    };
    let name = d.name.read(cx).text().trim().to_owned();
    let target_text = d.target.read(cx).text().trim().to_owned();
    let display_text = d.display.read(cx).text().to_owned();
    let own = d.editing.as_ref().and_then(|k| store.read(cx).position(k));
    let clash = store.read(cx).find(&name).filter(|&i| Some(i) != own);
    d.error = if name.is_empty() {
        Some("Give the command a name.".into())
    } else if target_text.is_empty() {
        Some(format!("Enter the {}.", d.kind.target_label().to_lowercase()).into())
    } else if clash.is_some() {
        Some(format!("A command named {name} already exists.").into())
    } else {
        None
    };
    if d.error.is_some() {
        cx.notify();
        return;
    }
    let command = Command {
        name,
        target: build(d.kind, &target_text, &display_text),
    };
    let editing = d.editing.clone();
    let result = edit_store(&store, cx, |s| {
        s.put(editing.as_ref(), command);
        s.save()
    });
    close(host, window, cx);
    host.dialog_saved(result, window, cx);
}

pub fn close<H: CommandHost>(host: &mut H, window: &mut Window, cx: &mut Context<H>) {
    let slot = host.slot();
    slot.dialog = None;
    slot.focus.close(window, cx);
    host.dialog_closed(window, cx);
    cx.notify();
}
