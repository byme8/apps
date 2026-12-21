use std::time::Instant;

use gpui::{
    AnyElement, Bounds, ClickEvent, Context, Entity, Focusable, Pixels, Role, Subscription, Window,
    div, prelude::*, px,
};
use ui_kit_gpui::dialog::{fade_in, popover_layer, popover_panel};
use ui_kit_gpui::dialog_focus::{DialogCancel, DialogFocus};
use ui_kit_gpui::elevation;
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};
use ui_kit_gpui::theme::{palette, radius, space, stroke, text};
use ui_kit_gpui::widgets::{labelled, quiet_button};

use super::target::Target;
use crate::thread::citation::Citation;
use crate::ui::shell::Shell;

const MIN_LINES: usize = 2;
const MAX_LINES: usize = 6;

pub struct Field {
    citation: Citation,
    target: Target,
    near: Option<Bounds<Pixels>>,
    comment: Entity<TextField>,
    focus: DialogFocus,
    opened: Instant,
    _events: Subscription,
}

impl Shell {
    pub fn open_cite(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let target = self.cite.target.clone();
        let Some(target) = target.filter(|_| self.cite.field.is_none()) else {
            return;
        };
        let Some(citation) = target.citation(cx) else {
            return;
        };
        target.reveal(cx);
        let near = target.bounds(cx);
        let comment = cx.new(|cx| {
            TextField::new(cx)
                .multiline(MIN_LINES, MAX_LINES)
                .submit_on_enter()
                .bare()
                .with_label("Comment")
                .with_placeholder("Add a comment")
        });
        let events = cx.subscribe_in(
            &comment,
            window,
            |shell, _, event, window, cx| match event {
                TextFieldEvent::Submit => shell.add_citation(window, cx),
                TextFieldEvent::Cancel => shell.close_cite(window, cx),
                TextFieldEvent::Changed => {}
            },
        );
        let mut focus = DialogFocus::new(cx);
        focus.open(Some(&comment.focus_handle(cx)), window, cx);
        self.cite.field = Some(Field {
            citation,
            target,
            near,
            comment,
            focus,
            opened: Instant::now(),
            _events: events,
        });
        cx.notify();
    }

    fn close_cite(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(mut field) = self.cite.field.take() {
            if !field.focus.close(window, cx) {
                self.focus_message(window, cx);
            }
            cx.notify();
        }
    }

    fn add_citation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(field) = self.cite.field.take() else {
            return;
        };
        let comment = field.comment.read(cx).text().trim().to_string();
        self.thread.draft.add(Citation {
            comment,
            ..field.citation
        });
        self.cite.list.show_end();
        field.target.clear(cx);
        self.focus_message(window, cx);
        cx.notify();
    }

    pub(super) fn cite_field(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let p = palette();
        let field = self.cite.field.as_ref()?;
        let since = field.opened.elapsed().as_secs_f64();
        let alpha = fade_in(&mut Some(0.0), true, since, window);
        let typing = field.comment.read(cx).is_focused(window);
        let comment = div()
            .flex_none()
            .rounded(px(radius::ROW))
            .border(px(stroke::HAIRLINE))
            .border_color(p.control_line)
            .when(typing, |d| d.shadow(elevation::focus_glow()))
            .bg(p.canvas)
            .px(px(space::ITEM_X - stroke::HAIRLINE))
            .py(px(space::ITEM_Y - stroke::HAIRLINE))
            .child(field.comment.clone());
        let hint = div()
            .flex_1()
            .min_w_0()
            .pl(px(space::ITEM_X))
            .text_size(px(text::SMALL))
            .line_height(px(text::LINE_SMALL))
            .text_color(p.text_dim)
            .child("Enter adds it, Shift+Enter starts a new line");
        let add = labelled(
            quiet_button("cite-add", "Add citation", true),
            "Add citation",
        )
        .on_click(cx.listener(|shell, _, window, cx| shell.add_citation(window, cx)));
        let footer = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(space::ITEM_X))
            .child(hint)
            .child(add);
        let panel = popover_panel()
            .gap(px(space::ITEM_Y))
            .id("cite-field")
            .role(Role::Dialog)
            .aria_label("Cite")
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(comment)
            .child(footer);
        let layer = popover_layer("cite-layer", field.near, alpha, panel, window, cx).on_click(
            cx.listener(|shell, _: &ClickEvent, window, cx| shell.close_cite(window, cx)),
        );
        let cancel =
            cx.listener(|shell, _: &DialogCancel, window, cx| shell.close_cite(window, cx));
        Some(field.focus.scope(layer, cancel).into_any_element())
    }
}
