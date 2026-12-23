# Stage 10 — Citations

status: passed

## Scope

Quoting pieces of the conversation with a comment on each, stacked in one message: D21, with R11 and D19 for unsent citations. Needs stage 8's selection.

## Files

- `src/thread/citation.rs`: a citation, the list of them, and the text they become when sent.
- `src/ui/{cite_chip,cite_field,citation_list}.rs`, `src/ui/composer.rs`.
- `src/threads/record.rs`, once stage 4 has built it: citations are unsent text.
- `docs/ui-ux.md` section 6, "Citations", "pattern (Harness)"; section 8 for the keys.

## Steps

1. Follow Git's Cite (`apps/git/src/ui/ask_agent*.rs`, `docs/ui-ux.md` section 6, "Cite popup and dialog"): when a selection is finished, a Cite chip floats beside it; the chip, a middle click on the selection or Cmd+K opens a small field for the comment, anchored to the selection. There is no thread list, since the citation goes into this thread's own message box.
2. Enter adds the citation to the message box, Shift+Enter breaks the line, Escape gives up. The comment may be empty.
3. A citation keeps the quoted text, the comment and where it came from: a reply, or a diff's file, side and line numbers. It keeps its own copy of the quote, so later changes to the conversation do not alter it.
4. The message box lists the citations above the text field, in the order they were added, each with its quote in full and its comment. Each comment can be edited in place, and each citation removed. When the list grows tall it scrolls by itself.
5. A message can be sent with citations and no text of its own. They go out together, in order, as one prompt: each quote as a Markdown quote with its source, then its comment, then the message text.
6. In the conversation, the sent message shows its citations as they looked in the message box, also after a replay.
7. Queued and steered messages carry their citations. Unsent ones are saved with the thread.

## Demo

Select a sentence of a reply, press Cite, write a comment. Select three lines in an edit's diff and cite those too, then a word in an older reply. All three stand in the message box with their comments. Edit one comment, remove one citation, add a line of text and send. The agent answers each remaining comment.

## Exit criteria

- Any number of citations can be stacked, from several replies and diffs, and they are sent as one message in the order shown.
- A quote of code or of several paragraphs arrives with its line breaks and indentation.
- A citation from a diff names the file and the lines.
- Citing does not lose the text already typed in the message box.
- Citations survive a restart once stage 4 is built.
