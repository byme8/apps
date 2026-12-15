# Code navigation through language servers

## Goal

Open a Rust or TypeScript repository in NoBS Git, click "Enable LSP" in the title bar, and open an unstaged file in Changes. While the server indexes, the app keeps loading, scrolling and staging as before; a small status shows "Indexing…". When indexing finishes, Ctrl+click on a symbol goes to its definition, and "Find usages" and "Find implementations" list results that open on click, with Back returning to where you were. Reopen the app: LSP is still on for that repository and off for every other one.

## Current state

- Panes load content from `Source` (`src/ui/compare/diff_load.rs`: `Empty`, `Rev`, `Blob`, `Index`, `Work`). Only `Source::Work` is the file on disk; Changes uses it for unstaged diffs (`src/ui/changes_diff.rs`), and `diff_pane_reload.rs` reloads it on change.
- The kit `DiffView` already has a caret, hit-testing and editing (`crates/ui-kit-gpui/src/diff_view_edit.rs`: `Pos { line, offset }`, `DiffViewEvent::Edited`; rendering in `diff_view_render.rs`). It exposes no "symbol under caret" hook, Ctrl+click or "reveal line" for outside callers (guess, based on the public functions found).
- Child processes start through `src/git/cmd.rs` (`program(path)` hides the console); clippy rejects `Command::new` elsewhere. It only covers one-shot runs, not a long-lived process with its stdin and stdout piped.
- Per-repository remembered state: `src/tree_state.rs` (a YAML table keyed by the normalised repo root) on top of `src/state_file.rs`.
- The title bar is `src/ui/title.rs` (`quiet_button`, `icon_button`, `labelled`, `tip`).
- A file watcher (`src/git/watch.rs`, `src/ui/watch.rs`) reports working-tree changes.
- Tree-sitter languages: `src/syntax/` (`Lang`, `language_for_path`).
- No LSP code exists. `lsp-types` is not a dependency.

## Approach

The app writes its own small JSON-RPC client over stdio, using `lsp-types` for the message types. Each repository has one server per language, running on a background thread and reached through channels. The UI only sends requests and gets results back as events, so nothing on the UI thread ever waits on a server. I chose this over Zed's `lsp` crate because that crate depends on Zed's project and fs model.

- Scope, `user`: working tree only. Navigation works only in panes whose side is `Source::Work`; on other sides the commands are disabled and their tooltips say why.
- Opt-in per repository, `user`: a title-bar toggle stored in a per-repo state file following the `tree_state.rs` pattern. Turning it off shuts the servers down.
- Never blocks, `user`: server startup, `initialize`, indexing and requests all happen off the UI thread. Results that arrive after the user has moved on are dropped, and each request carries the document version it was made for.
- Servers, `assumed`: `rust-analyzer` and `typescript-language-server --stdio` found on PATH for the demo; `csharp-ls` comes after. If a server is missing, the toggle shows "not found" and nothing else changes. Downloading servers is out of scope.
- Process entry, `assumed`: a new long-lived spawn in `src/git/cmd.rs` (or a sibling) that pipes stdin and stdout and hides the console, so the clippy ban stays intact.
- Sync, `assumed`: `didOpen` when a `Work` pane shows a file, and `didChange` with the full text on `DiffViewEvent::Edited` and on watcher reloads. The server watches the rest of the tree itself.
- Positions, `assumed`: negotiate `positionEncoding` UTF-8 where the server supports it (rust-analyzer does); otherwise convert UTF-16 per line. A BOM shifts offsets, so it needs care (`src/git/content.rs`).
- Kit work, `assumed`: Ctrl+click, a symbol-under-caret query and reveal-line belong in the kit's `DiffView` (`crates/ui-kit-gpui`) (RULE-kit-first). The results list reuses a kit list or picker.
- Navigation target: go to definition often lands in a file with no change. That needs a way to show a whole working-tree file, perhaps a pane with `Work` on both sides; settle it by trying.
- Unknowns: how a server crash surfaces (`assumed`: a status message plus restart on the next request); how rust-analyzer's `$/progress` maps to the "Indexing…" status; how e2e tests drive a fake server under the no-global-state test rule (a fake binary or an in-process transport, in the style of `src/harness/fake.rs`).
