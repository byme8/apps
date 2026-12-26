# End-to-end UI tests for apps on the kit

Tested with gpui at zed rev `498af674` (`gpui` with the `test-support` feature, dev-dependency only). Reference: Clean, `src/e2e.rs` (tests are `#[gpui::test]` in a module of the app crate, not in `tests/`, because the app is a binary crate with no lib target).

The kit's own behaviour tests live in `ui-kit-gpui/tests/` and share one palette set up in `tests/common/`.

## What works

- Real rendering of the real view in a `VisualTestContext`: layout, hit testing, keystrokes, clicks, tooltips, animation clocks. `cx.simulate_keystrokes("down right")`, `simulate_click(point, Modifiers::none())`, `executor().advance_clock(d)`, `run_until_parked()`.
- Finding controls: `div().debug_selector(|| "name".into())` and `cx.debug_bounds("name")` return the laid-out bounds; click `bounds.center()`. Assert the bounds are inside the window, so an off-screen control fails the test.
- Layout facts from the kit's inspect registry (`inspect::entries`), with `dev_view` switched on for one frame.
- `#[gpui::test(iterations = N)]` re-runs a test with a different seeded scheduler order each time; use it where background jobs, poll ticks and keystrokes interleave.

## What does not

- There is no AccessKit tree to query in tests, so there are no role and label queries. The role and label annotations in the code are not exercised by any test.
- Text cannot be read back from the rendered tree. Assert wording from state (the status string, counts) and assert only presence on screen (a selector exists exactly when the state says it should).
- No headless pixels on Windows: `gpui_platform::current_headless_renderer()` is `Ok(None)` at this rev, so a screenshot test is `#[ignore]`d there and only macOS (Metal) and Linux (wgpu) produce images.
- `debug_selector` is a no-op in release builds, so the tests need a debug build. `src/e2e.rs` carries `#[cfg(not(debug_assertions))] compile_error!(...)` so `cargo test --release` fails with the reason instead of with missing selectors.

## Seams the app needs

- A constructor that opens on the screen under test from in-memory data (`AppState::with_tree(tree, ops)`); no drive listing, scanning or settings reads.
- Every side effect behind `Arc<dyn FileOps>` (delete, open, reveal). Production passes the real one; tests pass a fake that records calls.
- A swappable job spawner (`state.spawn_delete`): the test supplies either the gpui executor or real threads it joins itself.
- All animation time from the view's own clock, advanced with `advance_clock`; never `Instant::now()` on a path a test drives.
- Process environment isolated once per test binary (`UI_KIT_INSPECT`, `UI_KIT_INSPECT_REPORT` removed), so a developer's shell cannot change what is rendered.

## Patterns

- A thin `App` wrapper over `VisualTestContext` and the view with `press(keys)`, `click_button(selector)`, `advance(d)`, `settle()`, and read helpers (`columns()`, `selection()`, `marked()`). Tests read like the user's actions.
- Background work: the fake blocks on a channel. The test asserts the in-progress state, sends a permit, advances the clock, and repeats; a bounded `recv_timeout` stops a stuck job from hanging the run.
- Compare the rendered state with the model both ways: a progress label is on screen if and only if the state says there is progress.
- Every test carries a `TEST_POINT:` comment saying why it exists.
- Snapshot test: per-channel tolerance (8) and a small pixel budget (200) because glyph rasterisation differs slightly between machines; the candidate image goes to the OS temp directory, never into the repository, until a person has looked at it.

## Headless snapshots

Run `bun tools/dev.ts snapshot` in an app folder. It draws the app's scenes and compares them with the baselines in `snapshots/<platform>/`. A baseline is a lossless webp plus a text file with the layout. On macOS, no window opens. On Windows, the app opens in the background and is captured.

- The scenes are listed in the app's `tools/snapshots.ts`.
- Pass `--update` to renew the baselines. Have a look at every changed picture before you stage it.
- A picture passes while at most 0.05% of its pixels differ. So, a very small change can go unnoticed.
- If a test measures real text, use `snapshot_harness::text_system()`. You can find an example in Harness, in `src/e2e/layout.rs`.
- Run Harness headless with `HOME` and `HARNESS_DATA_DIR` in a temp folder, and `CARGO_HOME` and `RUSTUP_HOME` pointing at the real ones.
- A scene's steps are `press`, `hover`, `drag`, `drop`, `type` and `key`; `src/snapshot_harness/input.rs` in the kit reads them.
- A scene without a baseline fails; its picture is in the `a-snapshots-*` folder that the command prints.
- The kit's tests: `cargo test -p ui-kit-gpui`.

## What not to test here

- The real Recycle Bin, Explorer/Finder, native file dialogs, real drives.
- Scanner and tree logic: unit tests cover them faster.

## Quirks found at this rev

- `KeyBinding::new("secondary-...")` panics; bind `cmd-` on macOS and `ctrl-` elsewhere explicitly (`src/app.rs`, `bind_keys`).
- A debug build panics with "hover style already set" when `.hover(..)` is applied twice to one element, which can happen when a helper and its caller both add one. Apply it once, at the outermost builder.
- gpui's font-metric descent is negative on Windows (DirectWrite) while the line layout's is positive. Code that centres or aligns text by metrics (`big_value`, `theme::baseline_from_top`) must use the sign convention of the API it calls; a test that compares text positions can pass on one OS and shift by the descent on another.
- The theme palette is process-wide (`OnceLock`): every test calls `theme::install`, the first wins, and a different palette fails a `debug_assert!`. Use one palette in a test binary.
