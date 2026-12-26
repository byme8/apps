use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, ExternalPaths, MouseMoveEvent, Pixels, PlatformInput, Window, canvas,
    div, linear_color_stop, linear_gradient, prelude::*, px,
};
use ui_kit_gpui::theme::{self, palette, space, text};

use super::composer::Parts;
use super::copy::Copy;
use super::sub_agent::source::Source;
use super::{Pane, draft, empty, problem};
use crate::thread::state::State;
use crate::ui::requests::Message;

pub const FADE: f32 = 24.0;

const DOWNWARD: f32 = 180.0;
const PLAYED_BY_HAND: &str = "Send a message, or play a scenario from the Agent console.";

impl Pane {
    pub fn layers(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.sub_agent.is_some() {
            return Vec::new();
        }
        let options = self.options_layer(window, cx);
        let cite = self.cite_layers(window, cx);
        options.into_iter().chain(cite).collect()
    }

    fn problem(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if let Copy::Unreadable(error) = &self.copy.state {
            return Some(problem::unreadable(error, cx));
        }
        let State::Failed(problem) = self.thread.state() else {
            return None;
        };
        let agent = self.thread.agent();
        Some(problem::render(problem, agent, self.harness.as_ref(), cx))
    }

    fn without_messages(&self) -> AnyElement {
        let p = palette();
        let has_failed = matches!(self.thread.state(), State::Failed(_));
        let area = div()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center()
            .px(px(space::GUTTER))
            .text_size(px(text::READING))
            .line_height(px(text::LINE_READING))
            .text_color(p.text_dim);
        let about = self.has_console.then_some(PLAYED_BY_HAND);
        let is_empty = self.copy.is_shown() && !has_failed;
        area.when(is_empty, |area| area.child(empty::fitting(about)))
            .into_any_element()
    }

    fn sync_requests(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let composer = &self.composer;
        let typed = composer.field().read(cx);
        let is_typed = typed.is_focused(window) && !typed.text().trim().is_empty();
        let message = Message {
            field: composer.focus_handle(cx),
            is_being_typed: is_typed || self.cite.is_commented(window, cx),
            citations: composer.draft.citations().len(),
        };
        self.requests.sync(&self.thread, &message, window, cx);
    }
}

// TODO: delete when gpui counts a file drag as mouse input; until then a drop right after typing is ignored without this.
fn hover_after_typing(moved: &MouseMoveEvent, window: &Window, cx: &mut App) {
    if window.last_input_was_keyboard() {
        let moved = moved.clone();
        window.defer(cx, |window, cx| {
            window.dispatch_event(PlatformInput::MouseMove(moved), cx);
        });
    }
}

impl Render for Pane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(view) = self.sub_agent_view(window, cx) {
            return view;
        }
        self.conversation.sync(&Source::of_thread(&self.thread), cx);
        self.composer.refresh(&self.thread);
        self.read_images(cx);
        self.sync_requests(window, cx);
        let problem = self.problem(cx);
        let root = div()
            .group("pane")
            .relative()
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .child(self.requests.measure())
            .on_key_down(cx.listener(Self::digit_pressed))
            .on_drag_move::<ExternalPaths>(|dragged, window, cx| {
                hover_after_typing(&dragged.event, window, cx);
            })
            .on_drop(cx.listener(|pane, dropped: &ExternalPaths, window, cx| {
                pane.drop_files(dropped, window, cx);
                pane.requests.set_aside();
            }));
        let is_empty = self.conversation.is_empty();
        let is_hero = self.shows_hero();
        let (root, problem) = if is_hero {
            let about = self.has_console.then_some(PLAYED_BY_HAND);
            (root.child(self.hero(about, window, cx)), None)
        } else if is_empty {
            let problem = problem.map(|problem| {
                div()
                    .w_full()
                    .flex_none()
                    .pt(px(space::GUTTER))
                    .child(problem)
            });
            let root = root.children(problem).child(self.without_messages());
            (root, None)
        } else {
            (root.child(self.conversation.render(cx)), problem)
        };
        let is_short = self.requests.is_short();
        let options = match self.copy.state {
            Copy::Reading => None,
            _ => self.options.render(&self.thread, cx),
        };
        let parts = Parts {
            citations: self.citations(self.conversation.height(), window, cx),
            options,
            request: self.requests.render(&self.thread, window, cx),
            is_short,
            can_send: self.takes_message(),
            refusal: self.refusal_of_box(),
        };
        let composer = self.composer.render(&self.thread, parts, window, cx);
        let root = if is_empty {
            let below = is_hero.then(|| draft::below(window)).flatten();
            root.child(composer).children(below)
        } else {
            root.child(floating(problem, composer, self.conversation.covered()))
        };
        root.into_any_element()
    }
}

fn measure(height: Rc<Cell<Pixels>>) -> impl IntoElement {
    canvas(
        move |bounds, window, _| {
            if height.replace(bounds.size.height) != bounds.size.height {
                window.request_animation_frame();
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

fn fade() -> impl IntoElement {
    let canvas = palette().canvas;
    div().w_full().h(px(FADE)).flex_none().bg(linear_gradient(
        DOWNWARD,
        linear_color_stop(theme::tint(canvas, 0.0), 0.0),
        linear_color_stop(canvas, 1.0),
    ))
}

fn floating(
    problem: Option<AnyElement>,
    composer: AnyElement,
    covered: Rc<Cell<Pixels>>,
) -> AnyElement {
    let solid = div()
        .relative()
        .w_full()
        .flex()
        .flex_col()
        .flex_initial()
        .min_h_0()
        .bg(palette().canvas)
        .block_mouse_except_scroll()
        .children(problem)
        .child(composer)
        .child(measure(covered));
    div()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .justify_end()
        .child(fade())
        .child(solid)
        .into_any_element()
}
