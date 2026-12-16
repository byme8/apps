use gpui::{Context, Keystroke, Subscription, Window};

use super::SettingsWindow;
use crate::keymap_file::KeymapFile;
use crate::ui::key_check::{HOST_OS, effective, normal};
use crate::ui::key_conflicts::{git_user, kit_user};
use crate::ui::key_table::{KeyEntry, find, table};
use crate::ui::keymap_live;

const MODIFIER_KEYS: [&str; 9] = [
    "shift", "control", "ctrl", "alt", "platform", "cmd", "function", "fn", "capslock",
];

pub enum Owner {
    Git(&'static KeyEntry),
    Kit(String),
}

pub struct Clash {
    pub keys: String,
    pub owner: Owner,
}

pub struct KeyRecording {
    pub index: usize,
    pub clash: Option<Clash>,
    _keys: Subscription,
}

pub enum Recording {
    Keys(KeyRecording),
    ConfirmResetAll,
}

fn set_keys(file: &mut KeymapFile, entry: &KeyEntry, keys: Vec<String>) {
    if keys
        .iter()
        .map(String::as_str)
        .eq(entry.defaults.iter().copied())
    {
        file.bindings.remove(entry.action);
    } else {
        file.bindings.insert(entry.action.to_string(), keys);
    }
}

impl SettingsWindow {
    pub(super) fn start_record(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if keymap_live::state(cx).error.is_some() {
            self.note = Some(keymap_live::BROKEN.into());
            cx.notify();
            return;
        }
        let this = cx.entity().downgrade();
        let handle = window.window_handle();
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() != handle {
                return;
            }
            let stroke = event.keystroke.clone();
            let used = this.update(cx, |s, cx| s.on_record_key(&stroke, cx));
            if used.unwrap_or(false) {
                cx.stop_propagation();
            }
        });
        self.record = Some(Recording::Keys(KeyRecording {
            index,
            clash: None,
            _keys: keys,
        }));
        cx.notify();
    }

    pub(super) fn stop_record(&mut self, cx: &mut Context<Self>) {
        if self.record.take().is_some() {
            cx.notify();
        }
    }

    pub(super) fn ask_reset_all(&mut self, cx: &mut Context<Self>) {
        self.record = Some(Recording::ConfirmResetAll);
        cx.notify();
    }

    pub(super) fn reset_all(&mut self, cx: &mut Context<Self>) {
        self.record = None;
        self.edit_keymap(cx, |file| {
            file.bindings.retain(|action, _| find(action).is_none())
        });
    }

    fn on_record_key(&mut self, stroke: &Keystroke, cx: &mut Context<Self>) -> bool {
        let Some(Recording::Keys(rec)) = self.record.as_mut() else {
            return false;
        };
        let bare = !stroke.modifiers.modified();
        if MODIFIER_KEYS.contains(&stroke.key.as_str()) {
            return true;
        }
        if rec.clash.is_some() {
            if bare && stroke.key == "escape" {
                self.stop_record(cx);
            }
            return true;
        }
        let index = rec.index;
        match stroke.key.as_str() {
            "escape" if bare => self.stop_record(cx),
            "backspace" if bare => self.commit(index, Vec::new(), None, cx),
            _ => {
                let keys = stroke.unparse(HOST_OS);
                let entry = &table()[index];
                let file = keymap_live::state(cx).file;
                let owner = match git_user(entry, &keys, &file) {
                    Some(other) => Some(Owner::Git(other)),
                    None => kit_user(entry, &keys, cx).map(Owner::Kit),
                };
                match owner {
                    Some(owner) => {
                        rec.clash = Some(Clash { keys, owner });
                        cx.notify();
                    }
                    None => self.commit(index, vec![keys], None, cx),
                }
            }
        }
        true
    }

    pub(super) fn accept_clash(&mut self, cx: &mut Context<Self>) {
        let Some(Recording::Keys(rec)) = self.record.as_ref() else {
            return;
        };
        let Some(Clash {
            keys,
            owner: Owner::Git(other),
        }) = rec.clash.as_ref()
        else {
            return;
        };
        let (index, keys, other) = (rec.index, keys.clone(), *other);
        self.commit(index, vec![keys], Some(other), cx);
    }

    fn commit(
        &mut self,
        index: usize,
        keys: Vec<String>,
        take_from: Option<&'static KeyEntry>,
        cx: &mut Context<Self>,
    ) {
        self.record = None;
        self.edit_keymap(cx, move |file| {
            let taken = keys.first().and_then(|k| normal(k));
            if let Some(other) = take_from {
                let rest = effective(other, file)
                    .into_iter()
                    .filter(|k| normal(k) != taken)
                    .collect();
                set_keys(file, other, rest);
            }
            set_keys(file, &table()[index], keys);
        });
    }

    fn edit_keymap(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut KeymapFile)) {
        self.note = keymap_live::edit(cx, change).err().map(Into::into);
        cx.notify();
    }

    pub(super) fn reset_keys(&mut self, index: usize, cx: &mut Context<Self>) {
        let action = table()[index].action;
        self.edit_keymap(cx, |file| {
            file.bindings.remove(action);
        });
    }
}
