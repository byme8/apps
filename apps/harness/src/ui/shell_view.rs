use gpui::{Context, Window, div, prelude::*, px};
use ui_kit_gpui::chrome;
use ui_kit_gpui::focus::{TAB_ORDER_CONTEXT, focus_home, tab_order};
use ui_kit_gpui::inspect;
use ui_kit_gpui::theme::{self, palette, space, text};

use super::cite::OpenCite;
use super::problem;
use super::settings::{self, OpenSettings};
use super::shell::Shell;
use crate::thread::state::State;

const PLAYED_BY_HAND: &str = "Send a message, or play a scenario from the Agent console.";

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        inspect::begin_frame(false, cx);
        self.conversation.sync(&self.thread, cx);
        let p = palette();
        let folder = self.folder.display().to_string();
        let trail = chrome::breadcrumb(&["Harness", &folder]);
        let title = chrome::title_content()
            .child(div().flex_1().min_w_0().overflow_hidden().child(trail))
            .child(settings::gear(cx.entity()));
        let agent = self.agent();
        let problem = match self.thread.state() {
            State::Failed(problem) => {
                Some(problem::render(problem, &agent, self.harness.as_ref(), cx))
            }
            State::Starting | State::Idle | State::Working | State::Waiting => None,
        };
        let empty = self.conversation.is_empty();
        let conversation = if empty {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .p(px(space::DIALOG_PAD))
                .text_color(p.text_dim)
                .when(self.has_console && problem.is_none(), |area| {
                    area.child(PLAYED_BY_HAND)
                })
                .into_any_element()
        } else {
            self.conversation.render(cx)
        };
        let offered = self.thread.options().list();
        let options = self.options.render(offered, self.thread.connected(), cx);
        let citations = self.citations(self.conversation.height(), window, cx);
        let composer = self
            .composer
            .render(&self.thread, &agent, citations, options, cx);
        let shell = cx.entity();
        let root = div()
            .id("shell")
            .key_context(TAB_ORDER_CONTEXT)
            .on_action(move |_: &OpenSettings, _, cx| settings::open(&shell, cx))
            .on_action(cx.listener(|shell, _: &OpenCite, window, cx| shell.open_cite(window, cx)))
            .on_action(cx.listener(Self::copy_selected))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(p.canvas)
            .font_family(theme::fonts(cx).body.clone())
            .text_size(px(text::BODY))
            .line_height(px(text::LINE_BODY))
            .text_color(p.text)
            .child(chrome::title_bar(title, &self.title, window));
        let root = if empty {
            root.children(problem).child(conversation)
        } else {
            root.child(conversation).children(problem)
        };
        focus_home(tab_order(root), &self.composer.focus_handle(cx))
            .child(composer)
            .children(self.options.menu())
            .children(self.cite_layers(window, cx))
            .child(chrome::window_edges(window))
    }
}
