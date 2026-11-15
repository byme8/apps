# Disk Cleanup

A small Rust + [gpui](https://github.com/zed-industries/zed) app that scans a drive or folder, shows folder sizes in
macOS Finder-style columns, and lets you remove what you don't need.

```
bun tools/dev.ts run             # pick a drive / folder in the app
bun tools/dev.ts run D:\         # start scanning a path right away
```

## Using it

- Each column lists a folder's contents; the amber fill behind a row shows its share of the parent.
- **Keyboard:**

  | Key | Action |
  |---|---|
  | Up / Down | move within the column |
  | Home / End | first / last row |
  | PageUp / PageDown | move one page |
  | Ctrl+PageUp / Ctrl+PageDown (Cmd on macOS) | first / last row |
  | Right / Left | open a folder / back to the previous column |
  | Backspace | show the parent folder as the first column |
  | Space | mark or unmark for removal |
  | Enter | show in Explorer (start screen: open the chosen drive) |
  | Del | move to the Recycle Bin (asks first) |
  | Shift+Del | delete permanently (asks first) |
  | Ctrl+S (Cmd+S on macOS) | next sort order for the focused column: size, name, date modified |
  | Esc | close a dialog, menu or panel |
  | F12 | layout inspector (development aid) |

- **Sorting:** each folder keeps its own order. Click a column header, or press Ctrl+S / Cmd+S on the focused column, to cycle size (largest first) -> name -> date modified (newest first).
- **Mouse:** click to select, double-click a folder to make it the first column (double-click a file to open it),
  right-click for a menu. The path in the title bar jumps back to any parent.
- **Marked for removal** (right panel) collects items so you can review the total and remove them together.

## Safety

- Scanning only reads the disk. Symlinks/junctions are not followed.
- Every removal asks for confirmation first. The default is the Recycle Bin; permanent delete is opt-in.
- System and profile folders (`C:\Windows`, `Program Files`, `C:\Users\<name>`, drive roots, ...) get an extra warning and need an explicit tick.
- After deleting, sizes are updated in place; use **Rescan** on a folder to refresh it from disk.

## Layout

- `src/` is the app: scanner, tree, deletion, screens, window chrome, end-to-end tests (`src/e2e.rs`).
- `../Core/ui-kit-gpui/` is the reusable gpui kit (repository `../Core`), also used by `../Audio` and `../TaskManager`: `theme` (palette, scales, fonts), `widgets`, `icons`, `motion`, `inspect`. `../Core/docs/ui-ux.md` is the UI/UX baseline, and `../Core/docs/testing.md` covers end-to-end testing.
- `bun tools/dev.ts shot --out shot.png --keys Down,Right -- D:\` builds, launches the app, sends keys and saves its window as a PNG (Windows, needs bun). The window needs no focus.

## Build and test

```
bun tools/dev.ts build
bun tools/dev.ts lint
bun tools/dev.ts test             # debug build required; see ../Core/docs/testing.md
bun tools/dev.ts release          # size-tuned release build
bun tools/build-check.ts          # line limit, format, lint, one shared build
```

The end-to-end tests drive the real view in gpui's test context with a fake file-operations object, so they never touch the disk or the Recycle Bin. The screenshot test is ignored on Windows, where gpui has no headless renderer at the pinned revision.
