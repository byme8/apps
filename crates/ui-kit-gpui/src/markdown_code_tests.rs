use gpui::{
    AppContext, Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px,
};

use super::{AT_ONCE_BYTES, GROWING_REST, Spans};
use crate::highlight::Lang;
use crate::markdown::parse;
use crate::markdown_copy::COPY_INSET;
use crate::markdown_select::MarkdownText;
use crate::markdown_view_blocks::{BLOCK_GAP, CODE_LINE, CODE_PAD_Y};
use crate::{suite, theme};

const LINE: &str = "let a = 1;\n";

fn spans(cx: &mut TestAppContext, text: &Entity<MarkdownText>) -> Vec<Spans> {
    text.update(cx, |text, cx| text.code_spans(cx))
}

fn colored(cx: &mut TestAppContext, markdown: &str) -> Vec<Spans> {
    let text = cx.new(MarkdownText::new);
    text.update(cx, |text, cx| text.set_blocks(parse(markdown), cx));
    spans(cx, &text);
    cx.run_until_parked();
    spans(cx, &text)
}

#[gpui::test]
fn only_a_block_with_a_known_language_is_colored(cx: &mut TestAppContext) {
    // TEST_POINT: D28, guessed colours in a plain block would be wrong more often than right
    let shown = colored(
        cx,
        "```rust ignore\nlet a = 1;\n```\n\n```\nlet a = 1;\n```\n\n    let a = 1;\n\n```mermaid\nlet a = 1;\n```\n",
    );
    let is_colored: Vec<bool> = shown.iter().map(|spans| !spans.is_empty()).collect();
    assert_eq!(is_colored, [true, false, false, false]);
}

#[gpui::test]
fn a_growing_block_keeps_its_colors_until_it_is_colored_again(cx: &mut TestAppContext) {
    // TEST_POINT: D28, a long block that is still being written must not flash plain with each piece
    let first = LINE.repeat(AT_ONCE_BYTES / LINE.len() + 1);
    let grown = format!("{first}{LINE}");
    let text = cx.new(MarkdownText::new);
    text.update(cx, |text, cx| {
        text.set_code(first.clone(), Some(Lang::Rust), cx)
    });
    spans(cx, &text);
    cx.run_until_parked();
    let known = spans(cx, &text);
    let end = |shown: &[Spans]| shown[0].last().map_or(0, |(range, _)| range.end);
    assert!((first.len() - LINE.len()..=first.len()).contains(&end(&known)));

    text.update(cx, |text, cx| text.set_code(grown, Some(Lang::Rust), cx));
    assert_eq!(spans(cx, &text), known);
    cx.run_until_parked();
    assert_eq!(spans(cx, &text), known);

    cx.executor().advance_clock(GROWING_REST);
    cx.run_until_parked();
    assert!(end(&spans(cx, &text)) > first.len());
}

#[gpui::test]
fn a_selection_across_a_colored_block_copies_the_source_text(cx: &mut TestAppContext) {
    // TEST_POINT: D28, colours split a line into parts, and the copied code must still be what was written
    cx.update(|cx| {
        theme::install(cx, suite::THEME);
        crate::bind_keys(cx);
    });
    let code = "fn main() {\n    let name = \"світ\"; // hi\n}";
    let markdown = format!("Before\n\n```rust\n{code}\n```\n\nAfter\n");
    let window = cx.add_window(|_, cx| {
        let mut text = MarkdownText::new(cx);
        text.set_blocks(parse(&markdown), cx);
        text
    });
    let text = window.root(cx).expect("the text in its window");
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();
    assert!(!text.update(cx, |text, cx| text.code_spans(cx))[0].is_empty());

    let (from, to) = (point(px(0.0), px(0.0)), point(px(700.0), px(700.0)));
    let none = Modifiers::none();
    cx.simulate_mouse_down(from, MouseButton::Left, none);
    cx.simulate_mouse_move(to, MouseButton::Left, none);
    cx.simulate_mouse_up(to, MouseButton::Left, none);
    let copy = if cfg!(target_os = "macos") {
        "cmd-c"
    } else {
        "ctrl-c"
    };
    cx.simulate_keystrokes(copy);

    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied, Some(format!("Before\n{code}\nAfter")));
}

#[gpui::test]
fn the_button_of_a_code_block_copies_that_block_and_selects_nothing(cx: &mut TestAppContext) {
    // TEST_POINT: the button copies its own block as it was written, not its neighbour or a selection
    cx.update(|cx| theme::install(cx, suite::THEME));
    let window = cx.add_window(|_, cx| {
        let mut text = MarkdownText::new(cx);
        text.set_blocks(
            parse("```\nfirst\n```\n\n```rust\nlet a = 1;\n  b\n```\n"),
            cx,
        );
        text
    });
    let text = window.root(cx).expect("the text in its window");
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();
    let right = cx.update(|window, _| window.viewport_size().width);
    let first = CODE_LINE + 2.0 * (CODE_PAD_Y + 1.0);
    let at = point(
        right - px(COPY_INSET + 14.0),
        px(first + BLOCK_GAP + COPY_INSET + 14.0),
    );

    cx.simulate_click(at, Modifiers::none());

    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("let a = 1;\n  b"));
    assert_eq!(text.read_with(cx, |text, _| text.selected_text()), None);
}
