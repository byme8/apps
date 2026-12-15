use gpui::{ClickEvent, Context, DismissEvent, Div, SharedString, Stateful, Window, prelude::*};
use ui_kit_gpui::glyph;
use ui_kit_gpui::icons;
use ui_kit_gpui::menu::{ContextMenu, MenuItem};
use ui_kit_gpui::theme::{palette, text};
use ui_kit_gpui::widgets::{labelled, quiet_button, tip};

const SPEED_TIP: &str = "Update speed";

use crate::keys::{Refresh, TogglePause};
use crate::sample::SampleResult;
use crate::settings::Speed;
use crate::shell::{Shell, Tone};
use crate::tree::{Column, Sort};

impl Shell {
    pub fn speed_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let value = self.settings.speed.label();
        let label = format!("{SPEED_TIP}: {value}");
        let enabled = !self.restarting;
        let caret = icons::glyph(glyph::CARET_DOWN, text::SMALL, palette().text_dim, cx);
        labelled(quiet_button("update-speed", value, enabled), label)
            .child(caret)
            .child(self.speed_anchor.probe())
            .occlude()
            .hoverable_tooltip(tip(SPEED_TIP))
            .when(enabled, |b| {
                b.on_click(cx.listener(|shell, e: &ClickEvent, window, cx| {
                    shell.open_speed_menu(e, window, cx)
                }))
            })
    }

    fn open_speed_menu(&mut self, e: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        let current = self.settings.speed;
        let this = cx.entity().downgrade();
        let items = Speed::ALL
            .into_iter()
            .map(|speed| {
                let this = this.clone();
                MenuItem::action(speed.label(), true, move |_, cx| {
                    let _ = this.update(cx, |shell, cx| shell.set_speed(speed, cx));
                })
                .checked(speed == current)
            })
            .collect();
        let anchor = self.speed_anchor.get();
        let menu = cx.new(|cx| match anchor {
            Some(bounds) => ContextMenu::anchored_to(bounds, items, window, cx),
            None => ContextMenu::new(e.position(), items, window, cx),
        });
        let subscription = cx.subscribe(&menu, |shell, _, _: &DismissEvent, cx| {
            shell.menu = None;
            cx.notify();
        });
        self.menu = Some((menu, subscription));
        cx.notify();
    }

    pub fn set_speed(&mut self, speed: Speed, cx: &mut Context<Self>) {
        if self.restarting {
            return;
        }
        if speed != Speed::Paused {
            self.resume_speed = speed;
        }
        if speed != self.settings.speed {
            self.settings.speed = speed;
            self.sampler.set_interval(speed.interval());
            self.event = None;
            self.save();
        }
        cx.notify();
    }

    pub fn set_sort(&mut self, sort: Sort, cx: &mut Context<Self>) {
        if self.restarting {
            return;
        }
        self.model.set_sort(sort);
        self.settings.sort = sort;
        self.save();
        self.reveal_selection();
        cx.notify();
    }

    pub fn receive(&mut self, result: SampleResult, cx: &mut Context<Self>) {
        match result {
            Ok(mut snapshot) if snapshot.fixed_only => {
                if let Some(machine) = snapshot.machine.take() {
                    self.perf.publish(machine);
                }
            }
            Ok(mut snapshot) => {
                if let Some(clock) = &mut self.scripted_clock {
                    *clock += 1.0;
                }
                let t = self.clock();
                self.perf.set_interval(self.settings.speed.interval());
                if let Some(machine) = snapshot.machine.take() {
                    self.perf.record(t, machine);
                }
                let memory = snapshot.gpu_memory.clone();
                self.perf.record_apps(t, memory, &snapshot.processes);
                self.model.apply(snapshot);
                self.announce_network_failure();
                if let Some(error) = self.sample_error.take()
                    && self.event.as_ref().is_some_and(|(text, _)| *text == error)
                {
                    self.event = None;
                }
            }
            Err(message) => {
                let message = SharedString::from(message);
                self.sample_error = Some(message.clone());
                self.event = Some((message, Tone::Dim));
            }
        }
        cx.notify();
    }

    pub fn click_sort(&mut self, column: Column, cx: &mut Context<Self>) {
        let sort = self.model.sort;
        let next = if sort.column == column {
            Sort {
                column,
                descending: !sort.descending,
            }
        } else {
            Sort::by(column)
        };
        self.set_sort(next, cx);
    }

    pub fn save(&mut self) {
        if self.restarting {
            self.settings_pending = true;
            return;
        }
        match self.settings.save() {
            Ok(()) => {
                if matches!(self.event, Some((_, Tone::Danger))) {
                    self.event = None;
                }
            }
            Err(reason) => {
                self.event = Some((
                    format!("Settings could not be saved: {reason}.").into(),
                    Tone::Danger,
                ));
            }
        }
    }

    pub fn on_toggle_pause(
        &mut self,
        _: &TogglePause,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.focus.is_focused(window) {
            return;
        }
        let next = if self.settings.speed == Speed::Paused {
            self.resume_speed
        } else {
            Speed::Paused
        };
        self.set_speed(next, cx);
    }

    pub fn on_refresh(&mut self, _: &Refresh, window: &mut Window, _: &mut Context<Self>) {
        if self.focus.is_focused(window) {
            self.sampler.sample_now();
        }
    }
}
