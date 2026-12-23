# Stage 03 — Agent server

status: built; waits for the open checks of stages 1 and 2

## Scope

Our own server in place of the ACP adapter, with everything stages 1 and 2 showed still working, and a settings page that says what is ready: R4, R5, R6, R7, R10, R18, R19; D3, D4, D13, D14. The server and harness states.

## Files

- `apps/harness/server/`: `package.json`, `tsconfig.json`, `src/{main,socket,protocol,sessions}.ts`, `src/providers/{provider,claude/*}.ts`.
- `apps/harness/src/server/`: finding the runtime, starting and stopping the server, the WebSocket client, the messages.
- `apps/harness/src/ui/settings/{mod,harnesses}.rs` on the kit's `settings_page` and `settings_nav`.
- Removed: `apps/harness/src/acp/`, `src/harness/`, the `agent-client-protocol` dependency, `HARNESS_CLAUDE_ADAPTER`.
- The build and bundle step that packs the server; `apps/harness/tools/*.ts`, and the shared `tools/` only where they cannot do it.
- `docs/ui-ux.md` section 6: "Harnesses settings page", "pattern (Harness)".

## Protocol

JSON text frames. A request `{ id, method, params }` gets one `{ id, result }` or `{ id, error: { code, message } }`; everything else is an event `{ event, thread, data }`. The first request is `hello` with the protocol version, and a mismatch ends the connection with a reason. The methods and events are the app's existing `Command` and `Event`, which already name no agent's protocol. `protocol.ts` is the one definition, checked at run time on the server; the Rust types mirror it.

## Steps

1. The app looks for Bun, then Node, on the login shell's `PATH`, and checks its version against the server's minimum. It starts the server with the token on stdin; the server prints one line with its port.
2. R6: bind `127.0.0.1`, port 0. Compare the token in constant time in the upgrade request's `Authorization` header, and refuse any request with an `Origin` header, since a web page can open a WebSocket to localhost. Accept one client; refuse a second.
3. R18 and D14: the app starts the server as its direct child and holds its stdin open. On quit the app asks it to stop, waits at most two seconds, then kills it and everything it started. After a crash or `kill -9` of the app nobody can do that, so the server ends itself when its stdin closes: it kills its agents, their commands included, and exits. Killing process groups is not enough, because Claude's shells run in groups of their own: keep `src/guard/` from stage 2, which follows every descendant of the app and ends what is left.
4. Bundle with `bun build` for a target that both Bun and Node run, so use `node:` modules and the `ws` package. Install without optional packages: they are the 325 MB CLI. The bundle ships beside the program in the app.
5. The provider interface: definition, readiness, create, resume with history, prompt, steer, answer, set option, interrupt, close, and a stream of updates. It is shaped by what the app shows, not by Claude's SDK.
6. The Claude provider uses one `query()` per session with streaming input. Pass `pathToClaudeCodeExecutable`, `settingSources` as the CLI has them and `includePartialMessages`, and no mode or model (R8).
7. `canUseTool` stays pending until the app answers; an interrupt settles it as denied. Offer the SDK's suggestions as the "always" choice, with the scope in its name.
8. Tool titles, kinds, diffs and choices: `claude-agent-acp` 0.118.1 shows how each is derived. Copying its code brings its Apache-2.0 notice along; prefer our own, smaller version.
9. Settings, Harnesses: one row for the server (runtime, its path and version, state) and one per harness (CLI path and version, state). A missing or old program shows the vendor's command with Copy, and Check again. There is nothing to install or download for the app itself.
10. New dependencies pass `cargo deny`, and the server's packages are listed in the notices.

## Demo

With no adapter anywhere and no environment variable, open the app, send a prompt, approve an edit, reject another and change the model, as in stages 1 and 2. Open Settings, Harnesses: Claude Code is Ready, with the paths and versions of Bun or Node and `claude`.

## Exit criteria

- Everything stages 1 and 2 checked holds through the server.
- R6 holds: a connection without the token, with a wrong one, with an `Origin` header, or from another address is refused; the token is in no process list, log or file.
- R18 holds: after quitting, `kill -9` of the app and `kill -9` of the server, each while a command runs, no server, `claude` or command process remains.
- R19 holds: killing one `claude` fails only its thread; killing the server fails all, and Retry recovers.
- The server runs the same on Bun and on Node; with neither on `PATH` the window says Runtime missing.
- `rg` finds no agent's name or protocol outside `server/src/providers/`.
- The app bundle grows by less than 10 MB.
- The open question on sign-in and the oldest Claude Code is answered in `spec.md`.
