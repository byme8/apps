# Stage 08 — Selectable text

status: passed

## Scope

Selecting and copying text in rendered Markdown, in the kit: D18.

## Files

- `crates/ui-kit-gpui/src/markdown_view*.rs`, `markdown_inline.rs`, and a new `markdown_select.rs`.
- The showcase's Markdown page.
- `src/ui/conversation.rs`: selection within one message, and tool output in the same way.
- `docs/ui-ux.md` sections 6, 8 and 11.

## Steps

1. Look first at how the kit already does it: `tip_text.rs` has read-only selectable text and `diff_view_select*.rs` has selection across rows.
2. The selection covers one message at a time and runs across its blocks: paragraphs, headings, lists, tables and code. Selecting across messages is not included.
3. Drag selects, double click selects a word, triple click a block, Cmd+A the message under the caret, Cmd+C copies.
4. Copied text is what is displayed: no Markdown markers, one line break between list items, a tab between table cells, code with its indentation.
5. A click on a link still opens it; a drag that starts on a link selects.
6. The selection survives text being appended while the reply streams. It is a position in the message's text, not in its layout.
7. `markdown_view` is a function without state today, and Git's Markdown preview calls it. Keep that call working, and give Git the selection too.

## Demo

While a reply streams, drag from its first paragraph into a code block and press Cmd+C; paste it into a text editor. Do the same in Git's Markdown preview.

## Exit criteria

- Text copied from a list, a table and a code block matches step 4.
- A selection made during streaming still covers the same words when the reply ends.
- Links open on click in both apps.
- A long conversation scrolls as smoothly as before this stage.
