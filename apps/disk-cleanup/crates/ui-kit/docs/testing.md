# End-to-end UI tests for apps on the kit

The egui sections are tested with egui / eframe / egui_kittest 0.37.0. Disk Cleanup was the reference until it moved to gpui; its egui tests are in git history (commit `6fe0693`, `tests/e2e.rs`). The gpui section is at the end.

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

## gpui

Tested with gpui at zed rev `498af674` (`gpui` with the `test-support` feature, dev-dependency only). Reference: Disk Cleanup, `src/e2e.rs` (tests are `#[gpui::test]` in a module of the app crate, not in `tests/`, because the app is a binary crate with no lib target).

### What works

- Real rendering of the real view in a `VisualTestContext`: layout, hit testing, keystrokes, clicks, tooltips, animation clocks. `cx.simulate_keystrokes("down right")`, `simulate_click(point, Modifiers::none())`, `executor().advance_clock(d)`, `run_until_parked()`.
- Finding controls: `div().debug_selector(|| "name".into())` and `cx.debug_bounds("name")` return the laid-out bounds; click `bounds.center()`. Assert the bounds are inside the window, so an off-screen control fails the test.
- Layout facts from the kit's inspect registry (`inspect::entries`), with `dev_view` switched on for one frame.
- `#[gpui::test(iterations = N)]` re-runs a test with a different seeded scheduler order each time; use it where background jobs, poll ticks and keystrokes interleave.

### What does not

- There is no AccessKit tree to query in tests; role and label queries from the egui harness have no equivalent. The role and label annotations in the code are not exercised by any test.
- Text cannot be read back from the rendered tree. Assert wording from state (the status string, counts) and assert only presence on screen (a selector exists exactly when the state says it should).
- No headless pixels on Windows: `gpui_platform::current_headless_renderer()` is `Ok(None)` at this rev, so a screenshot test is `#[ignore]`d there and only macOS (Metal) and Linux (wgpu) produce images.
- `debug_selector` is a no-op in release builds, so the tests need a debug build. `src/e2e.rs` carries `#[cfg(not(debug_assertions))] compile_error!(...)` so `cargo test --release` fails with the reason instead of with missing selectors.

### Seams the app needs

- A constructor that opens on the screen under test from in-memory data (`AppState::with_tree(tree, ops)`); no drive listing, scanning or settings reads.
- Every side effect behind `Arc<dyn FileOps>` (delete, open, reveal). Production passes the real one; tests pass a fake that records calls.
- A swappable job spawner (`state.spawn_delete`): the test supplies either the gpui executor or real threads it joins itself.
- All animation time from the view's own clock, advanced with `advance_clock`; never `Instant::now()` on a path a test drives.
- Process environment isolated once per test binary (`UI_KIT_INSPECT`, `UI_KIT_INSPECT_REPORT` removed), so a developer's shell cannot change what is rendered.

### Patterns

- A thin `App` wrapper over `VisualTestContext` and the view with `press(keys)`, `click_button(selector)`, `advance(d)`, `settle()`, and read helpers (`columns()`, `selection()`, `marked()`). Tests read like the user's actions.
- Background work: the fake blocks on a channel. The test asserts the in-progress state, sends a permit, advances the clock, and repeats; a bounded `recv_timeout` stops a stuck job from hanging the run.
- Compare the rendered state with the model both ways: a progress label is on screen if and only if the state says there is progress.
- Every test carries a `TEST_POINT:` comment saying why it exists.
- Snapshot test: per-channel tolerance (8) and a small pixel budget (200) because glyph rasterisation differs slightly between machines; the candidate image goes to the OS temp directory, never into the repository, until a person has looked at it.

### Quirks found at this rev

- `KeyBinding::new("secondary-...")` panics; bind `cmd-` on macOS and `ctrl-` elsewhere explicitly (`src/app.rs`, `bind_keys`).
- A debug build panics with "hover style already set" when `.hover(..)` is applied twice to one element, which can happen when a helper and its caller both add one. Apply it once, at the outermost builder.
- gpui's font-metric descent is negative on Windows (DirectWrite) while the line layout's is positive. Code that centres or aligns text by metrics (`big_value`, `theme::baseline_from_top`) must use the sign convention of the API it calls; a test that compares text positions can pass on one OS and shift by the descent on another.
- The theme palette is process-wide (`OnceLock`): every test calls `theme::install`, the first wins, and a different palette fails a `debug_assert!`. Use one palette in a test binary.
