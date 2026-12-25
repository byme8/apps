use std::cell::Cell;
use std::rc::Rc;

use gpui::{AnyElement, Bounds, Context, Pixels, SharedString, canvas, div, prelude::*, px};
use ui_kit_gpui::select::quiet_summary;
use ui_kit_gpui::theme::{palette, text};
use ui_kit_gpui::widgets::tip_above;

use super::Pane;
use super::model_picker::ModelPicker;
use super::model_picker::agents::Other;
use super::model_picker::offer::{EFFORT, MODEL};
use crate::server::event::ConfigOption;
use crate::thread::Thread;
use crate::thread::opening::offer::Offer;
use crate::thread::options::DEFAULT;

const SELECT_MAX_WIDTH: f32 = 260.0;
const SUMMARY_IDS: [&str; 2] = [MODEL, EFFORT];
const NOTHING_SUMMARISED: &str = "Options";

#[derive(Default)]
pub struct OptionsBar {
    pub anchor: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub picker: Option<ModelPicker>,
    pub kept: Option<Offer>,
    pub others: Vec<Other>,
}

impl OptionsBar {
    pub fn render(&self, thread: &Thread, cx: &mut Context<Pane>) -> Option<AnyElement> {
        let options = thread.options().list();
        let is_connected = thread.connected();
        let agent = (!self.others.is_empty()).then(|| thread.agent());
        let enabled = !options.is_empty() || agent.is_some();
        if !enabled && is_connected {
            return None;
        }
        let anchor = self.anchor.clone();
        let bounds = canvas(
            move |bounds, window, _| {
                if anchor.replace(Some(bounds)) != Some(bounds) {
                    window.request_animation_frame();
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0();
        let p = palette();
        let is_open = self.picker.is_some();
        let (model, effort) = summary(options);
        let select = quiet_summary("options", model, effort, enabled)
            .text_size(px(text::READING))
            .max_w(px(SELECT_MAX_WIDTH))
            .when(is_open, |select| {
                select.bg(p.control_active).text_color(p.text_strong)
            })
            .child(bounds)
            .when(enabled && !is_open, |select| {
                tip_above(select, overview(agent, options))
            })
            .when(enabled, |select| {
                select.on_click(cx.listener(|pane, _, window, cx| pane.open_options(window, cx)))
            });
        Some(div().flex().justify_end().child(select).into_any_element())
    }
}

fn summary(options: &[ConfigOption]) -> (String, Option<SharedString>) {
    if options.is_empty() {
        return (DEFAULT.to_string(), None);
    }
    let shown = SUMMARY_IDS
        .iter()
        .filter_map(|id| options.iter().find(|option| option.id == *id));
    let shown: Vec<&ConfigOption> = shown.collect();
    let Some((first, rest)) = shown.split_first() else {
        return (NOTHING_SUMMARISED.to_string(), None);
    };
    let picked = rest.iter().filter(|option| option.value.is_some());
    let picked: Vec<&str> = picked.map(|option| option.current_name()).collect();
    (
        first.current_name().to_string(),
        (!picked.is_empty()).then(|| picked.join(" ").into()),
    )
}

fn overview(agent: Option<&str>, options: &[ConfigOption]) -> String {
    let options = options
        .iter()
        .map(|option| format!("{}: {}", option.name, option.current_name()));
    let agent = agent.map(str::to_string);
    let lines: Vec<String> = agent.into_iter().chain(options).collect();
    lines.join("\n")
}
