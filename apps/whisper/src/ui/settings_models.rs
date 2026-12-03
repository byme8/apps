use gpui::{App, ClickEvent, Context, Div, SharedString, Window, div, prelude::*, px};
use ui_kit_gpui::theme::{STRONG, palette, space};
use ui_kit_gpui::widgets::{button, meter, quiet_button};

use crate::model::UiCommand;
use crate::transcription::{DownloadProgress, MODELS, ModelInfo};
use crate::ui::settings_window::{SettingsWindow, card, dim, row, section, small_dim};

const PROGRESS_WIDTH: f32 = 160.0;
const STATUS_WIDTH: f32 = 120.0;

pub fn size_label(bytes: u64) -> String {
    const GB: f64 = 1_000_000_000.0;
    const MB: f64 = 1_000_000.0;
    let bytes = bytes as f64;
    if bytes >= GB {
        format!("{:.1} GB", bytes / GB)
    } else {
        format!("{:.0} MB", bytes / MB)
    }
}

fn progress_label(progress: &DownloadProgress) -> String {
    match (progress.fraction(), progress.total) {
        (Some(fraction), Some(total)) => {
            format!("{:.0}% of {}", fraction * 100.0, size_label(total))
        }
        _ => format!("{} so far", size_label(progress.received)),
    }
}

fn emitting(
    cx: &Context<SettingsWindow>,
    command: UiCommand,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |this: &mut SettingsWindow, _: &ClickEvent, _, cx| {
        this.emit(command.clone(), cx)
    })
}

impl SettingsWindow {
    pub fn model_section(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> Div {
        let model = self.model.read(cx);
        let backend = match model.backend {
            Some(backend) => format!("Running on {}", backend.label()),
            None => "No model loaded".to_owned(),
        };
        let active = model.settings.model_id.clone();
        let installed = model.installed_models.clone();
        let downloads = model.downloads.clone();
        let mut list = card();
        if MODELS.is_empty() {
            list = list.child(
                row(true)
                    .py(px(12.0))
                    .child(dim("No models in the catalog.")),
            );
        }
        for (index, info) in MODELS.iter().enumerate() {
            let is_installed = installed.iter().any(|id| id == info.id);
            let is_active = active.as_deref() == Some(info.id);
            let progress = downloads.get(info.id);
            list = list.child(self.model_row(index, info, is_installed, is_active, progress, cx));
        }
        section("Model", Some(small_dim(backend))).child(list)
    }

    fn model_row(
        &self,
        index: usize,
        info: &'static ModelInfo,
        is_installed: bool,
        is_active: bool,
        progress: Option<&DownloadProgress>,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = palette();
        let on = |command: fn(String) -> UiCommand| emitting(cx, command(info.id.to_owned()));
        let name = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .py(px(8.0))
            .child(
                div()
                    .font_weight(STRONG)
                    .text_color(p.text_strong)
                    .truncate()
                    .child(info.display_name),
            )
            .child(
                small_dim(format!("{}, {}", info.role, size_label(info.approx_bytes))).truncate(),
            );
        let actions = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(space::ITEM_X));
        let actions = match (progress, is_installed) {
            (Some(progress), _) => actions
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .w(px(PROGRESS_WIDTH))
                        .child(small_dim(SharedString::from(progress_label(progress))))
                        .child(meter(progress.fraction().unwrap_or(0.0), p.accent)),
                )
                .child(
                    quiet_button(("model-cancel", index), "Cancel", true)
                        .on_click(on(UiCommand::CancelDownload)),
                ),
            (None, true) => {
                let state = if is_active {
                    div()
                        .w(px(STATUS_WIDTH))
                        .text_color(p.success)
                        .child("In use")
                } else {
                    div().w(px(STATUS_WIDTH)).child(
                        button(("model-use", index), "Use", true)
                            .on_click(on(UiCommand::ActivateModel)),
                    )
                };
                actions.child(state).child(
                    quiet_button(("model-delete", index), "Delete", !is_active)
                        .on_click(on(UiCommand::DeleteModel)),
                )
            }
            (None, false) => actions.child(
                button(("model-download", index), "Download", true)
                    .on_click(on(UiCommand::DownloadModel)),
            ),
        };
        row(index == 0).child(name).child(actions)
    }
}
