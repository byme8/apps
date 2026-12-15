use gpui::{
    AnyElement, ClickEvent, Context, IntoElement, Role, SharedString, Window, div, prelude::*, px,
};
use ui_kit_gpui::glyph;
use ui_kit_gpui::icons;
use ui_kit_gpui::theme::{palette, text};
use ui_kit_gpui::widgets::{ICON_BUTTON_WIDTH, icon_button, labelled, quiet_glyph_button, tip};

use crate::elevation::{self, Launch};
use crate::sample::Network;
use crate::shell::{Shell, Tone};
use crate::tree::Column;

const RESTART_LABEL: &str = "Restart as administrator";
const RESTART_TIP: &str = "Restart as administrator to see per-process network";
const ADMIN_LABEL: &str = "Administrator";
const DECLINED: &str = "Still running without administrator rights.";
const GPU_MISSING: &str = "GPU counters are not available on this machine.";
pub const GPU_MEMORY_MISSING: &str =
    "GPU process memory statistics are not available on this machine.";
const NETWORK_NEEDS_ADMIN: &str =
    "Per-process network needs administrator rights. Use Restart as administrator.";

impl Shell {
    pub fn elevation_widget(&self, compact: bool, cx: &mut Context<Self>) -> AnyElement {
        let dim = palette().text_dim;
        if self.elevated && compact {
            return div()
                .id("administrator")
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(ICON_BUTTON_WIDTH))
                .role(Role::Image)
                .aria_label(ADMIN_LABEL)
                .occlude()
                .hoverable_tooltip(tip(ADMIN_LABEL))
                .child(icons::glyph(glyph::SHIELD, text::ICON, dim, cx))
                .into_any_element();
        }
        if self.elevated {
            return div()
                .flex_none()
                .text_size(px(text::SMALL))
                .text_color(dim)
                .child(ADMIN_LABEL)
                .into_any_element();
        }
        let enabled = !self.restarting;
        let shield = if compact {
            icon_button("restart-admin", glyph::SHIELD, None, enabled)
        } else {
            quiet_glyph_button("restart-admin", glyph::SHIELD, RESTART_LABEL, enabled)
        };
        labelled(shield, RESTART_LABEL)
            .occlude()
            .hoverable_tooltip(tip(RESTART_TIP))
            .when(enabled, |b| {
                b.on_click(cx.listener(|shell, _: &ClickEvent, window, cx| {
                    shell.restart_as_admin(window, cx)
                }))
            })
            .into_any_element()
    }

    pub fn unavailable(&self, column: Column) -> Option<SharedString> {
        let sampled = !self.model.tree.nodes.is_empty();
        match column {
            Column::Gpu if sampled && self.model.totals.gpu.is_none() => Some(GPU_MISSING.into()),
            Column::GpuMemory if sampled && self.model.totals.gpu_memory.is_none() => {
                Some(GPU_MEMORY_MISSING.into())
            }
            Column::GpuMemory if sampled => self.gpu_unreadable_note().map(Into::into),
            Column::Network if !self.elevated => Some(NETWORK_NEEDS_ADMIN.into()),
            Column::Network => trace_failed(&self.model.totals.network_state).map(Into::into),
            _ => None,
        }
    }

    pub fn gpu_unreadable_note(&self) -> Option<String> {
        self.unreadable_note(self.model.totals.gpu_unreadable)
    }

    pub fn unreadable_note(&self, n: usize) -> Option<String> {
        let hint = if self.elevated {
            ""
        } else {
            " Restart as administrator to read more."
        };
        let noun = if n == 1 { "process" } else { "processes" };
        (n > 0).then(|| format!("{n} {noun} not readable.{hint}"))
    }

    pub fn announce_network_failure(&mut self) {
        if self.network_failure_shown {
            return;
        }
        if let Some(text) = trace_failed(&self.model.totals.network_state) {
            self.network_failure_shown = true;
            self.event = Some((text.into(), Tone::Danger));
        }
    }

    fn restart_as_admin(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.restarting {
            return;
        }
        if let Err(reason) = self.settings.save() {
            self.event = Some((
                format!(
                    "Could not restart as administrator: settings could not be saved: {reason}."
                )
                .into(),
                Tone::Danger,
            ));
            cx.notify();
            return;
        }
        self.restarting = true;
        let owner = elevation::owner(window);
        let (done, outcome) = flume::bounded(1);
        let effects = self.effects.clone();
        let spawned = std::thread::Builder::new()
            .name("restart-elevated".into())
            .spawn(move || {
                let _ = done.send(effects.restart_elevated(owner));
            });
        if let Err(e) = spawned {
            self.finish_restart(Err(e.to_string()), cx);
            return;
        }
        cx.spawn(async move |this, cx| {
            let result = outcome
                .recv_async()
                .await
                .unwrap_or_else(|_| Err("the launch thread ended unexpectedly".into()));
            let _ = this.update(cx, |shell, cx| shell.finish_restart(result, cx));
        })
        .detach();
        cx.notify();
    }

    fn finish_restart(&mut self, result: Result<Launch, String>, cx: &mut Context<Self>) {
        if let Ok(Launch::Started) = result {
            cx.quit();
            return;
        }
        self.restarting = false;
        let unsaved = self.write_pending_settings();
        self.event = Some(match result {
            Ok(_) => (format!("{DECLINED}{unsaved}").into(), Tone::Text),
            Err(reason) => (
                format!("Could not restart as administrator: {reason}.{unsaved}").into(),
                Tone::Danger,
            ),
        });
        cx.notify();
    }

    fn write_pending_settings(&mut self) -> String {
        if !std::mem::take(&mut self.settings_pending) {
            return String::new();
        }
        match self.settings.save() {
            Ok(()) => String::new(),
            Err(reason) => format!(" Settings could not be saved: {reason}."),
        }
    }
}

fn trace_failed(state: &Network) -> Option<String> {
    match state {
        Network::Failed(reason) => Some(format!("The network trace could not start: {reason}.")),
        Network::Stopped(reason) => Some(format!("The network trace stopped: {reason}.")),
        _ => None,
    }
}
