# Disk Cleanup

A small Rust + egui app that scans a drive or folder, shows folder sizes in
macOS Finder-style columns, and lets you remove what you don't need.

```
cargo run --release              # pick a drive / folder in the app
cargo run --release -- D:\       # start scanning a path right away
```

## Using it

- Each column lists a folder's contents sorted by size; the amber fill behind a row shows its share of the parent.
- **Keyboard:** ↑/↓ move, → open folder, ← back, Home/End, Space mark, Enter show in Explorer,
  Del move to Recycle Bin, Shift+Del delete permanently, Backspace go one folder up.
- **Mouse:** click to select, double-click a folder to make it the first column (double-click a file to open it),
  right-click for a menu. The path in the title bar jumps back to any parent.
- **Marked for removal** (right panel) collects items so you can review the total and remove them together.

## Safety

- Scanning only reads the disk. Symlinks/junctions are not followed.
- Every removal asks for confirmation first. The default is the Recycle Bin; permanent delete is opt-in.
- System and profile folders (`C:\Windows`, `Program Files`, `C:\Users\<name>`, drive roots, …) get an extra warning and need an explicit tick.
- After deleting, sizes are updated in place; use **Rescan** on a folder to refresh it from disk.

## Layout

- `src/` is the app: scanner, tree, deletion, screens.
- `crates/ui-kit/` is a reusable egui kit: `theme` (palette and fonts), `chrome` (custom title bar, resize edges), `widgets`, `motion`.
- `bun crates/ui-kit/tools/shot.ts --out shot.png --keys Down,Right -- target/debug/disk_cleanup.exe D:\` launches the app, sends keys and saves its window as a PNG. The window needs no focus.
