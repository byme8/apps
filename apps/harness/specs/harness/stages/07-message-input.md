# Stage 07 — Message input

status: passed

## Scope

Slash commands, pasted images and @file mentions: D18, with R7 and R11 applied to them.

## Files

- `src/thread/{message,mention}.rs`: a message as text, images and citations; file mentions are part of the text.
- `src/ui/pane/composer/{intake,attachments,image_strip,picker,picker_view,command_picker,file_picker}.rs`.
- `src/files/{mod,list,rank}.rs`: the file list of a folder and its search.
- `src/store/images.rs`: the images of unsent messages; `src/store/record.rs` names them.
- `server/src/images.ts`, `server/src/providers/claude/commands.ts`, `server/src/providers/claude/session/input.ts`.
- `crates/ui-kit-gpui/src/text_field_edit.rs`: `TextField::cursor` and `TextField::replace`.
- `docs/ui-ux.md` section 6, "Message box, options bar and status line", "pattern (Harness)"; section 8 for the keys.

## Steps

1. Commands come from the `commands` update and can change at any time. Typing `/` as the first character opens the list, filtered as you type, with name and description; the command's `hint` shows under the field after the picked name. A command is sent as ordinary prompt text.
2. An unknown `/name` is sent as typed, since the agent may still know it.
3. Typing `@` at the start of a word opens the file picker for the thread's folder. In a git repository list files with `git ls-files --cached --others --exclude-standard`, elsewhere walk the folder; read it in the background and cap the list. Matching is fuzzy, as in Git's Search everywhere (`nucleo-matcher`).
4. A picked file is sent in the text as `@` and its path relative to the folder, quoted when it holds blanks: `@"a b.txt"`. The agent reads the file itself.
5. Paste or drop PNG, JPEG, GIF or WebP when the harness definition has `images`; otherwise say the agent takes no images. Show thumbnails with a remove button. An image is scaled down to 2,000 pixels on its longer side and refused above 7.5 MB (a GIF is never scaled); a message takes 20 images. The server checks count, size and format again.
6. A dropped file that is not an image becomes a file mention.
7. Images of unsent messages are saved as files in the data folder and deleted once sent or removed (R11), only by the store, after the save that no longer names them.
8. Queued and steered messages carry their attachments.
9. A message replayed by the agent shows its images and mentions like a new one.

## Demo

Type `/`, pick a command and run it. Paste a screenshot and ask what it shows. Type `@`, pick a source file and ask about it. Restart with a pasted image still unsent: it is still there.

## Exit criteria

- A command the agent adds during a session appears in the list without a restart.
- The file picker stays responsive in this repository and lists nothing from `target/`.
- File names with spaces and non-Latin letters arrive intact.
- A picker closes on Escape without losing text, and Enter picks an entry instead of sending.
- After sending or removing an image, its file is gone from the data folder.
