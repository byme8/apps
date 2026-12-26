use gpui::{Context, Div, div, prelude::*, px};
use ui_kit_gpui::theme::{palette, radius, space, stroke, text};
use ui_kit_gpui::{glyph, icons};

use crate::thread::Thread;
use crate::thread::requests::Asks;
use crate::thread::sub_agents::run::Run;
use crate::ui::pane::Pane;
use crate::ui::pressable::pressable;

const NEEDS_PERMISSION: &str = "Waiting for your permission. Answer it in the thread.";
const HAS_QUESTION: &str = "It has a question for you. Answer it in the thread.";
const THREAD_WAITS: &str = "The thread is waiting for you.";
const TAKES_NONE: &str = "A sub-agent takes no messages. Write to the thread instead.";

fn asking(thread: &Thread, run: &Run) -> Option<(Asks, &'static str)> {
    let own = thread.request_in(run).map(|asks| {
        let said = if asks.is_permission {
            NEEDS_PERMISSION
        } else {
            HAS_QUESTION
        };
        (asks, said)
    });
    own.or_else(|| Some((thread.any_request()?, THREAD_WAITS)))
}

fn told(thread: &Thread, run: &Run) -> String {
    if run.about.is_working() || !run.has_only_task() {
        return TAKES_NONE.to_string();
    }
    let task = run.entries().first();
    let agent = task.map_or(thread.agent(), |task| thread.names().of(&task.harness));
    format!("{agent} did not report what this one did.")
}

pub(super) fn render(thread: &Thread, run: &Run, cx: &mut Context<Pane>) -> Div {
    let p = palette();
    let foot = div()
        .flex()
        .flex_none()
        .w_full()
        .py(px(space::INSET_PAD_Y))
        .px(px(space::GUTTER))
        .border_t_1()
        .border_color(p.line)
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .text_color(p.text_dim);
    let Some((asks, said)) = asking(thread, run) else {
        return foot.child(div().min_w_0().truncate().child(told(thread, run)));
    };
    let (mark, color) = if asks.is_permission {
        (glyph::SHIELD, p.modified)
    } else {
        (glyph::QUESTION, p.asking)
    };
    let link = div()
        .id("sub-agent-waiting")
        .flex()
        .min_w_0()
        .items_center()
        .gap(px(space::ITEM_Y))
        .m(px(-stroke::HAIRLINE))
        .rounded(px(radius::MARK))
        .text_color(color)
        .hover(move |s| s.bg(p.control_hover))
        .child(icons::glyph(mark, text::BODY, color, cx))
        .child(div().min_w_0().truncate().child(said));
    let link = pressable(link, said).on_click(cx.listener(move |pane, _, window, cx| {
        pane.back_to_thread(Some(asks.request), window, cx);
    }));
    foot.child(link)
}
