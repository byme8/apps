# gpui port: contract for G1-G5

Working note for the parallel tasks. Build and run from `experiments/gpui`:
`cargo build --release`, then `target/release/disk_cleanup_gpui.exe <path>`. gpui rev and API: see `Cargo.toml`
and the zed checkout at that rev (`crates/gpui/src`, `crates/gpui/examples`).

## Files and owners

| File | Owner | Do not edit unless you own it |
|---|---|---|
| `main.rs`, `app.rs`, `state.rs`, `theme.rs`, `kit/*`, `Cargo.toml` | G0 | Need a change? Note it in your reply, do not edit |
| `columns.rs` | G1 | Column browser |
| `screens.rs`, `dialogs.rs` | G2 | Start screen, scan progress, status bar with delete progress; confirmation dialog, error list |
| `chrome.rs`, `inspector.rs` | G3 | Title bar (path segments, Scan another, Rescan, window buttons), resize edges, window outline; inspector panel |
| `devtools.rs` | G5 | F12 layout inspector overlay |
| tests | G4 | |

Each owned file has a `#[derive(Default)] pub struct XxxUi {}` that `DiskView` holds as `view.columns`,
`view.screens`, `view.dialogs`, `view.chrome`, `view.inspector`, `view.devtools`. Put your file's own UI state
there (scroll handles, highlight tweens, inspector width, hover memory). Keep the render function signatures:

```rust
columns::render(view: &mut DiskView, window: &mut Window, cx: &mut Context<DiskView>) -> AnyElement
screens::welcome(..) / screens::scanning(..) / screens::status_bar(..) -> AnyElement
dialogs::render(..) -> AnyElement            // overlay; return an empty div when nothing is open
chrome::title_bar(..) / chrome::window_edges(..) -> AnyElement
inspector::render(..) -> AnyElement
devtools::overlay(..) -> AnyElement          // drawn last, above everything
```

Root layout (`app.rs`): title bar, then a flex row holding the screen body (results: `columns` (flex_1) +
`inspector` (fixed width)) faded by `state.screen_fade()`, then the status bar, then dialogs, window edges and
devtools as later children of a `relative()` root, so `absolute()` overlays cover the window.
`app::placeholder` exists only for the stubs; delete its use when you replace a stub.

## State API (`state.rs`, `AppState` at `view.state`)

Read freely: `tree: Option<Tree>`, `view_root`, `selection` (`selection[i]` = selected entry of column `i`;
the last is focused), `marked`, `mark_times`, `scan: Option<ScanJob>` (`path`, `target`, `progress`
atomics, `started`), `delete_view: Option<DeleteView>`, `pending_delete: Option<PendingDelete>`
(`items`, `permanent`, `confirm_risky`), `freed`, `errors`, `show_errors`, `status`, `scan_cancelled`,
`drives`, `welcome_focus`, `columns: Vec<Presence<NodeId>>` (already synced each frame with
`COLUMN_TIMING`), `now` (seconds, same clock as `view.now()`), `dev_view`.

Derived: `current_screen()`, `screen_fade()`, `busy()`, `focused()`, `target()` (focused or view root),
`focus_col()`, `column_parent(col)`, `column_parents()`, `children(folder)` (display order, cached sort),
`sort_mode(folder)` + `SortMode::{label, describe, next}`, `mark_progress(id)` (0..1 eased), `marked_sorted()`,
`marked_total()`, `pending_total()`, `pending_risky()`, `can_confirm()`, `result_alpha()`,
`progress_opacity()`, `DeleteView::shown(now) -> (fraction, bytes)`.

Column identity: column `i` lists the children of `columns[i].key` (the `Presence` key is the column's folder).
Only live columns (`columns[i].live()`, i.e. `closed.is_none()`) take input; a closing column renders from its key and
ignores clicks. `column_parent(col)` indexes `selection`, so call it only for `focus_col()` or a live column
index; for anything else use `columns[i].key`. `children(folder)` panics when `tree` is `None`; call it only
on the results screen.

Error list: render it only when `show_errors && !errors.is_empty()`. `ClearErrors` empties the list and sets
`show_errors = false`. Escape closes the list (after the confirmation dialog, if open); this is intended,
ui-ux.md section 8 "Escape cancels a dialog".

Start-up fade: `AppState::new` starts the first screen fading in at `now = 0` (the `DiskView` clock), as the
egui app does; `AppState::with_tree` starts already faded in, so tests see full opacity at once.

Write only these: `page_rows` (G1 keeps it = rows visible in the focused column), `scroll_to_focus`
(G1 takes it with `std::mem::take` and scrolls the focused row and column into view), `welcome_focus`
(G2 on pointer hover; spec: hover gives focus).

Timing constants: `COLUMN_TIMING`, `MARK_TIME`, `SCREEN_TIME`, `FOCUS_TIME`, `HIGHLIGHT_TIME`, `METER_TIME`,
`DELETE_PROGRESS_TIME`, `DELETE_HANDOFF_TIME`. If you animate locally (row highlight, inspector meter, drive
arrow), use `kit::motion::Tween` against `view.now()` and call `window.request_animation_frame()` while
it moves. The root already requests frames while `state.tick` reports motion (screen fade, marks,
columns, delete progress).

## Actions

Mouse handlers call `view.dispatch(Action::..., cx)` inside `cx.listener(...)`. It applies the action,
copies any requested text to the clipboard, starts job polling if needed and notifies.

`Action`: `Select { col, id }`, `Open(id)`, `Reveal(id)`, `CopyPath(id)`, `ToggleMark(id)`,
`FocusHere(id)` (double-click a folder), `GoTo(id)` (path segment, marked-list row), `Rescan(id)`,
`RescanAll`, `Delete(items, permanent)` (opens the confirmation), `CycleSort { folder, reveal_focus: false }`
(header click), `ClearMarked`, `Scan(path)`, `CancelScan`, `ConfirmDelete`, `CancelDelete`,
`SetPermanent(bool)`, `SetConfirmRisky(bool)`, `ShowErrors(bool)`, `ClearErrors`.

`apply` guards, so callers need not repeat them (but still draw the control disabled, as egui does):
- while `busy()`: `Delete`, `ConfirmDelete`, `Rescan`, `RescanAll`, `Scan` are ignored (`Action::needs_idle`);
- while `pending_delete.is_some()`: everything except `ConfirmDelete`, `CancelDelete`, `SetPermanent`,
  `SetConfirmRisky` is ignored (`Action::is_dialog`);
- an action carrying a `NodeId` that is not `tree.is_alive` is ignored (`Action::node_ids`).

Confirmation dialog (G2): the full-window backdrop must call `.occlude()` so nothing behind it gets hover or
clicks, and a click on the backdrop (outside the dialog card) dispatches `Action::CancelDelete`
(ui-ux.md: "Escape or clicking outside cancels"). The card itself must stop that click from reaching the
backdrop (give it its own `.id()` + `.occlude()` or `.on_mouse_down(.., |_, _, cx| cx.stop_propagation())`).

Popups (row context menu, Scan another menu): when one opens, set
`view.close_popup = Some(|v: &mut DiskView| v.columns.menu = None)` (any non-capturing `fn(&mut DiskView)`);
set it back to `None` when the popup closes another way. Escape runs and clears it first and only falls
through to the dialog/error-list logic when no popup is registered.

Other view methods: `view.pick_folder(cx)` ("Choose a folder..." via the native dialog),
`view.scan(path, cx)`, `view.accept_welcome(cx)`.

Keys are already bound in `app.rs` (context `DiskCleanup`, `ctrl-`, `cmd-` on macOS; `secondary-` panics in `KeyBinding::new` at this rev) and handled by
the root: Up/Down/Home/End/PageUp/PageDown/Ctrl+PageUp/Ctrl+PageDown, Right, Left, Backspace, Space,
Enter, Del, Shift+Del, Ctrl+S, Escape (cancels the confirmation, else closes the error list), F12
(cycles `state.dev_view`), start-screen Up/Down/Home/End/Right/Enter. While `pending_delete` is set, all
navigation keys are ignored. Do not bind the same keys again; Enter never confirms the dialog.

## Kit and theme

`theme`: colour tokens (`CANVAS` ... `FREED`, `ICON_FOLDER`, `ICON_FILE`), fill strengths (`BAR_REST`,
`BAR_FOCUSED`, `BAR_MARKED`, `DRIVE_REST`, `DRIVE_FOCUSED`, `WINDOW_OUTLINE`), `text::*` sizes,
`REGULAR`/`STRONG` weights, `space::*`, `radius::*`, `layout::*` (every metric from section 2/5),
`tint(color, alpha)`, `lerp(a, b, t)` (accent to danger on mark), `split_size`, `size_color`,
`fonts(cx).body` (Bahnschrift, else Segoe UI; set on the root) and `fonts(cx).icons` (Phosphor; set
`.font_family(...)` on an icon glyph element, codepoints as in `crates/ui-kit/src/widgets.rs` `glyph`).

`kit::widgets`: `meter(frac, color)` (4 high, full width of its parent), `ValueUnit::size(text, color)`
(number + 24-pt unit slot, a child element), `big_value(text, number_size, unit_size)`,
`primary_button(id, label, fill, enabled)`, `button(id, label, enabled)`,
`shortcut_button(id, label, key, enabled)` (full width, 32 high), `quiet_button(id, label, enabled)`,
`key_legend(&[(key, meaning)])` (rows 15 high, 3 apart, as egui), `tip(text)` for `.tooltip(widgets::tip("..."))`
(the `Tip` view), `labelled(el, label)` (AccessKit button role + label) and `labelled_as(el, role, label)`.
Buttons return `Stateful<Div>`: add `.on_click(cx.listener(..))` only when
enabled.

`kit::icons` (16x16 painted boxes, centred on their slot): `folder()`, `file()`, `check_badge(fill)`,
`chevron(color)`, `enter_arrow(color)`.

Phosphor glyphs: the egui kit shifts the icon font down by 0.1 x font size (`y_offset_factor: 0.1`,
`crates/ui-kit/src/theme.rs:215`). gpui has no per-font tweak, so use `kit::icons::glyph(code, size, color, cx)`,
which sets the icon family, size and line height and offsets the glyph by `GLYPH_BASELINE_SHIFT * size`.

`big_value`: taffy has no text baselines (`items_baseline` aligns box bottoms), so the number and unit share
one line box (number size x 1.618, gpui's default) and the unit is moved down by the difference of gpui's
baseline offsets, `(line + ascent - |descent|) / 2` (gpui's font-metric descent is negative on Windows,
the painting line layout's is positive), from the body font metrics `theme::install` measures
(`theme::body_metrics`, `theme::baseline_from_top`).

`kit::motion`: `ease` (cubic-out), `Timing`, `Presence` + `sync`, `Tween` (`new`, `set`, `value`, `moving`,
`settles_at`, `target`) with the egui kit's semantics.

Formatting: `crate::ops::{format_size, format_count}`. Dates: `chrono` is a dependency (inspector
"Modified" as `%Y-%m-%d %H:%M`).

## Layout inspector registry (`kit::inspect`)

G1, G2, G3 wrap each element worth inspecting (column, header, row list, screen, card, dialog, title bar,
path, inspector sections) while rendering:

```rust
use crate::kit::inspect::InspectExt;
div()...child(..).inspect_as("column 2")      // or kit::inspect::named("column 2", element)
```

The wrapper returns an `Inspect` element (an `IntoElement`, so it goes straight into `.child(..)`; call it
last, after all style and listener calls). It adds no layout node: its bounds are the wrapped element's. In
prepaint it records an `InspectEntry { name, bounds, clip, depth, parent }`, where `clip` is the content mask
in force (the ancestors' overflow clip), `depth` counts inspected ancestors and `parent` is the index of the
nearest inspected ancestor in the same list. `app.rs` registers `"window"` (depth 0) and `"body"`.
Recording runs while `state.dev_view != Off` or `UI_KIT_INSPECT_REPORT` is set; the root calls
`inspect::begin_frame` each render. `AppState::new` reads the start-up `dev_view` from `UI_KIT_INSPECT`
(`off`/`structure`/`issues`, `DevView::from_env`).

Layers: a dialog card, its backdrop and every popup menu (G2 dialogs and error list, G1 row context menu, G3
Scan another menu) register with `.inspect_as("dialog").layer()`. The entry gets `layer: true`, and it and all
its descendants carry `layer_root: Some(index of that entry)`; G5 counts an overlap between entries with
different `layer_root` as layering, not a defect.

Marks: a region painted inside a `canvas` (no element of its own) is recorded from its prepaint closure
(not paint: the parent stack is empty by then) with `kit::inspect::mark(window, cx, "name", bounds)`. The entry
has `mark: true` and sits under the innermost inspected element being prepainted.

G5 reads `kit::inspect::entries(cx)` inside the paint closure of a `canvas` in `devtools::overlay` (the overlay
is the root's last child, so every other element has been prepainted by then and the list is this frame's).
Siblings are entries with the same `parent`; an element is clipped where `bounds` is not inside `clip`.

## ui-ux.md sections to match (`crates/ui-kit/docs/ui-ux.md`)

| Task | Sections |
|---|---|
| G1 | 2 (column 304, header 34, rows 26), 3 fill strengths, 4 row type and unit slot, 5 row inset and radii, 6 "Column and row" incl. AccessKit, 7 column open/close/content, row highlight, mark; 8 mouse |
| G2 | 2 centred screens, status bar; 4 screen title, big value (scanning); 6 "Start screen and drive card", "Status bar", "Confirmation dialog", "Meter", "Buttons"; 7 delete progress, handoff, screen change, dialog; 9 words |
| G3 | 2 title bar, inspector; 6 "Title bar", "Path", "Value with unit", "Meter", "Buttons", "Key legend"; 7 inspector meter, mark list fade; 8 mouse on path segments; 9 words |
| G5 | 6 "Layout inspector"; 8 F12 |

## Window chrome (G3)

The native caption is hidden (`TitlebarOptions::appears_transparent`), and on Windows gpui hit-tests
`.window_control_area(WindowControlArea::{Drag, Min, Max, Close})` itself: Drag gives native move,
double-click maximize and Snap; Min/Max/Close make the OS run the button (Snap layouts on Max).
Native resize borders come from the same hit test, so `window_edges` only needs the 1 px
`LINE_STRONG` 60% outline when `!window.is_maximized()` (plus `window.start_window_resize(edge)` grips for
platforms that need them). A Drag area under a clickable child: give the child its own `.id()` and
`.on_click`, and keep it out of the Drag div or put a non-drag area on it.
