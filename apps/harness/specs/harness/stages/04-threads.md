# Stage 04 — Threads

status: passed

## Scope

Many conversations at once, and their return after a restart: R1, R2, R11, R12, R17, R19, R20; D1, D2, D5, D6, D9, D14, D15, D19 for the input text (queued messages come in stage 6). Folder groups only.

## Files

- `src/store/{mod,record,writer,repair}.rs`: `threads.json` in the app's data folder, `app_dirs::app("harness")`, or the folder in `HARNESS_DATA_DIR` for development; with `--fake` in its subfolder `fake`.
- `src/state_file.rs`: copied from Git's file of the same name (no shared crate yet; this is its second user, so moving it to the kit is offered at the end).
- `src/server/{link,connection,openings,wire,command,event}.rs`: one connection to the server for all threads, updates routed to threads by session.
- `src/thread/{opening,unsent}.rs`: how a session is opened again, and what a thread holds that is not sent.
- `src/ui/shell/`: the main window, one `src/ui/pane/` per thread, and the quit guard; `src/ui/{sidebar,tabs}/`, `src/ui/new_thread.rs`, `src/ui/close_dialog.rs`.
- `server/src/{protocol,sessions}.ts`, `server/src/providers/claude/{title.ts,history/,session/opening.ts}`, `server/src/providers/fake/keeping/`.
- `docs/ui-ux.md` section 6: "Thread sidebar", "New thread", "Thread tabs" and "Close dialogs", "pattern (Harness)"; section 8 for the keys.

## Steps

1. A thread record holds: id, harness id, folder, session id, title, unsent text, created and last-used times. Written after every change through the atomic write. An unreadable file is set aside as `.bad` (`.bad-2` and so on) with a note, never overwritten; while one lies there, no picture is swept.
2. A record whose harness id is unknown to this build stays in the file and is listed as unavailable.
3. Folder groups are ordered by their latest activity, and so are threads inside one. A group's label is the folder's name; two folders with the same name add enough of the parent path to tell them apart. The tooltip is the full path.
4. Rows show the title and a state mark: working, waiting, failed, or finished since last viewed. The title comes from the agent's `title` update; until then it is the first line of the first prompt.
5. Tabs follow Git's `src/ui/tabs*.rs`: click previews, double click keeps, middle click and Cmd+W close, Pin in the menu. A draft is never replaced as a preview; it is kept instead. Any other thread can be, since it keeps running and its unsent text is saved.
6. New thread (Cmd+N): recent folders first, then Choose folder; then the harness, preset to the last one used. The `create` command goes out when the dialog is confirmed, so the options bar is filled before the first prompt. For a harness that is not Ready the dialog says why, disables Start and links to Settings, Harnesses.
7. A draft becomes a thread when its first prompt is sent. Closing a draft closes its session, and asks first when it holds text. A draft with text is restored after a restart as a tab with a new session.
8. Opening a Closed thread sends `resume`. The server reads the conversation from the agent's own history and replays it as the usual updates; the app builds the transcript from them behind a loading state, and sending is enabled when the answer arrives. The options the user picked by hand are then set again one by one (D24). Updates and answers of an earlier opening of the same thread are dropped (`src/server/openings.rs`, `src/ui/pane/opening.rs`).
9. After a dead connection, Retry starts a new one and resumes the session. A prompt that was in flight is not sent again; its text is put back in the input. If `resume` answers `sessionGone` and no turn of this thread ever completed, create a new session for the same thread with the same options instead of reporting the conversation gone.
10. The server checks that the folder exists before it opens a session and answers `folder` when it does not. Folder gone offers Retry and Remove; `sessionGone` offers Remove.
11. Open tabs and their order are restored at start as Closed; only the active one loads.
12. A thread's context menu has Copy session id and Remove. Remove closes the session and the tab and deletes the record. Working or Waiting threads ask first; so does one with unsent text.
13. The 30 minutes of R20 start when the thread is both Idle and in no tab, and start again when an update arrives.
14. The quit dialog lists working and waiting threads by title and folder. On confirm, send `interrupt` to each, wait at most two seconds, then stop the processes. It guards the window's close button and Cmd+Q; the app cannot hold up a logout or a force quit, so unsent text is saved as it is typed, not at quit.

## Demo

Start two threads in different folders and a third in the first folder; all three work at once and the sidebar shows it. Click between them in a preview tab, keep one with a double click. Close the window: the dialog names the working threads. Confirm, start again, click a thread: the conversation returns, and a follow-up question shows the agent remembers it.

## Exit criteria

- R2 holds: replies of three working threads never mix.
- R11 holds: `threads.json` contains no sent message except a title taken from the first prompt; typed text is back after a restart and after `kill -9`.
- R12 holds: after Remove, `claude --resume <session id>` in that folder still opens the conversation. The plain `claude --resume` list leaves out sessions made through the Agent SDK. Removing a working thread asks, then stops it.
- R20 holds with the time shortened in a debug run: a thread out of view closes, one in a tab or still working does not.
- R19 holds: killing the adapter marks its threads Failed with the reason, and Retry brings one back.
- R17 and R18 hold for the close button and for Cmd+Q: Cancel keeps everything running; confirming leaves no process.
- Folder gone and session gone show their messages and offer the listed actions.
- The open questions on kept options and replay time are answered in `spec.md`.
