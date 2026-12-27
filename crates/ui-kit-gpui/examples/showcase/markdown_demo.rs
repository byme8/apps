use gpui::{AnyElement, Context, Window, prelude::*};

use crate::Showcase;
use crate::page::page;

#[cfg(feature = "markdown")]
pub use live::{Demo, page_view};

#[cfg(not(feature = "markdown"))]
#[derive(Default)]
pub struct Demo {}

#[cfg(not(feature = "markdown"))]
pub fn page_view(_: &mut Showcase, _: &mut Window, _: &mut Context<Showcase>) -> AnyElement {
    page(
        "Markdown text",
        "Run the showcase with --features markdown to see this page.",
    )
    .into_any_element()
}

#[cfg(feature = "markdown")]
mod live {
    use std::time::Duration;

    use gpui::{Entity, Task, div, px};
    use ui_kit_gpui::markdown::parse;
    use ui_kit_gpui::markdown_select::MarkdownText;
    use ui_kit_gpui::markdown_view::markdown_blocks;
    use ui_kit_gpui::text_field::TextField;
    use ui_kit_gpui::widgets::button;

    use super::*;
    use crate::page::{block, caption};

    const STEP: Duration = Duration::from_millis(40);
    const STEP_CHARS: usize = 6;
    const PLAIN: &str =
        "$ cargo build\n   Compiling ui-kit-gpui v0.1.0\n    Finished `dev` profile in 12.40s";
    const REPLY: &str = r#"## What changed

The scroll position is kept when a file reloads. The fix is in `diff_view.rs`, and the [gpui documentation](https://www.gpui.rs) explains the **list** it relies on.

- Reload keeps the first visible line
- A line that was removed falls back to the nearest one:
  1. the line above
  2. the line below
- [x] Checked with a long file

> A reply can quote something too.

```rust
fn keep(first: usize, lines: usize) -> usize {
    // A long comment that does not fit into the width of the block, so that the block scrolls sideways.
    first.min(lines.saturating_sub(1))
}
```

| Case | Before | After |
|:-----|:------:|------:|
| Reload | jumps to the top | 128 |
| Line removed | jumps to the top | 127 |

Text after the table, to drag across it.
"#;

    const HEADINGS: &str = r#"# Heading 1

Text under `a heading`, with *italic*, **bold** and ~~struck~~ words.

## Heading 2
### Heading 3
#### Heading 4
##### Heading 5
###### Heading 6

9. Ninth
10. Tenth, with `code`

- [ ] Still open
- [x] Done

> A quote with a second block:
>
> - and a list

---

Text after the rule.
"#;

    #[derive(Default)]
    pub struct Demo {
        views: Option<Views>,
        shown: usize,
        stream: Option<Task<()>>,
    }

    #[derive(Clone)]
    struct Views {
        reply: Entity<MarkdownText>,
        plain: Entity<MarkdownText>,
        message: Entity<TextField>,
    }

    fn views(cx: &mut Context<Showcase>) -> Views {
        let reply = cx.new(|cx| {
            let mut text = MarkdownText::new(cx).with_label("Reply");
            text.set_blocks(parse(REPLY), cx);
            text
        });
        let plain = cx.new(|cx| {
            let mut text = MarkdownText::new(cx).with_label("Command output");
            text.set_plain(PLAIN, cx);
            text
        });
        cx.observe(&reply, |_, _, cx| cx.notify()).detach();
        cx.observe(&plain, |_, _, cx| cx.notify()).detach();
        let message = cx.new(|cx| {
            TextField::new(cx)
                .with_placeholder("Click here, select above, then type")
                .with_label("Message")
        });
        Views {
            reply,
            plain,
            message,
        }
    }

    fn step(this: &mut Showcase, cx: &mut Context<Showcase>) -> bool {
        let demo = &mut this.markdown;
        let Some(views) = &demo.views else {
            return false;
        };
        demo.shown += STEP_CHARS;
        let text: String = REPLY.chars().take(demo.shown).collect();
        let more = text.len() < REPLY.len();
        views
            .reply
            .update(cx, |reply, cx| reply.set_blocks(parse(&text), cx));
        more
    }

    fn stream(this: &mut Showcase, cx: &mut Context<Showcase>) {
        this.markdown.shown = 0;
        this.markdown.stream = Some(cx.spawn(async move |this, cx| {
            while let Ok(true) = this.update(cx, step) {
                cx.background_executor().timer(STEP).await;
            }
        }));
    }

    pub fn page_view(
        view: &mut Showcase,
        _: &mut Window,
        cx: &mut Context<Showcase>,
    ) -> AnyElement {
        let Views {
            reply,
            plain,
            message,
        } = view.markdown.views.get_or_insert_with(|| views(cx)).clone();
        let selected = reply
            .read(cx)
            .selected_text()
            .or_else(|| plain.read(cx).selected_text());
        let selected = match selected {
            Some(text) => format!("Selected: {text:?}"),
            None => "Nothing is selected".to_string(),
        };
        let controls = button("markdown-stream", "Stream the reply", true)
            .on_click(cx.listener(|this, _, _, cx| stream(this, cx)));
        page(
            "Markdown text",
            "MarkdownText: drag, double click, triple click or Shift+click selects; copy, select all and Escape work on the selected text. A code block has a copy button while the pointer is over it.",
        )
        .child(block(
            "Reply",
            Some("One selection runs across paragraphs, lists, tables and code"),
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(div().flex().child(controls))
                .child(reply),
        ))
        .child(block(
            "Every block",
            Some("markdown_view::markdown_blocks"),
            markdown_blocks("markdown-every", &parse(HEADINGS), cx),
        ))
        .child(block("Plain text", Some("set_plain"), plain))
        .child(block("Message field", None, message))
        .child(caption(selected))
        .into_any_element()
    }
}
