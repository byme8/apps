use gpui::{Context, Window};

use super::model_picker::ModelPicker;
use super::model_picker::agents::Agents;
use super::{Pane, PaneEvent};
use crate::server::command::Command;
use crate::server::event::OptionValue;

impl Pane {
    pub(super) fn set_option(&mut self, option: &str, value: &OptionValue, cx: &mut Context<Self>) {
        if self.thread.set_option(option, value) {
            self.command(Command::SetOption {
                thread: self.thread.id,
                option: option.to_string(),
                value: value.clone(),
            });
        } else if self.thread.pick_ahead(option, value) {
            cx.emit(PaneEvent::OptionPicked {
                id: option.to_string(),
                value: value.clone(),
            });
        }
        cx.notify();
    }

    pub(super) fn open_options(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let others = &self.options.others;
        let agents = Agents::of(&self.thread, self.harness.as_ref(), others);
        let picker = ModelPicker::open(&agents, window, cx);
        self.options.picker = Some(picker);
        cx.notify();
    }

    pub(super) fn close_options(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.options.picker.take().is_some() {
            self.focus_message(window, cx);
            cx.notify();
        }
    }

    pub(super) fn keep_offer(&mut self, cx: &mut Context<Self>) {
        let offer = self.thread.offer();
        if !self.thread.connected() || self.options.kept.as_ref() == Some(offer) {
            return;
        }
        let conversations = self.copy.conversations();
        conversations.keep_offer(self.thread.harness(), &self.folder, offer.clone());
        self.options.kept = Some(offer.clone());
        cx.emit(PaneEvent::Offered);
    }

    pub(super) fn read_offer(&mut self, cx: &mut Context<Self>) {
        if self.thread.connected() {
            return;
        }
        let harness = self.thread.harness().to_string();
        let conversations = self.copy.conversations();
        let reading = conversations.read_offer(&harness, &self.folder);
        cx.spawn(async move |pane, cx| {
            let Ok(Some(offer)) = reading.recv_async().await else {
                return;
            };
            let _ = pane.update(cx, |pane, cx| {
                if pane.thread.harness() == harness {
                    pane.thread.expect(offer);
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
