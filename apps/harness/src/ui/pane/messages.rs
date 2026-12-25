use std::path::PathBuf;

use gpui::{App, Context, prelude::*};

use super::{Pane, PaneEvent};
use crate::server::command::Command;
use crate::thread::message::{ImageFile, Message, Outgoing, Picture, SendMode};

impl Pane {
    pub fn submit(&mut self, message: Message, cx: &mut Context<Self>) -> bool {
        if !self.takes_message() {
            return false;
        }
        let text = message.text.clone();
        let Some(sent) = self.thread.send(message) else {
            return false;
        };
        self.conversation.follow_end();
        self.go(sent, cx);
        cx.emit(PaneEvent::Prompted(text));
        cx.notify();
        true
    }

    pub(super) fn prompt(&mut self, outgoing: Outgoing, cx: &App) {
        self.save(cx);
        let Outgoing {
            id,
            uuid,
            message,
            context,
        } = outgoing;
        self.command(Command::Prompt {
            thread: self.thread.id,
            message: id,
            uuid,
            text: message.text,
            images: self.paths(&message.images),
            context: context.map(|context| context.text),
        });
    }

    pub(super) fn steer(&mut self, message: Message, cx: &mut Context<Self>) {
        let Some(outgoing) = self.thread.steer(message) else {
            return;
        };
        self.save(cx);
        self.conversation.follow_end();
        let Outgoing {
            id, uuid, message, ..
        } = outgoing;
        self.command(Command::Steer {
            thread: self.thread.id,
            message: id,
            uuid,
            text: message.text,
            images: self.paths(&message.images),
        });
        cx.notify();
    }

    fn paths(&self, files: &[ImageFile]) -> Vec<PathBuf> {
        files.iter().map(|file| self.images.join(&file.0)).collect()
    }

    pub(super) fn read_pictures(&mut self, at: usize, cx: &mut Context<Self>) {
        let entry = self.thread.transcript().entries().get(at);
        let Some(key) = entry.map(|entry| entry.key) else {
            return;
        };
        let Some(files) = self.thread.start_reading(key) else {
            return;
        };
        let paths = self.paths(&files);
        let reading = cx.background_spawn(async move {
            let pictures = paths.iter().map(|path| Picture::read(path));
            pictures.collect::<Vec<_>>()
        });
        cx.spawn(async move |pane, cx| {
            let pictures = reading.await;
            let _ = pane.update(cx, |pane, cx| {
                pane.thread.illustrate(key, pictures);
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn send(&mut self, cx: &mut Context<Self>) {
        if self.composer.is_blank(cx) {
            return;
        }
        if self.copy.is_reading() {
            self.copy.send_when_read();
            return;
        }
        let sends_now = self.takes_message();
        if !(sends_now || self.thread.is_busy()) || self.refusal_of_box().is_some() {
            return;
        }
        let message = self.composer.take(cx);
        if sends_now {
            self.submit(message, cx);
        } else {
            match self.thread.mode_now() {
                SendMode::Queue => self.thread.queue_mut().push(message),
                SendMode::Steer => self.steer(message, cx),
            }
        }
        self.unsent_changed(cx);
    }

    pub(super) fn give_back(&mut self, message: Message, cx: &mut Context<Self>) {
        self.composer.give_back(message, cx);
        self.unsent_changed(cx);
    }

    pub(super) fn give_up_held(&mut self, cx: &mut Context<Self>) -> bool {
        self.by_hand = None;
        if self.thread.preparing().is_some() {
            self.stop_small();
        }
        let held = self.thread.give_up_held();
        let is_held = held.is_some();
        if let Some(message) = held {
            self.give_back(message, cx);
        }
        is_held
    }

    pub(in crate::ui) fn unsent_changed(&mut self, cx: &mut Context<Self>) {
        cx.emit(PaneEvent::UnsentChanged);
        cx.notify();
    }

    pub(super) fn discard_images(images: Vec<ImageFile>, cx: &mut Context<Self>) {
        if !images.is_empty() {
            cx.emit(PaneEvent::ImagesDone(images));
        }
    }
}
