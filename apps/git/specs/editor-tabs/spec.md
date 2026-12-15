# Editor tabs

## Goal

Open a repository, go to Changes and click two changed files: each opens a diff tab in a tab strip on the right. Switch to Files and open three more files: the diff tabs are still there next to the file tabs, and clicking any tab shows it. Pin one tab, close the others with "Close Others": the pinned one stays. Quit and reopen the app: the same repository comes back on the same left tab (Files or Changes) with the same tabs, the same pins and the same active tab.

## Current state

- The right side is chosen in `Shell::body` (`src/ui/layout.rs`): Changes shows the single `changes.diff: Option<Entity<FileDiffPane>>`, Files shows the single `files.view`, Branches and Repos show the log, details and compare view. Each mode owns exactly one pane, so switching mode swaps what is on the right.
- Changes: `select_change` → `show_change_diff` (`src/ui/changes_diff.rs`) feeds the selected `RowKey { group, path }` through `sources()` into `pane.show_sources(old, new, …)`; `changes.shown` tracks what the one pane shows. `follow_edit_unstaged` retargets the pane when a staged file is edited.
- Files: `select_file_row` (`src/ui/files.rs`) calls `view.show_file(rel)` on the one pane; selecting moves the content, there is no "open" distinct from "select".
- `follow_navigation` (`src/ui/nav_follow.rs`) moves the left selection when an LSP jump or Search Everywhere changes the file a pane shows; Search Everywhere opens its result in Files.
- `FileDiffPane` (`src/ui/compare/diff_pane.rs`) is a full editor: its own `DiffView`, find field, disk/save state with unsaved edits, LSP nav, diff cache. One entity per tab is the natural unit.
- The left mode `changes.mode: LeftMode` is not persisted; `set_workspace` resets it to Branches or Repos. `enter_repo(path, tab, file, …)` (`src/ui/folder.rs`) already takes an initial mode and file.
- Per-repository state files: `src/tree_state.rs` (YAML table keyed by the normalised repo root) on `src/state_file.rs`; recent repositories in `src/recent.rs`.
- The kit has no tab strip (`crates/ui-kit-gpui/src`: `segmented.rs` is the closest, a fixed segment switch; `menu.rs` for a context menu).

## Approach

Editor groups the VS Code way, with one group: a `Tabs` model on `Shell` holds an ordered list of tabs, each a descriptor plus a lazily created `FileDiffPane`. A tab is either `File(path)` or `Diff(RowKey)`. Changes and Files both render the same strip and the active tab's pane; Branches keeps log/compare (`user`). The left trees become openers: clicking a row opens or activates its tab, and activating a tab selects its row when the matching left mode is shown.

- Preview tab, `assumed` (VS Code standard): a single click opens a preview tab (italic title) that the next single click replaces; double click, an edit, or pinning keeps it. Keyboard navigation in a tree also uses the preview tab, so arrowing through Changes does not spawn tabs.
- Pinning, `assumed` (VS Code): pinned tabs sit leftmost with a pin glyph, survive Close Others, Close to the Right and Close All, and are closed only explicitly.
- Tab actions, `assumed`: close button and middle click; context menu Pin/Unpin, Close, Close Others, Close to the Right, Close All; Ctrl+W closes, Ctrl+Tab / Ctrl+Shift+Tab cycle in most-recently-used order, Ctrl+PageUp/PageDown move by position. Closing a tab with unsaved edits asks Save / Discard / Cancel through the existing dialog chrome.
- Diff tab life, `assumed`: a `Diff` tab is keyed by path and group. When the file moves group (staged, unstaged) the tab follows the row the way `follow_edit_unstaged` does; when the file is no longer changed the tab turns into a `File` tab, keeping its pin and position, instead of vanishing.
- Navigation, `assumed`: LSP go-to-definition and Search Everywhere open the target as a tab (preview unless pinned) instead of replacing the current pane's file. Back crosses tabs, so the history moves from the pane to the shell; settle by trying whether the pane's existing history can be lifted as is.
- Persistence, `assumed`: a new per-repository state file `tabs.yaml` on `state_file.rs`, keyed like `tree_state.rs`, storing the left mode, the tab descriptors in order, pins, preview flag and the active tab. Written on every tab or mode change; restored when the repository opens. Tabs whose file is gone are dropped; panes are created only when a tab is first shown, so restoring twenty tabs costs nothing. Unsaved edits are not persisted.
- Kit work, `assumed` (RULE-kit-first): the tab strip (horizontal scroll on overflow, active and preview look, pin glyph, close button, context-menu hook) goes into `crates/ui-kit-gpui` as `tabs.rs` with a showcase entry; the change lands in the same workspace that Git builds in.
- Line limit: the model, the view and the persistence each get their own module (`src/ui/tabs.rs`, `src/ui/tabs_view.rs`, `src/tabs_state.rs`); `changes_diff.rs`, `files.rs` and `layout.rs` shrink as their single-pane code moves out.
- e2e: existing Changes/Files tests in `src/e2e/` assume one pane per mode; they need adjusting to the open-on-click model.
- Unknowns: memory and watcher cost of many live `FileDiffPane`s (each reloads on disk change) — settle by trying; maybe only the active tab and dirty tabs reload eagerly, the rest on activation.
