use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{Context, Window};

use super::Shell;
use crate::store::record::Record;
use crate::thread::{ThreadId, cited_message};
use crate::ui::pane::PaneEvent;
use crate::ui::settings;

const TITLE_LENGTH: usize = 80;

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as u64)
}

fn title_of(message: &str) -> Option<String> {
    let cited = cited_message::parse(message);
    let text = cited.as_ref().map_or(message, |(_, text)| text.as_str());
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    Some(line.chars().take(TITLE_LENGTH).collect())
}

impl Shell {
    pub(super) fn heard(
        &mut self,
        thread: ThreadId,
        event: &PaneEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            PaneEvent::Shown => self.send_dev_prompt(cx),
            PaneEvent::Woken => {
                if let Some(pane) = self.panes.get(&thread).cloned() {
                    self.supply(&pane, cx);
                }
            }
            PaneEvent::Changed => {
                self.tend(thread, false, cx);
                self.refresh(cx);
            }
            PaneEvent::UnsentChanged => self.unsent_changed(thread, cx),
            PaneEvent::ImagesDone(images) => self.images_done(thread, images, cx),
            PaneEvent::Prompted(text) => {
                self.save_unsent_of(thread, cx);
                self.write_down(thread, cx, |record| {
                    record.started = true;
                    record.used = now();
                    if record.title.is_none() {
                        record.title = title_of(text);
                    }
                });
            }
            PaneEvent::TurnEnded => {
                let is_seen = self.active == Some(thread) && window.is_window_active();
                self.details.update(cx, |details, _| details.expire());
                self.write_down(thread, cx, |record| {
                    record.settled = true;
                    record.used = now();
                    record.unseen = !is_seen;
                });
            }
            PaneEvent::Titled(title) => {
                self.write_down(thread, cx, |record| record.title = Some(title.clone()));
            }
            PaneEvent::SessionChanged(session) => {
                self.write_down(thread, cx, |record| {
                    record.session = Some(session.clone());
                    record.settled = false;
                });
            }
            PaneEvent::OptionPicked { id, value } => {
                self.write_down(thread, cx, |record| {
                    record.picked_mut().insert(id.clone(), value.clone());
                });
            }
            PaneEvent::HarnessPicked { harness, picked } => {
                self.switch(thread, harness, picked, cx);
            }
            PaneEvent::OptionsChanged => {
                let Some(pane) = self.panes.get(&thread) else {
                    return;
                };
                let picked = pane.read(cx).thread().picked().clone();
                self.write_down(thread, cx, |record| *record.picked_mut() = picked);
            }
            PaneEvent::Offered => {
                for pane in self.panes.values() {
                    pane.update(cx, |pane, cx| pane.read_offers(cx));
                }
            }
            PaneEvent::Retry => self.reconnect(cx),
            PaneEvent::Remove => self.ask_to_remove(thread, window, cx),
            PaneEvent::OpenSettings => self.open_settings(cx),
            PaneEvent::PickFolder(near) => self.pick_folder_for(thread, *near, window, cx),
            PaneEvent::SendModePicked(mode) => self.pick_send_mode(thread, *mode, cx),
        }
    }

    fn write_down(
        &mut self,
        thread: ThreadId,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut Record),
    ) {
        self.store.edit(cx, thread, edit);
        self.refresh(cx);
    }

    pub(super) fn open_settings(&self, cx: &mut Context<Self>) {
        let shell = cx.entity();
        cx.defer(move |cx| settings::open(&shell, cx));
    }
}
