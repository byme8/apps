use std::ops::Range;

use gpui::{
    AnyElement, ClipboardItem, Context, Div, MouseButton, Stateful, Task, WeakEntity, div,
    prelude::*, px,
};

use crate::copy_button::{COPIED_FOR, copy_button};
use crate::markdown_select::MarkdownText;
use crate::theme::{palette, radius};

pub const COPY_INSET: f32 = 8.0;

const BLOCK: &str = "markdown-code-block";

pub(crate) struct Copied {
    from: usize,
    _forget: Task<()>,
}

#[derive(Clone)]
pub(crate) struct Copying {
    text: WeakEntity<MarkdownText>,
    copied: Option<usize>,
}

impl Copying {
    pub(crate) fn frame(&self, block: AnyElement, run: Range<usize>) -> AnyElement {
        let is_copied = self.copied == Some(run.start);
        let text = self.text.clone();
        let button = copy_button(("copy-code", run.start), "Copy the code", is_copied).on_click(
            move |_, _, cx| {
                text.update(cx, |text, cx| text.copy_code(run.clone(), cx))
                    .ok();
            },
        );
        let place = over_text(button)
            .absolute()
            .top(px(COPY_INSET))
            .right(px(COPY_INSET))
            .rounded(px(radius::BUTTON))
            .bg(palette().panel)
            .opacity(if is_copied { 1.0 } else { 0.0 })
            .group_hover(BLOCK, |s| s.opacity(1.0));
        div()
            .relative()
            .w_full()
            .group(BLOCK)
            .child(block)
            .child(place)
            .into_any_element()
    }
}

impl MarkdownText {
    pub(crate) fn copying(&self, cx: &Context<Self>) -> Copying {
        Copying {
            text: cx.weak_entity(),
            copied: self.copied.as_ref().map(|copied| copied.from),
        }
    }

    fn copy_code(&mut self, run: Range<usize>, cx: &mut Context<Self>) {
        let Some(code) = self.flat.text.get(run.clone()) else {
            return;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(code.to_owned()));
        let forget = cx.spawn(async move |text, cx| {
            cx.background_executor().timer(COPIED_FOR).await;
            let _ = text.update(cx, |text, cx| {
                text.copied = None;
                cx.notify();
            });
        });
        self.copied = Some(Copied {
            from: run.start,
            _forget: forget,
        });
        cx.notify();
    }
}

fn over_text(button: Stateful<Div>) -> Div {
    div()
        .cursor_default()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(button)
}
