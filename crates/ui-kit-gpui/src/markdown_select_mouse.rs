use std::rc::Rc;

use gpui::{
    AnyElement, Context, CursorStyle, DispatchPhase, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, Render, Role, SharedString, Window, canvas, div, point,
    prelude::*, px,
};

use crate::diff_view::mono_family;
use crate::markdown_select::{
    Body, MARKDOWN_TEXT_CONTEXT, MarkdownText, MarkdownTextEvent, Selection,
};
use crate::markdown_select_frame::{Frame, Selecting};
use crate::markdown_view::{flow, open_link, page, page_frame};
use crate::text_field_word::word_at;
use crate::theme::{palette, text};

pub const DRAG_START: f64 = 3.0;

pub(crate) struct Press {
    pub(crate) at: usize,
    position: Point<Pixels>,
    link: Option<SharedString>,
    moved: bool,
    fixed: bool,
}

impl MarkdownText {
    fn down(&mut self, e: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(frame) = self.shown.upgrade() else {
            return;
        };
        let Some(hit) = frame.hit(e.position) else {
            return;
        };
        self.own_window(window, cx);
        let kept = self
            .selection
            .filter(|_| e.modifiers.shift && e.click_count == 1);
        if kept.is_none() {
            self.clear_selection(cx);
        }
        self.selection = match e.click_count {
            2 => {
                let run = self.flat.text.get(hit.run.clone()).unwrap_or_default();
                let word = word_at(run, hit.under - hit.run.start);
                Some(Selection {
                    anchor: hit.run.start + word.start,
                    head: hit.run.start + word.end,
                })
            }
            n if n >= 3 => Some(Selection {
                anchor: hit.run.start,
                head: hit.run.end,
            }),
            _ => kept.map(|s| Selection {
                head: hit.caret,
                ..s
            }),
        };
        self.press = Some(Press {
            at: kept.map_or(hit.caret, |s| s.anchor),
            position: e.position,
            link: frame.link_at(e.position),
            moved: kept.is_some(),
            fixed: e.click_count > 1,
        });
        if self.selection.is_some() {
            cx.defer_in(window, Self::take_focus);
            cx.notify();
        }
    }

    fn moved(
        &mut self,
        e: &MouseMoveEvent,
        frame: &Rc<Frame>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(press) = &mut self.press else {
            return;
        };
        if !e.dragging() {
            self.settle(e.position, cx);
            return;
        }
        if press.fixed || !press.moved && (e.position - press.position).magnitude() <= DRAG_START {
            return;
        }
        press.moved = true;
        let anchor = press.at;
        if !self.shows(frame) {
            return;
        }
        let Some(hit) = frame.hit(self.scroll_towards(e.position, cx)) else {
            return;
        };
        let selection = Some(Selection {
            anchor,
            head: hit.caret,
        });
        if self.selection != selection {
            self.selection = selection;
            cx.notify();
        }
        self.take_focus(window, cx);
    }

    fn scroll_towards(&self, position: Point<Pixels>, cx: &mut Context<Self>) -> Point<Pixels> {
        let Some(scroll) = &self.scroll else {
            return position;
        };
        let bounds = scroll.bounds();
        let y = position
            .y
            .clamp(bounds.top(), (bounds.bottom() - px(1.0)).max(bounds.top()));
        let over = position.y - y;
        if over != px(0.0) {
            let offset = scroll.offset();
            let end = -scroll.max_offset().y;
            scroll.set_offset(point(offset.x, (offset.y - over).max(end).min(px(0.0))));
            cx.notify();
        }
        point(position.x, y)
    }

    fn up(&mut self, e: &MouseUpEvent, frame: &Rc<Frame>, cx: &mut Context<Self>) {
        let pressed = self
            .press
            .as_ref()
            .filter(|press| !press.moved && !press.fixed)
            .and_then(|press| press.link.clone());
        self.settle(e.position, cx);
        if let Some(url) = pressed
            && frame.link_at(e.position).as_ref() == Some(&url)
        {
            open_link(&url, cx);
        }
    }

    fn settle(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        if self.press.take().is_none() {
            return;
        }
        if self.selected().is_some() {
            self.released = Some(at);
            cx.emit(MarkdownTextEvent::Selected);
            cx.notify();
        } else {
            self.clear_selection(cx);
        }
    }

    fn tracker(&self, frame: Rc<Frame>, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.weak_entity();
        let dragging = self.press.as_ref().is_some_and(|press| press.moved);
        canvas(
            |_, _, _| (),
            move |_, (), window, cx| {
                view.update(cx, |this, _| this.shown = Rc::downgrade(&frame))
                    .ok();
                if dragging {
                    window.set_window_cursor_style(CursorStyle::IBeam);
                }
                let (moved, drawn) = (view.clone(), frame.clone());
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture {
                        moved
                            .update(cx, |this, cx| this.moved(e, &drawn, window, cx))
                            .ok();
                    }
                });
                window.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture && e.button == MouseButton::Left {
                        view.update(cx, |this, cx| this.up(e, &frame, cx)).ok();
                    }
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_0()
        .into_any_element()
    }
}

impl Render for MarkdownText {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = Rc::new(Frame::default());
        let codes = self.code_spans(cx);
        let mut select = Selecting::new(
            &self.flat,
            codes,
            self.selected(),
            frame.clone(),
            self.copying(cx),
        );
        select.dim(self.dimmed.clone());
        let content = match &self.body {
            Body::Blocks(blocks) if self.scroll.is_some() => page(blocks, Some(select), cx),
            Body::Blocks(blocks) => flow(blocks, Some(select), cx),
            Body::Plain => div()
                .w_full()
                .when(!self.inherits_text, |d| {
                    d.font_family(mono_family(cx))
                        .text_size(px(text::MONOSPACE))
                        .line_height(px(text::LINE_BODY))
                        .text_color(palette().text)
                })
                .children(select.plain(self.flat.text.clone())),
        };
        let root = div().id("markdown-text");
        let root = match &self.scroll {
            Some(scroll) => page_frame(root).track_scroll(scroll),
            None => root.w_full(),
        };
        root.role(Role::Document)
            .aria_label(self.label.clone())
            .aria_value(self.flat.text.clone())
            .key_context(MARKDOWN_TEXT_CONTEXT)
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::clear))
            .on_key_down(cx.listener(Self::key_down))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::down))
            .child(self.tracker(frame, cx))
            .child(self.focus_node())
            .child(content)
    }
}
