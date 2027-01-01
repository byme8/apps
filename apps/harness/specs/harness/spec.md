# Harness: coding agents in one app

## Goal

On the Mac: open Harness and see in Settings, Harnesses that Claude Code is Ready. Start a thread in `~/code/apps` and another in `~/code/site`, and send both a prompt. Both work at once: replies stream as Markdown, file edits show as diffs, and a thread that needs permission is marked in the sidebar until you answer. Type a follow-up while a thread works and it queues, or steers the turn if you chose that. Quit, reopen, click a thread: its conversation is back and continues.
The first release ships Claude Code only. The fake agent, a second provider behind the same interface, shows that Codex and Gemini need a provider and not a redesign.

## Concept

Terms:
- **Harness**: an agent CLI the app can drive, and the server's provider for it. First release: Claude Code.
- **CLI**: the program the user installed (`claude`). It is found and run, never installed, updated or signed in.
- **Server**: our TypeScript program, the one entry point to every agent. It ships inside the app as one JavaScript file and runs on the machine's Bun or Node.
- **Provider**: the server's part for one harness. Claude uses Anthropic's Agent SDK; others use their own SDK, app server or ACP.
- **Connection**: the app's WebSocket to the server, shared by all threads. Its messages are the app's own and name no agent's protocol.
- **Session**: the agent's own conversation, named by its session id. The agent stores the transcript.
- **Thread**: the app's record of one session: harness, folder, session id, title, group.
- **Draft**: a new thread that has had no prompt yet. It is a tab only, not in the sidebar.
- **Unsent text**: what is typed in a thread's input, plus its queued messages, images included.
- **Turn**: from sending a prompt to its stop reason.
- **Group**: a section of the sidebar. A *folder group* exists because threads use that folder; a *custom group* is created and named by the user.

Model:
- Harness definition (in the server, sent to the app): id, name, CLI program names, minimum CLI version, install and sign-in commands, capabilities.
- Server state: `Runtime missing` | `Starting` | `Running` | `Failed`. Harness state: `CLI missing` | `CLI too old` | `CLI not working` (it gives no version) | `Ready`. Both are derived each time, never stored.
- Thread state: `Closed` (no session loaded) → `Loading` → `Idle` ⇄ `Working` ⇄ `Waiting` (a permission request or a question is open). `Failed` is reachable from Loading, Working and Waiting, and Retry leaves it. Updates that arrive while Idle, for example from background work, are shown and do not change the state.
- Send mode, stored per harness: `Queue` or `Steer`.

Rules:
- R1: A thread has one harness and one folder, set when it is created and never changed.
- R2: Any number of threads work at once, across harnesses and folders, including several in the same folder. The app neither warns about nor prevents that.
- R3: The agent runs in the thread's own folder. The app makes no copies and no worktrees.
- R4: The server runs the CLI found on the login shell's `PATH`, never a bundled copy. If that CLI is missing or too old, no session of that harness starts.
- R5: App and server have no sign-in screen and never read, store or pass on credentials. When the agent is not signed in, the thread says to sign in by running the CLI in a terminal and offers Retry.
- R6: The server listens on `127.0.0.1` only, on a port the system picks, and accepts only a connection that carries this run's secret token and no `Origin` header. The token is never on a command line, in a log or on disk.
- R7: App code never branches on a harness id, and only a provider knows its agent. What the app offers comes from the harness definition and from the options the provider reported.
- R8: Mode, model and other options are shown as the agent lists them, in its order. A new thread sends no option of its own, so it starts with the CLI's configured defaults.
- R9: A permission request or a question stays open until the user answers it or stops the turn. The app never answers for the user. Commands and paths are shown in full. A question can also be declined.
- R10: Stop interrupts the turn, answers every open permission request and question of that turn as cancelled, and keeps accepting updates until the turn has ended.
- R11: App and server save their own record of a thread and its unsent text, never the transcript. Opening a Closed thread resumes the session and rebuilds the conversation from the history the agent stored.
- R12: Removing a thread deletes the app's record only. The agent's stored conversation is never deleted. Removing a Working or Waiting thread asks first, then stops it.
- R13: A thread is in exactly one place: its custom group if it has one, otherwise its folder group. Deleting a custom group returns its threads to their folder groups.
- R14: A message sent while Working or Waiting follows the harness's send mode. Queue holds it above the input, editable and removable, and sends one per turn in order. Steer delivers it into the running turn.
- R15: The send mode starts as Queue. Changing it applies to every thread of that harness and is remembered. Steer is offered only when the agent advertises steering.
- R16: A steered message is part of the conversation. If the agent does not accept it, or the user presses Stop in that turn before the agent has read it, it moves to the front of the queue. After Stop or a failure the queue is held: nothing in it is sent until the user presses Send next.
- R17: Closing the last window or quitting with any thread Working or Waiting asks first and names those threads. Confirming cancels them and quits. Unsent text is saved and comes back held.
- R18: Quitting or crashing, of the app or of the server, leaves no server or agent process running.
- R19: When an agent process dies, only its thread becomes Failed, with the reason. When the server or the connection dies, every thread that was not Closed becomes Failed, and Retry starts the server again.
- R20: A thread that is Idle and in no tab for 30 minutes has its session closed and becomes Closed. Replacing a preview or closing a tab ends nothing by itself.
- R20a: A thread that rests with at least 75% of the context at which its agent compacts is compacted at 11/12 of the cache lifetime the agent reports (55 minutes of an hour), unless it is settled. Until then its session stays open. After 29/30 of the lifetime (58 minutes) it is left as it is.

Main flow: New thread → choose folder (recent ones first) and harness → the server's provider creates a session → the draft opens as a tab → the first prompt turns it into a thread in its folder group → Working → Idle.
Other flows:
- Open: click a thread → preview tab, replaced by the next click; double click keeps it. Tabs behave as in Git.
- Not ready: New thread with a harness that is not Ready → the dialog says why and links to Settings, Harnesses.
- Folder gone: opening the thread says the folder is missing and offers Retry and Remove.
- Runtime missing: neither Bun nor Node is found → the window says so, shows how to install one and offers Retry.
- Session gone: the provider finds no stored session → the thread says the agent no longer has this conversation and offers Remove. The harness definition adds why; for Claude Code, that it deletes conversations after 30 days by default.

Example: at 10:00 the user starts "Fix the diff scroll" with Claude Code in `/Users/me/nobs/apps`; the sidebar shows group `apps` with that thread Working. At 10:01 they start "Rename the exporter" in `/Users/me/zero`; group `zero` appears above. At 10:02 the first thread asks to run `cargo build` and turns Waiting, while the second keeps streaming. The user types "also run clippy" there and presses Enter; it waits above the input. They pick Allow once; the turn ends at 10:04 and the queued message starts the next one. They move that thread to a custom group `Release`; group `apps` disappears, as it has no threads left. They quit at 10:10. Next day both threads are listed, and a click on the first replays it and accepts a new prompt.

## Current state

- `apps/harness/` talks to its own TypeScript server, `apps/harness/server`, over WebSocket; no ACP adapter is left. Only `src/server/` knows the wire; the rest of the app uses its own `Command` and `Event`. The server has two providers, `claude` on the Agent SDK and `fake`. Threads, groups, queue and steer, slash commands, images and file mentions are built.
- `apps/whisper/` is the newest app: `Cargo.toml`, `build.rs`, `tools/*.ts`, `src/main.rs` (`login_env::adopt()` first, then theme and `appearance_store::follow_saved`). The code is one workspace, `members = ["crates/*", "apps/*"]`.
- `ui_kit_gpui::login_env` already gives a Finder-started app the login shell's `PATH`.
- Taken from Git, which keeps its own copies: `src/state_file.rs` (atomic write, sets a broken file aside), one entry point for processes with `clippy.toml` (`src/process.rs`), and the behaviour of its tabs (`src/ui/tabs/`). Still private to Git: `src/git/piped.rs` (Windows job object).
- Kit: `tabs::TabStrip`, `markdown`, `markdown_view` and `markdown_select::MarkdownText`, whose text can be selected and copied, `diff_view::DiffView`, `text_field::TextField::multiline`, `settings_page`, `table::section_row_marked`, `filter_list::FilterList`, `menu::ContextMenu`, `dialog::confirm_panel`, `split`.
- Agent SDK, npm `@anthropic-ai/claude-agent-sdk` 0.3.347, used by the `claude` provider: 5 MB, TypeScript, Node 18.14 or newer; its 325 MB Claude CLI is an optional package per platform and is not needed with `pathToClaudeCodeExecutable`. It has `canUseTool`, `resume`, `getSessionMessages`, `includePartialMessages`, `settingSources` and message `priority` `now`, `next` and `later`. Stop uses `interrupt({ cancelQueued: true })`, which its documentation does not list. It is built for Claude Code 2.1.347; this Mac has 2.1.353.
- This Mac has Node 26.15.1 and Bun 1.4.0. The repository already uses Bun for its tools.
- `claude-agent-acp` 0.118.1 (Apache-2.0) is no longer used; it remains a worked example of the SDK behind a client: tool titles, diffs, permission choices, options, steering.

## Decisions

- D1: One harness per thread, threads in parallel. `user`
- D2: Threads work directly in the chosen folder; sharing a folder is accepted. `user`
- D3: Sign-in is the CLI's business only. `user`. Anthropic's Agent SDK docs bar third-party products from offering claude.ai login without approval, so distributing the app needs that approval first; the user plans no distribution.
- D4: Our own TypeScript server on the agents' SDKs, reached over WebSocket, is the entry point to every agent. It replaces the downloaded ACP adapter. `user`
- D5: The sidebar lists only threads started here; removing one keeps the agent's transcript. `user`
- D6: Closing with working threads asks, then stops them. `user`
- D7: New threads use the CLI's configured permission mode. `user`
- D8: Name Harness, folder `apps/harness`, binary `aharness`. `user`
- D9: Threads on the left, preview and kept tabs on the right as in Git's Files mode. `user`
- D10: Folder groups plus custom groups of threads. `user`
- D11: Queue or steer, chosen once and remembered per harness. `user`
- D12: macOS first; Windows gets its own spec. `user`
- D13: The server runs on the machine's Bun or Node; none is bundled. `user`
- D14: The server is a child process of the app and is killed automatically when the app ends, so nothing leaks. `user`. It is not a background service and serves one client.
- D15: Sessions out of view close after 30 idle minutes, although that also ends background work such as a dev server the agent started. `user`
- D16: OpenCode is not supported, not even as a development proof ("no, we dont supopse opencode"). The fake agent is the second provider that proves the interface. `user`
- D17: Everything the agent asks of the user, its questions and its permission requests alike, is answered in a panel attached to the top of the message box, as in T3 Code; the conversation only shows that something was asked and what was answered. `user`, 21 December, replacing "answered in the conversation"
- D28: Harness matches T3 Code component by component, measured. In three places the user chose T3 Code's way: code in replies, read files, diffs and commands is coloured, by a highlighter shared with NoBS Git; finished tool calls that follow each other fold into one line, while failed calls stay visible and calls waiting for permission are never folded; menus and dialogs of all NoBS apps get T3 Code's softer edge. `user`, 22 December
- D27: NoBS apps ship the font Inter for Windows and use it there, as T3 Code does; macOS keeps its system font. `user`, 21 December
- D18: Text selection, slash commands, pasted images and @file mentions are in the first release. `user`
- D19: Unsent text is saved on disk with the thread. `user`
- D20: Stop returns to the queue only the steered messages the agent has not read; one it has read stays in the conversation. `user`, 21 December, replacing "returns every steered message"; the agent now says which it read.
- D24: Reopening a thread sets every option again that the user picked by hand in it, Bypass permissions included, although Claude Code itself never restores that mode. `user`
- D25: The look and layout follow T3 Code ("Let's just copy paste it"), with two choices of the user: Harness keeps its tab strip, and the new look goes into the shared kit, so every NoBS app gets it. `user`, 21 December
- D26: On macOS, quitting from the Dock and logging out ask as R17 says, through a small AppKit piece inside Harness and not a copy of gpui. `user`, 21 December
- D22: A fake agent, behind the same provider interface as the real ones, replaces them when the app is started with `--fake` and plays every state of the interface without a model. The interface is developed, pictured and later tested with it. `user`
- D23: With `--fake`, a second window lets the user play the model by hand: type replies, make tool calls, ask, end or fail the turn, while the first window shows the result. `user`
- D21: Text selected in a reply, or lines selected in a diff, can be cited into the message box. Each citation holds the quoted text and the user's own comment on it, as in Git's Cite. Citations stack in the message box one by one, shown in full, and go out in one batch as one message. `user`

## Out of scope

- Codex and Gemini as shipped harnesses; each gets its own spec, including sign-in, terms, version and which interface its provider uses.
- Clients other than this app: a phone, a browser, a second computer, more than one window.
- Windows, worktrees, the same prompt to several agents, moving a thread between harnesses.
- Listing or importing terminal sessions, renaming threads, editing or rewinding past messages, subagent transcripts, MCP server settings.
- Installing, updating or signing in CLIs, Bun or Node; questions that open a web page.
- Guarding against the same conversation being open in a terminal: both would write to one transcript.

## Stages

1. [One conversation](stages/01-one-conversation.md): send a prompt to Claude Code in a window and read the streamed reply.
2. [Tools and permissions](stages/02-tools-and-permissions.md): approve an edit, see its diff, answer a question, change the model.
3. [Agent server](stages/03-agent-server.md): the same conversation through our own server, and a settings page that says what is ready.
4. [Threads](stages/04-threads.md): several threads at once in tabs, still there after a restart.
5. [Custom groups](stages/05-custom-groups.md): make a group and move threads into it.
6. [Queue and steer](stages/06-queue-and-steer.md): send while the agent works.
7. [Message input](stages/07-message-input.md): run a slash command, paste a screenshot, mention a file.
8. [Selectable text](stages/08-selectable-text.md): select and copy part of a reply.
9. [Install](stages/09-second-harness.md): the installed app with its icon plays the Goal.
10. [Citations](stages/10-citations.md): comment on several pieces of a reply or a diff and send them as one message. Built before stage 9.
11. [Agent console](stages/11-agent-console.md): play the model by hand in one window and watch it in the other. Built before stage 4.

## Open questions

- Settled in stage 1: the standalone adapter works with the installed CLI's existing sign-in, and an unprompted session leaves no file behind.
- Settled in stage 3: the existing sign-in works through the Agent SDK. Claude Code 2.1.346, 2.1.347 and 2.1.353 work; older ones are untested.
- Settled in stage 4: the agent does not bring back every option by itself, so the app sets each one the user picked by hand again after a resume (D24).
- Settled in stage 4: a conversation of 2,002 entries is there 38 to 46 ms after the click (fake agent, debug build). Claude Code's own time to read a long history is not in that figure.
