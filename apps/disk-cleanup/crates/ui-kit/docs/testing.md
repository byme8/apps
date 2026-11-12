# End-to-end UI tests for apps on the kit

Tested with egui / eframe / egui_kittest 0.37.0. Reference: Disk Cleanup, `tests/e2e.rs`.

## Setup

- Add the harness as a dev-dependency only, at the same version as eframe:
  `egui_kittest = { version = "0.37.0", features = ["eframe", "snapshot", "wgpu"] }`
- Give the package a lib target: `src/lib.rs` declares the modules, `main.rs` imports the app from it. Tests go in `tests/e2e.rs`, snapshots in `tests/snapshots/`.
- Ignore `*.new.png`, `*.diff.png`, `*.old.png` in `tests/snapshots/`.
- Build the harness with a fixed size:
  `Harness::builder().with_size([1000.0, 600.0]).build_eframe(|cc| App::with_state(cc, ..))`

## Seams the app must have

- A constructor that opens on the screen under test from in-memory data. It must not list drives, scan, or read settings.
- Every side effect behind a trait object held by the app (`Arc<dyn FileOps>`): delete, open, reveal, file dialogs, clipboard if asserted. Production passes the real one.
- All animation time from `ctx.input(|i| i.time)`. Never `Instant::now()` on a path a test drives.
- An AccessKit node on everything painted by hand that a user acts on:
  `resp.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, true, checked, name))`, and
  `ctx.accesskit_node_builder(resp.id, |n| n.set_selected(selected))` for selection.
  A bare `ui.interact` gets an unnamed node with no role, and `allocate_exact_size(.., Sense::hover())` gets none; role-and-label queries find neither. Build names inside the closure so nothing is allocated when AccessKit is off.

## Patterns

- Assert through the accessibility tree, not app fields: `get_by_role_and_label`, `query_all_by_role`, node `is_selected()`, `toggled()`, `rect()`.
- Use role-and-label queries. `get_by_label` panics when the same text appears twice (a row and the inspector title).
- Row order: collect the row nodes, group by left edge, sort by top.
- After input call `harness.run()`. Each queued event gets its own frame; each frame advances the clock 0.25 s.
- `run()` panics when the UI is still repainting after 4 steps (it steps on for diagnostics first, so state keeps advancing). While a job is in flight use `step()`.
- Background work: make the fake block on a channel. Assert the in-progress state, send a permit, then step until the result label appears, with a bounded loop.
- Shortcuts: `key_press_modifiers(Modifiers::COMMAND, Key::S)`.
- Every test carries a `TEST_POINT:` comment saying why it exists.

## Snapshots

- One image per screen state that behaviour tests cannot see (painted bars, icons, colours). Keep it small.
- Record with `UPDATE_SNAPSHOTS=1 cargo test --test e2e`, then open the PNG and compare it with `docs/img/` before staging.
- Keep the default threshold (0.6) and `max_failed_pixels = 0`. Raise neither to make a font or layout difference pass.
- Gate a snapshot to the OS it was recorded on while the typeface comes from the system.
- Keep clocks, local dates, real paths and drive sizes out of the image.

## What not to test here

- The real Recycle Bin, Explorer/Finder, native file dialogs, real drives.
- Window chrome behaviour (drag, resize, maximize): the harness has no window.
- Scanner and tree logic: unit tests cover them faster.
- Exact pixel positions in behaviour tests; that is the snapshot's job.

## Pitfalls found

- The harness panics on an input widget without an accessible name, and on a character no font can draw.
- A page-size or layout assertion depends on the window size and the font; choose a size where the result is not near a boundary.
- Only laid-out rows have nodes; scroll (or page) before querying a far row.
- The harness reports the OS as Nix by default; shortcut text follows it.
- `debug_open_snapshot` and `KITTEST_RECORD=open` launch a viewer. Do not use them in committed tests.
