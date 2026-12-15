# Stage 01: Process tree

status: deferred

## Goal

The project is created, and the app opens a window with the kit's title bar, a left navigation rail with one item (Processes), and a live tree of every running process. The tree shows Name, PID, Started, CPU, Memory and Disk, can be sorted by any column, can be walked by keyboard and mouse, and refreshes at a speed chosen in the title bar. The speed and the sort survive a restart in `settings.json` beside the executable. To observe it, run the app: the tree updates every second, and starting `notepad.exe` makes a `notepad.exe` row appear under `explorer.exe` within one refresh.

## Context

Task Manager is a new Windows desktop app that replaces Windows Task Manager for everyday use. Its main feature, added in the next stage, is pinned groups: named regular expressions whose matching processes stay together above the list. This stage builds what the groups stand on: sampling, the process tree, the table, and the window.

The interface is built on **ui-kit-gpui** (the "kit"), a Rust crate in this workspace at `crates/ui-kit-gpui`. It is built on gpui, the UI framework of the Zed editor. The kit provides:

- the theme: a palette of sixteen colour roles, type, spacing and radius scales, the Bahnschrift font, and Phosphor icons
- the client-drawn title bar with minimize, maximize and close
- buttons, an icon button, a text field, a context menu, confirmation dialog parts, a meter, a key legend
- motion helpers, and a column header and row built for Disk Cleanup's file columns: one name, one size, one share bar

The kit's document `docs/ui-ux.md` (the "baseline") records the interface's exact values. Its principles bind this app:

- the app shows numbers only, with no bars, by the user's decision (the kit's own principle of drawing a quantity that matters as a bar does not apply here)
- one hue per meaning: accent means amount, danger means removal or warning, success means space recovered; selection and hover are neutrals
- keyboard first, and every action also reachable by mouse
- the title bar carries global actions, and there is no separate toolbar
- something moves only because the person acted
- destructive actions are always confirmed

## Starting Point

None beyond the current system. `apps/task-manager` is empty, and it is not a git repository.

The kit today, which this stage reads and extends:

- `chrome::title_bar` takes the app's title-bar content and adds the window buttons. It draws a 42-high bar with content inset 14 from the left and three 46-wide window buttons.
- `columns::header` and `columns::row` draw one 34-high header and one 26-high row from plain values: name, size text, share fraction, flags and a highlight offset. They do not support several numeric columns or tree indentation.
- `widgets::ValueUnit` draws a right-aligned number next to a unit in a per-column unit slot (24 points by default, 0 for PID and Started, 32 for Disk), with a 5-point gap between number and unit. `theme::size_color` picks the brightness of a size by its magnitude.
- `menu::ContextMenu` opens a menu of `MenuItem` rows at a point. Items have a label, a disabled state and submenus, and no check mark.

Disk Cleanup's `Cargo.toml` pins gpui and gpui_platform from `https://github.com/zed-industries/zed` at rev `498af674abe1f054869a4d77b5a96ed8a3f12008`, and uses `sysinfo` 0.39.6.

## Constraints

- **Kit boundary.** Look-and-feel another app could use goes in the kit. That includes the multi-column table with tree rows, the navigation rail, and the menu-item check mark. Task Manager's screens stay in `apps/task-manager/src`.
- **Kit changes are additive.** Disk Cleanup and Audio (the other apps on the kit) must build and look exactly as before. Add new components and new optional fields only. Change no existing value or default.
- **Every kit change updates the baseline in the same change.** `docs/ui-ux.md`:
  - a new component gets its own entry in section 6, marked "kit"
  - it is added to the "What is in the kit" list in section 11
  - every value written there is copied from the code
  - the version and date on the document's first line are bumped
- **Windows only.** The window is client-decorated through the kit.
- **The kit's open questions stay open.** Its section 12 lists undecided matters, among them text sitting high in Bahnschrift and row density. Raise them if they come up; do not decide them silently.
- **Out of this stage:**
  - groups, process actions, the filter, GPU and Network columns, the Performance view
  - executable icons
  - remembering the window size, and remembering collapsed rows between runs

## Behavioral Details

### Project and theme

- A Rust 2024 binary crate named `task_manager` in `apps/task-manager`.
- It depends on the kit as a workspace dependency (`ui-kit-gpui.workspace = true`, kit at `crates/ui-kit-gpui`), and on gpui and gpui_platform from the root `[workspace.dependencies]`.
- The window title, shown by Windows in the taskbar, is "Task Manager".
- Before the first window opens, the app installs the kit theme with Disk Cleanup's palette and the body fonts Bahnschrift, then Segoe UI:

| Role | Value | Role | Value |
|---|---|---|---|
| canvas | #18161F | text | #D8D5E3 |
| panel | #1F1D29 | text_dim | #9590A6 |
| raised | #2C2938 | text_strong | #F5F3FA |
| raised_hover | #383447 | accent | #FF9A2E |
| line | #322F40 | danger | #F2508A |
| line_strong | #7668B8 | danger_text | #FAB4CB |
| select | #3D3655 | success | #63C788 |
| icon | #7C7696 | icon_dim | #6B6582 |

### Window layout

| Region | Size | Content |
|---|---|---|
| Window | 1300 x 800 default, 700 x 400 minimum | |
| Title bar (kit) | 36 high | Left: "Task Manager" in strong 13.5. Right, before the window buttons: the update-speed button |
| Navigation rail (new kit component) | 52 wide, full height under the title bar | `panel` fill, 1-point `line` on its right edge. One 44 x 40 item per view, 6 from the top, glyph at 17. This stage has one item, Processes, with a list glyph |
| Content | the rest | The process table |
| Status bar | one text row, 14 x 3 padding, on `canvas`, 1-point `line` above it | Left: the last event or the paused state. Right: totals |

How a rail item looks in each state:

| State | Look |
|---|---|
| Resting | glyph in `text_dim` |
| Hover | `raised_hover` fill, glyph in `text_strong` |
| Current view | `select` fill, glyph in `text_strong` |

Every rail item has a tooltip naming the view and its key ("Processes  Ctrl+1"), and role tab with the view's name as label. The rail never uses accent, because accent means amount.

### Sampling

- A sampler runs off the UI thread. At each tick it reads every process and hands the UI one complete snapshot, which replaces the previous one in a single frame.
- The table never shows a half-updated sample. Values jump to their new numbers with no tween, because nothing animates on its own.
- A process's **identity** is its PID plus its start time. Windows reuses PIDs, so a PID alone is not an identity. Everything that follows a process across samples uses the identity: selection, collapsed state, and later the groups.
- PID 0, "System Idle Process", is left out.

| Field | Meaning | When it cannot be read |
|---|---|---|
| Name | Image name with extension, as Windows reports it (`rustc.exe`; `System` and `Registry` have none) | always available |
| PID | decimal | always available |
| Start time | when the process was created, already part of its identity | `—` |
| Parent | parent PID | treated as no parent |
| CPU | share of the whole machine since the previous sample: 100% means every logical processor busy for the whole interval | `—` |
| Memory | private working set, the figure Windows Task Manager's Memory column shows | `—` |
| Disk | read plus write bytes per second since the previous sample, for all I/O the process did | `—` |
| Executable path, command line | read now for later stages | empty; later stages show them as not available |

- In a process's first sample, CPU and Disk show 0, because there is no earlier sample to compare against.
- Protected processes, such as `System`, `Registry`, `csrss.exe` and anti-malware services, may deny some fields to an unelevated user. Those cells show `—` in `text_dim`, and the row stays.

### Update speed

| Speed | Interval |
|---|---|
| High | 0.5 s |
| Normal (default) | 1 s |
| Low | 4 s |
| Paused | no sampling |

- The title-bar control is a kit quiet button that shows the current speed only ("Normal"), followed by a down caret in `text_dim`. Its tooltip is "Update speed" and its accessible label "Update speed: Normal".
- It opens a kit context menu with the four speeds, anchored below the button (at the click point until the button's bounds are known). The current one has a check mark. The check mark is an optional field added to the kit's menu item, and a new value in the baseline's context-menu entry.
- Choosing a speed applies it at once and saves it.
- **Ctrl+P** toggles between Paused and the previous speed.
- **F5** takes one sample at once, at any speed, including Paused.
- While paused, the status bar's left side reads "Paused. Press Ctrl+P to resume." in `text`.

### Tree

- Each process sits under its parent when the parent is running and started no later than the child.
- Otherwise the process is a root. That happens when the parent has exited, or when its PID was reused by a process that started after the child.
- Children are indented 16 points per level. A row with children shows a disclosure chevron to the left of the name: pointing right when collapsed, down when expanded. Rows without children keep the chevron's slot empty, so names at the same depth line up.
- New rows appear expanded. Collapsing and expanding are remembered per process identity for the session.
- The tree is sorted at every level. Siblings are ordered by the active sort; the structure never flattens.

### Table (new kit component)

The kit's column header and row cannot hold several numeric columns or tree indentation. The kit gains a table: a header and rows with several columns, one indented, disclosable name column and right-aligned numeric columns. Its sizes follow the existing column component: header 34, rows 26, row inset 6 horizontal and 1 vertical, radius 4.

| Column | Width | Content | Header total |
|---|---|---|---|
| Name | the rest, at least 240 | chevron slot, name truncated with an ellipsis | none; the "All processes" section and the status bar carry the count |
| PID | 64 | number, `text_dim` | none |
| Started | 100 | local start time, `text_dim`, no unit (unit slot 0): `14:32:05` when it started today (local date), `Nov 12 14:32` (three-letter English month) when earlier, `—` when unknown | none |
| CPU | 88 | number with one decimal and the unit "%" | machine CPU, "12.3 %" |
| Memory | 104 | MB with one decimal below 1 GB; GB with two decimals from 1 GB | machine memory in use as a share, "45 %" |
| Disk | 104 | MB/s with one decimal; "0 MB/s" when idle | machine disk throughput |

- Numbers and units are separate marks. The unit sits in a per-column slot, 24 points by default, 0 for PID and Started, 14 for the "%" of CPU (and GPU), 32 for Disk (and 34 for Network), so units line up down a column.
- Hovering a Started cell shows a tooltip, "Started 13 Nov 2026 14:32:05 · 2 h 14 min ago", in the Windows local time zone. The age rounds down: under 1 minute "less than a minute ago", under 1 hour "N min ago", under 1 day "N h M min ago", otherwise "N d N h ago". An unknown start time keeps the row's tooltip.
- Memory brightness follows the kit's size rule: GB `text_strong`, MB `text`. CPU and Disk values of zero are `text_dim`.
- Each header cell shows its label in strong 13.5 and, under or beside it, the total in `text_dim` 11.5.
- Cells show numbers only, with no bar behind any cell.
- Only rows in view are laid out. The table must stay smooth with 600 rows at the High speed.
- Column widths can be changed. Every numeric column has a 6-point grip on the divider at its left edge, with the column-resize cursor. Because the numeric columns sit right of the Name column, dragging that divider left widens the column by the distance the pointer moved since the press, and Name gets narrower; Name keeps the rest of the width and never goes below 240. Once Name is at 240, widening a column makes the table wider than the view, and the table scrolls sideways by the same amount so the dragged divider stays under the pointer; narrowing it scrolls back. Once the table is scrolled fully left there is nothing left to scroll back, so narrowing a column further moves its divider away from the pointer. A column is never wider than 600, unless it already was when the drag began. A column is never narrower than its header label with the sort arrow plus its unit slot. Double-clicking the grip fits the column to the widest value among the rows in view and the header total. Widths are saved in `settings.json` when a drag ends or a fit is made, and restored at start; the table widths above are the defaults. Only a drag or a fit changes a saved width; a narrow window never does.
- Narrow windows scroll horizontally, as Windows Task Manager does. When the window is narrower than the row insets, Name's 240 and every numeric column together, the header and the rows scroll sideways as one, with the kit's overlay scrollbar along the bottom of the table. Shift+wheel and a horizontal wheel or touchpad scroll it. The vertical scrollbar stays on the visible right edge and ends above the horizontal scrollbar. When the window is wider than that, nothing scrolls and Name takes the extra width.

| Row state | Background | Text |
|---|---|---|
| Resting | none | `text` |
| Hover | `raised` | `text`, with a tooltip of the full name and PID |
| Selected, focused | `select`, no outline | `text_strong` |
| Selected, not focused (another row of a multi-selection) | `select` at 0.5, no outline | `text_strong` |
| Focused, not selected (after Ctrl+click or Ctrl+Space removed it) | none, with a faint 1 px `line` outline | `text` |

While the table does not have keyboard focus (the filter field, a menu or a dialog has it), the focused row is drawn as "Selected, not focused" and a focused row that is not selected loses its outline, for process rows and section headers alike.

The table uses the kit table's multi-selection (`ui_kit_gpui::selection`) keyed by row key. While the table has rows, one row has the focus (the cursor), and one or more rows are selected:

- Plain navigation (keys and a plain click) moves the focus and selects only that row, as with a single selection. It reaches section headers as before.
- A multi-selection is limited to the anchor's section, the row where the range started. Section headers and note rows are never part of it. Range and toggle gestures only take process rows in the anchor's section; a range that would cross into another section stops at the section's first or last process row, and a Ctrl+click outside the section does nothing.
- Selected processes are tracked by identity. They stay selected when rows reorder; a process that exits drops out; the filter hides a selected process but does not deselect it. A range extends over visible rows only.
- Open file location, Pin as group and Edit group act on the focused row only. End task and End process tree act on every selected process (stage 03).
- With one row selected, everything behaves as with a single selection.

### Sorting

- Clicking a header cell sorts by that column. Clicking the active column again reverses the direction.
- **Ctrl+S** moves the sort to the next column in the order Name, PID, Started, CPU, Memory, Disk, keeping each column's default direction; later stages add GPU, GPU memory and Network to the cycle.
- The first sort on a column uses its default direction. Name is A to Z, compared case-insensitively. PID is ascending. Started, CPU, Memory and Disk are newest or largest first; a process with an unknown start time sorts as the oldest.
- The active header shows an arrow, ↓ or ↑, after its label in `text_dim`.
- The default sort is Name, A to Z.
- The header cell has role button and the label "<column>, sorted <direction>", or "<column>, not sorted". For Started the direction is "newest first" or "oldest first".
- Ties keep the previous order, then fall back to PID ascending, so rows do not swap places between samples without a reason.
- The sort is saved.

### Selection, scrolling and keys

- Selection follows the process identity across samples. If the selected process exits, the selection moves to the row now at the same position, clamped to the last row.
- A refresh keeps the scroll offset. A key that moves the selection scrolls just enough to keep the selected row in view.

| Key | Action |
|---|---|
| Up / Down | Previous / next visible row |
| Home / End | First / last row |
| PageUp / PageDown | One page up / down |
| Right | Expand a collapsed row; on an expanded row, go to its first child |
| Left | Collapse an expanded row; otherwise go to the parent |
| Shift+Up / Shift+Down | Extend the selection from the anchor to the previous / next process row in the anchor's section |
| Shift+Home / Shift+End | Extend the selection to the first / last process row in the anchor's section |
| Ctrl+A | Select every visible process row in the anchor's section |
| Ctrl+Space | Add the focused process row to the selection, or remove it |
| Ctrl+S | Sort by the next column |
| Ctrl+P | Pause or resume updates |
| F5 | Update now |
| Ctrl+1 | Processes view (the only view in this stage) |
| Letters and digits | Type-ahead: jump to the next visible process row in the focused row's section whose name starts with what was typed, case-insensitive and wrapping. Characters typed within about 1 s form one prefix; repeating one letter cycles through the names starting with it. Not active while a menu, dialog or text field has focus |

Mouse:

- a click selects
- Shift+click extends the selection from the anchor to the clicked row; Ctrl+click adds or removes the clicked process row
- a right-click on a row that is part of a multi-selection keeps the selection; on any other row it selects that row
- a click on the chevron toggles the row
- a double-click on a row with children toggles it
- the wheel scrolls; Shift+wheel scrolls sideways when the table is wider than the window

Keys are bound under a key context named `TaskManager`; the selection gestures are the kit's, bound under its key context `UiKitTableSelection`, which the table's focus element also carries. Ctrl is Cmd on macOS. While a menu or text field holds focus, keys reach that control.

### Status bar

- Left: the last event, such as an error message or the paused notice, in `text_dim`, or `text` for the paused notice.
- Right: "312 processes" in `text_dim`. The CPU and Memory totals are in the table header, so the status bar does not repeat them on the Processes view (stage 05 adds them back on the Performance view).

### Settings file

- `settings.json` sits in the directory of the running executable. In this stage it holds the update speed, the sort column and direction, and the column widths that were changed. Later stages add to it, so unknown fields are kept when the file is rewritten.

| Situation at start | Result |
|---|---|
| No file | Defaults. No file is written until a setting changes |
| File reads and parses | Its values are used. Missing fields take their defaults |
| File does not parse | Defaults are used. The file is renamed to `settings.invalid-<YYYYMMDD-HHMMSS>.json` before anything is written. The status bar reads "Settings could not be read, so defaults are in use. The old file was kept as <name>." |

| Situation on change | Result |
|---|---|
| Write succeeds | Written atomically: a temporary file in the same directory, then renamed over `settings.json` |
| Write fails, for example in a read-only directory | The setting still applies for this run. The status bar reads "Settings could not be saved: <reason>." in `danger`. The next change tries again |

## Data Flow

The sampler produces a snapshot: a list of processes, each with its identity, parent PID, fields and per-interval rates, plus machine totals (CPU, memory in use and total, disk throughput). The app builds the tree from the snapshot, sorts it, and flattens it into visible rows using the collapsed set and the active sort. The table draws the visible rows. Selection and collapsed state are held by identity and survive each rebuild. Settings are read once at start and written on each change.

## Example Flows

Trigger: the user starts the app with no `settings.json`.
Step 1: the window opens at 1300 x 800, with the rail showing Processes as current.
Step 2: the first sample fills the tree, sorted by Name, with CPU and Disk at 0.
Step 3: one second later CPU and Disk show real values, and `explorer.exe` has its child processes indented under it.
Result: the user sees the live tree, and no settings file exists yet.

Trigger: the user clicks the CPU header, then opens the update-speed selector ("Normal") and chooses High.
Step 1: siblings at every level reorder by CPU, largest first, and the header shows "CPU ↓".
Step 2: updates come twice a second.
Step 3: `settings.json` is written beside the executable with speed High and sort CPU descending.
Result: after a restart the tree opens sorted by CPU, at the High speed.

Trigger: the user selects `rustc.exe` under `cargo.exe`, and the build finishes.
Step 1: at the next sample `rustc.exe` has exited.
Step 2: the selection moves to the row now at that position.
Result: there is no empty selection and no jump to the top.

Trigger: the user presses Ctrl+P while reading the list.
Step 1: sampling stops, and the status bar reads "Paused. Press Ctrl+P to resume."
Step 2: F5 refreshes once, and the list stays paused.
Step 3: Ctrl+P resumes at the previous speed.

Trigger: `settings.json` holds invalid JSON.
Step 1: the app starts with defaults, renames the file to `settings.invalid-20261113-101500.json`, and the status bar says so.
Result: no hand-edited content is lost.

## What Changes vs. Current System

| Aspect | Current | New |
|--------|---------|-----|
| `apps/task-manager` | empty | a Rust binary crate that opens the Task Manager window |
| Kit | table limited to one name, one size and a share bar; no rail; menu items without a check mark | adds a multi-column table with tree rows, a navigation rail, and an optional menu-item check mark. The baseline gets section 6 entries and section 11 list items, and its version is bumped |
| Disk Cleanup and Audio | as they are | unchanged in look and behaviour |

## Definition of Done

- `cargo build --release` in `apps/task-manager` succeeds. Disk Cleanup's `cargo build` still succeeds after the kit changes.
- The release app opens and shows the live tree. Starting `notepad.exe` adds a row under `explorer.exe` within one refresh, and closing it removes the row.
- Sorting, all four speeds, Pause and F5 behave as described, and the speed and sort survive a restart.
- With about 600 processes (for example, after starting a large parallel build) the High speed scrolls and updates without visible stutter.
- The baseline document lists the table, the rail and the menu check mark, with values that match the code and a bumped version.

## Decisions

| Question | Options considered | Decision | Why | Decided by |
|----------|--------------------|----------|-----|------------|
| How is the kit used? | Path dependency; a copied kit | Path dependency, at the kit's gpui rev | The kit's documented adoption route, used by Audio | user |
| Which palette? | The app's own; Disk Cleanup's | Disk Cleanup's exact values | The apps look like one family | user |
| How is the unmatched list shown? | Flat; grouped by executable; parent/child tree | Parent/child tree | The user wants trees | user |
| Which update speeds? | 1 s with a pause; selectable | High 0.5 s, Normal 1 s, Low 4 s, Paused | The user's choice; it matches Task Manager | user |
| Where are settings stored? | `%APPDATA%`; beside the executable | Beside the executable | Portable | user |
| Navigation? | Title-bar switch; left rail; one screen | Left rail. It exists from this stage with one item | The user chose a rail. Building it now settles the layout before Performance arrives | user (rail); author's assumption (timing) |
| What does Memory show? | Working set; private working set | Private working set | It is what Windows Task Manager's Memory column shows, so the numbers agree with it. `sysinfo` reports the working set, so the private figure may need its own Windows query | author's assumption |
| How is CPU scaled? | Per core, so it can exceed 100%; share of the whole machine | Share of the whole machine | As Task Manager does. Row values then add up to the header total | author's assumption |
| Show when a process started? | No; a Started column | Started column after PID | To spot long-running or freshly spawned processes | user |
| Amount bars in cells? | None; a heat colour as in Task Manager; an accent bar | None; numbers only | The bars were mostly tiny shares that read as noise | user |
| Animate value changes? | Tween numbers and bars; jump | Jump | The baseline says nothing animates on its own; a refresh is not a user action | author's assumption, from the baseline |
| Which keys? | — | As tabled. Ctrl+P pause, F5 refresh, Ctrl+S sort, as in Disk Cleanup | Disk Cleanup already uses Ctrl+S for sort, so the apps agree | author's assumption |
| What happens to an invalid settings file? | Overwrite; refuse to start; rename and continue | Rename it, then continue with defaults | Later stages store hand-made groups there. Overwriting would lose them | author's assumption |
| Multi-select? | Single selection; multi-select in the app; multi-select in the kit table | Multi-select as part of the kit table component; one section at a time, tracked by identity | Ending several processes at once; reusable for other apps on the kit | user |

## Open Questions

| Question | Why it is open | What depends on it | Must be answered by |
|----------|----------------|--------------------|---------------------|
| Which Windows query gives the private working set for every process unelevated, and what if it is denied? | Not checked against the official Windows documentation yet | The Memory column's source. The fallback is the working set, with the header reading "Memory (working set)" | during implementation |

## Problems

- **Data source (open question answered).** `sysinfo` was not used. One `NtQuerySystemInformation(SystemProcessInformation)` call per sample returns every process, protected ones included, to an unelevated user: name, parent PID, create time (100 ns; the identity's start), user and kernel time, private working set, read and write transfer counts. It is what Windows Task Manager and Process Hacker read. The `windows` crate's `SYSTEM_PROCESS_INFORMATION` (from Microsoft's `winternl.h`) names those fields `Reserved1`, `Reserved2` and `Reserved7`; their offsets inside the reserved blocks are not in Microsoft's documentation and come from the widely used phnt / ntapi layout, named as constants in `src/sample/nt.rs`. No fallback to the working set was needed. Because nothing is denied, the `—` path for CPU, Memory and Disk exists in the formatting but does not appear in practice.
- **Machine disk throughput** in the Disk header is the sum of the per-process rates (all I/O, as the column), not a physical-disk counter. The spec does not define it further.
- **Disk below 0.05 MB/s** shows "0.1 MB/s" rather than "0.0 MB/s", so a busy-but-small process never reads as idle; exactly zero shows "0 MB/s".
- **Paused at start.** The first sample is always taken, even when the saved speed is Paused, so the table is never empty; nothing more is sampled until F5 or a speed change.
- **Unreadable (not unparsable) settings file**, for example denied access: defaults are used and the status bar says "Settings could not be read, so defaults are in use: <reason>."; the file is not renamed. If renaming an invalid file fails, the status bar says so, and a later change may overwrite it. The spec covers neither case.
- **Collapsing an ancestor of the selected row** moves the selection to the collapsed row (nearest visible ancestor).
- **Kit `menu.rs` check mark** reports the toggled state on role menu item; a `menuitemradio` role would be more exact for the speed choice. Left as is.
- **Kit open questions** (section 12, density and text centring) apply to the table unchanged: it uses the same 26-point rows and does not lower Bahnschrift. Not decided here.
- **Resolved: cosmetic, seen in the screenshot.** Fixed by the per-column unit slot (32 for Disk, 0 for PID). The "MB/s" unit was wider than the kit's 24-point unit slot, so in the Disk column it ran into the cell's right padding, and the PID header label sat 24 points right of the numbers.
- **Not exercised:** `cargo build --release`, writing `settings.json` on a change (the shot tool sends no clicks or Ctrl chords), the read-only-directory save error, notepad appearing under explorer, and 600-process smoothness at High (the screenshot run had 745 processes at High and rendered normally).
- **Line limit (resolved).** `src/sample/nt.rs` grew past 256 lines after `cargo fmt`; the Windows helper calls moved to `src/sample/win.rs`.

## Docs Queue

- Task Manager project docs: what the app does, where sampling (`src/sample/`), the tree (`src/tree.rs`, `src/model.rs`) and the window (`src/shell.rs`) live.
- Why process data comes from `SystemProcessInformation` rather than `sysinfo`, and where the reserved-field offsets come from.
