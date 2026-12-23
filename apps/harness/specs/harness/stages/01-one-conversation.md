# Stage 01 — One conversation

status: built; not checked with the real agent: the sign-in error (R5)

## Scope

The thinnest path from a prompt to a streamed reply: R3, R4, R5, R10 (without permissions), R18; D3, D8, D12, D13. One window, one folder, one session, no sidebar and no saving.

## Files

- `apps/harness/Cargo.toml` (package and binary `aharness`), `build.rs`, `clippy.toml`, `CLAUDE.md`, `tools/{cargo-args,dev,build-check,snapshots}.ts`: copied from Whisper and Git, pointed at this app.
- `src/main.rs`: `login_env::adopt()`, theme, `appearance_store::follow_saved`, key bindings, `--folder <path>`.
- `src/process.rs`: the only place in the app's own code that starts a process. The ACP process is started by the SDK.
- `src/harness/{mod,claude,find}.rs`: the harness definition type, Claude Code's definition, and finding the CLI and its version on `PATH`.
- `src/acp/{connection,event,command}.rs`: the connection and the plain events and commands it exchanges with the UI.
- `src/thread/{state,transcript}.rs`: thread state and the ordered transcript, free of gpui types.
- `src/ui/{shell,conversation,composer}.rs`.
- `crates/ui-kit-gpui/src/text_field*.rs`: a multiline field that submits on Enter and breaks the line on Shift+Enter, as an option; Git's Cite field keeps today's behaviour. Showcase entry and `docs/ui-ux.md` sections 6 and 8.

## Steps

1. Create the app the way `docs/ui-ux.md` section 11 describes, `Cargo.toml` first, because an app folder without one breaks every build in the workspace. The app's `CLAUDE.md` carries only the import and the build-check, line-limit and dev-command rules every app has.
2. Run the CLI with `--version` and compare it with 2.1.327. Resolve `claude` to an absolute path, because the adapter receives it in `CLAUDE_CODE_EXECUTABLE`.
3. Until stage 3, take the adapter's path from `HARNESS_CLAUDE_ADAPTER`. The user unpacks the release zip by hand.
4. Start the connection with the SDK's `Client.v1()` and `AcpAgent`. Build it from `AcpAgentConfig::new(path).arg().env()`, never from a shell string. Keep SDK types inside `src/acp/`.
5. Drive the connection on gpui's background executor. Updates reach the UI through a channel, applied in arrival order and in batches of one frame; a repaint per token will stutter on a long reply.
6. Send `initialize` without file system, terminal or terminal-login capabilities. The agent then edits files and runs commands itself.
7. `session/new` with the folder and an empty `mcpServers` list. Claude Code still loads the user's own MCP servers.
8. Merge message chunks by `messageId`, or by adjacency when it is absent. Parse Markdown for the growing message only.
9. The conversation follows the end while scrolled to the end, and stays put when the user has scrolled up.
10. The SDK reports its 64 KB stderr tail only for a nonzero exit; use `with_debug` to have it for other errors too. Never write it to disk.
11. Retry after `auth_required` depends on where it came from. From `session/new`: send `session/new` again. From a prompt: the session still exists, so put the text back in the input and return to Idle.

## Demo

`HARNESS_CLAUDE_ADAPTER=<path> bun tools/dev.ts run -- --folder ~/code/apps`. Type "What does this repository contain?", press Enter, and the reply streams in as formatted Markdown. Send a long request, press Stop, and the reply ends with "Stopped".

## Exit criteria

- R3 holds: the agent's answer to "which folder are you in?" is the given folder.
- R4 holds: `ps` shows the adapter's child is the installed `claude`; with `claude` off `PATH`, the window says it is missing and starts nothing.
- R5 holds: an `auth_required` error shows the sign-in text and Retry, and no credential file is opened by the app.
- R10 holds: after Stop the thread is Idle and accepts a new prompt.
- R5 holds for the text: a prompt refused with `auth_required` is back in the input.
- R18 holds: after quitting and after `kill -9` of the app, also while the agent runs a long command, no adapter, `claude` or command process remains. After `kill -9` this rests on the adapter exiting when its stdin closes.
- Enter sends, Shift+Enter breaks the line, an empty message is not sent.
- Each stop reason other than `end_turn` shows as a line in the transcript.
- The open question on sign-in and unprompted sessions is answered in `spec.md`.
