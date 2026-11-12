# UI/UX baseline

Version 2.3, 2026-11-13. Reference implementations: Disk Cleanup (`src/` in this repository), built on `crates/ui-kit-gpui` with gpui (zed rev `498af674`), and Audio (`../Audio`, which depends on the egui kit `crates/ui-kit` by path, egui 0.37). The two kits share the roles, values and wording in this document; the API sections (6, 11) name which kit each item lives in.

This document records what the interface is today, with exact values, so a change can be compared against it and a second project can start from the same rules. Every number here is taken from the code. Section 12 lists what is undecided; that is where discussion should start.

![Column view](img/columns.png)

## 1. Principles

1. **Size is drawn, not just written.** A quantity that matters gets a mark whose length is the quantity. In Disk Cleanup each row carries a fill as wide as its share of the parent, so a sorted column reads as a bar chart.
2. **One hue per meaning.** The accent means "amount". Danger means "queued for, or warning about, removal". Success means "space got back". Nothing else is coloured; selection and hover are neutrals.
3. **Colour changes when meaning changes.** Marking an item turns its own bar from accent to danger. No separate badge is added to say the same thing twice.
4. **Keyboard first, mouse complete.** Every action has a key and every action is reachable by mouse. The keys are shown on the buttons they trigger and in a legend.
5. **Chrome earns its row.** The title bar carries the location and the global actions. There is no separate toolbar.
6. **Motion answers an action.** Something moves only because the person did something, and the movement shows what changed. Nothing animates on its own.
7. **Destructive actions are reversible by default** and always confirmed. The irreversible variant is opt-in and visibly different.

## 2. Layout

```
+--------------------------------------------------------------+-----------+
| path \ as \ clickable \ segments        [Rescan] [Scan...] _ [] X        |  title bar 42
+--------------+--------------+--------------+------------------+-----------+
| name    size | name    size | name    size |                  | Name      |
+--------------+--------------+--------------+                  | path      |
| ####### 4 GB | #####   3 GB | ###    2 GB  |    canvas        | 3.35 GB   |
| ##    177 KB | ##      1 GB | #    258 MB  |                  | meters    |
| #     113 KB | #     268 KB | #    242 MB  |                  | facts     |
|              |              |              |                  | actions   |
|   column 304 |              |              |                  | marked    |
|              |              |              |                  | key legend|
+--------------+--------------+--------------+------------------+-----------+
| status text                                         totals               |  status bar
+---------------------------------------------------------------------------+
```

| Region | Size | Notes |
|---|---|---|
| Window | 1300 x 800 default, 700 x 400 minimum | Client-decorated; the app draws the title bar and a 1 px outline with the gpui kit's `chrome` |
| Title bar | 42 high | Content inset 14 left; three window buttons of 46 each on the right |
| Column | 304 wide | Header 34, rows 26; columns scroll horizontally as a group |
| Inspector | 340 default, 290 minimum, resizable | 18 padding; scrolls as one panel; key legend sits at the bottom when there is room |
| Status bar | one text row, 14 x 5 padding, 18 spacing | Left: last event. Right: freed space, totals, error count |
| Centred screens (welcome, scanning) | content column 560 wide, left-aligned text | Starts 14% (welcome) or 22% (scanning) down the canvas |

All sizes are logical points.

## 3. Colour

Both kits take a `Palette` of these sixteen roles. These are Disk Cleanup's values; another app supplies its own but keeps the roles.

Disk Cleanup's values are taken from its icon (`assets/icon.svg`): the accent is the icon's orange, the neutrals and the focus outline carry its violet, and danger sits on the pink side of its gradient so that it stays apart from the orange.

Audio names the roles after its subject: `accent` is `SIGNAL` (waveforms, selection), `danger` is `RECORD` (record button, recording state), `success` is `GOOD` (playhead, level meter). Audio still uses the values of version 0.3 (slate neutrals, accent `#E0A63A`, danger `#EE5C7C`), so the two apps no longer share a palette; see open question 3.

| Kit token | Disk Cleanup value | Role |
|---|---|---|
| `canvas` | `#18161F` | Content area, text ink on filled buttons |
| `panel` | `#1F1D29` | Title bar, inspector, status bar, dialogs, row hover |
| `raised` | `#2C2938` | Buttons, meter track, selected row in an unfocused column |
| `raised_hover` | `#383447` | Hovered button, hovered window button |
| `line` | `#322F40` | Separators, panel edges |
| `line_strong` | `#7668B8` | Focused-row outline, hovered edges, path separators, window outline (60%) |
| `select` | `#3D3655` | Selected row in the focused column, pressed button |
| `text` | `#D8D5E3` | Body text |
| `text_dim` | `#9590A6` | Secondary text, labels, units |
| `text_strong` | `#F5F3FA` | Headings, focused row text, big values |
| `accent` | `#FF9A2E` | Amount: share bars, meters, the reversible primary action |
| `danger` | `#F2508A` | Marked items, removal totals, permanent delete, errors, close-button hover |
| `danger_text` | `#FAB4CB` | Text of a marked row, risky-path list |
| `success` | `#63C788` | Freed space |
| `icon` / `icon_dim` | `#7C7696` / `#6B6582` | Folder glyph / file outline |

Fill strengths (the hue multiplied by alpha, over the row background):

| Use | Alpha |
|---|---|
| Share bar, resting | 0.20 |
| Share bar, focused row | 0.36 |
| Share bar, marked | 0.32 |
| Drive fill, resting / focused | 0.24 / 0.36 |

Measured contrast (WCAG relative luminance):

| Pair | Ratio | Verdict |
|---|---|---|
| `text` on `canvas` / `panel` / `raised` / `select` | 12.4 / 11.5 / 9.8 / 7.8 | Passes AA and AAA |
| `text_dim` on `canvas` / `panel` | 5.8 / 5.4 | Passes AA |
| `text_dim` on `raised` (shortcut hints on buttons) | 4.6 | Passes AA, narrowly |
| `canvas` on `accent` (primary button) | 8.4 | Passes |
| `canvas` on `danger` (permanent-delete button) | 5.4 | Passes AA |
| `danger` on `panel` | 5.0 | Passes AA |
| `danger_text` on `canvas` | 10.6 | Passes |
| `success` on `panel` | 7.9 | Passes |
| `line_strong` on `canvas` (focus outline) | 3.8 | Passes the 3:1 non-text minimum |
| `icon` / `icon_dim` on `canvas` | 4.2 / 3.2 | Pass 3:1 for graphics |
| `line` on `canvas` | 1.4 | Decorative separator only; never the sole carrier of information |

## 4. Typography

One family in two real weights. Disk Cleanup uses Bahnschrift, the DIN face shipped with Windows, as a variable font: weight 400 for body, 600 for emphasis. In the gpui kit the family is the first name of `Theme::body_preference` that the text system knows (Disk Cleanup passes Bahnschrift, then Segoe UI); if none is found the last name is used anyway. In the egui kit the chain is Bahnschrift, Segoe UI, then egui's built-in fonts.

Icons come from Phosphor (regular weight, MIT), bundled in each kit as `assets/Phosphor.ttf` (license in `assets/Phosphor-LICENSE.txt`). The egui kit appends it last to both families, so a glyph codepoint renders in any text, and raises its glyphs by 0.065 of the size, which centres their ink in the text row and so in any box that centres the row. The gpui kit registers it in `theme::install` and sets it as the font of a glyph element (`icons::glyph`), which lowers the glyph by `GLYPH_BASELINE_SHIFT` (0.1) of the size.

In the egui kit a typeface can be lowered in its row with `FontSource::lowered`. Audio lowers Bahnschrift by 0.1 of the size, which puts capitals and digits in the middle of rows, buttons and fields; without it they sit 1.3 points high at body size. The gpui kit has no equivalent and Disk Cleanup does not lower its text (open question 9).

| Role | Size | Weight | Colour |
|---|---|---|---|
| Screen title (welcome) | 28 | strong | `text_strong` |
| Inspector item name, dialog title | 20 | strong | `text_strong` |
| Section title ("Marked for removal") | 14.5 | strong | `text_strong` |
| Column header, current path segment | 13.5 | strong | `text_strong` |
| Body, buttons, row names | 13.5 | regular | `text` |
| Row size number / unit | 13 / 12 | regular | by magnitude / `text_dim` |
| Small: paths, byte counts, key legend | 11.5 | regular | `text_dim` |
| Big value (inspector) | 40 number, 18 unit | strong / regular | `text_strong` / `text_dim` |
| Big value (scanning) | 64 number, 26 unit | strong / regular | same |

Rules:

- Emphasis is weight and brightness, never italics or capitals. All labels are sentence case.
- A number and its unit are separate marks. The unit sits in a fixed 24-point slot so units line up down a column, and the number is right-aligned against it.
- In a big value, the unit shares the number's baseline.
- Size text brightness encodes magnitude: GB and above `text_strong`, MB `text`, KB and B `text_dim`.

## 5. Spacing and shape

| Token | Value |
|---|---|
| Item spacing | 8 horizontal, 6 vertical |
| Button padding | 10 x 5; minimum control height 28 |
| Full-width inspector button | 32 high |
| Row inset | 6 horizontal, 1 vertical inside the 26 row |
| Radius: rows, bars | 4 |
| Radius: buttons | 5 |
| Radius: drive cards, menus | 8 |
| Radius: dialogs | 10 |
| Radius: meters | 2 |
| Dialog padding | 24; width 520 |
| Meter height | 4 |

There are no shadows on panels. Depth is carried by the three surface steps `canvas` < `panel` < `raised`.

## 6. Components

"Kit (gpui)" means the component is in `crates/ui-kit-gpui`, which Disk Cleanup uses. "Kit (egui)" means it is only in `crates/ui-kit`, which Audio uses and which has no counterpart in the gpui kit yet. "Pattern" means it is built in the app from kit parts and is described here so it can be rebuilt consistently; Disk Cleanup's patterns live in `src/`.

### Title bar (kit (gpui): `chrome::title_bar`, `title_content`, `window_edges`, `TitleBarState`; kit (egui): `chrome::title_bar`, `chrome::window_edges`)

- Anatomy: app content on the left (in Disk Cleanup, the path), app actions right-aligned, then minimize, maximize/restore, close. In the gpui kit the app fills `title_content()` (the inset row) and passes it to `title_bar`, which adds the window buttons; the app keeps one `TitleBarState` for the drag on macOS and Linux. Disk Cleanup's path, actions and scan menu stay in `src/chrome.rs`.
- The whole bar drags the window and double-click toggles maximize (on Windows through gpui's `WindowControlArea::Drag`, `Min`, `Max`, `Close`). Widgets placed in it take clicks first.
- Window buttons: glyph in `text_dim`; hover fills `raised_hover` with a `text_strong` glyph; close hover fills `danger` with a `canvas` glyph. Each has a tooltip.
- Edges: a 1 px outline in `line_strong` at 60% is drawn when not maximized. On Windows the OS hit test provides the resize borders; on Linux and FreeBSD a 5-point grip on every side and corner starts a resize and shows the matching cursor. The egui kit draws the grips on every platform. Disabled while maximized.
- Disk Cleanup shows the app name in strong 13.5 while nothing is loaded.

### Path (pattern)

Segments separated by `\` in `line_strong`. The folder that is the first column is strong; the selected item is `text`; other ancestors are `text_dim`. Clicking a segment goes there. When the bar is too narrow the path is cut short; the actions never move.

### Column and row (kit (gpui): `columns::header`, `row` with `Row`, `focus_outline`, `FocusOutline`, `empty_note`; the column strip, scrolling, sorting and row menu are a pattern in `src/columns.rs`)

The kit draws one header and one row from plain values (name, size text, share, flags, highlight offset); the caller adds listeners and test selectors. Column width, header and row heights and the share-bar strengths (`BAR_REST`, `BAR_FOCUSED`, `BAR_MARKED`) live in `columns`.

- Header: folder name (strong, truncated) left, total size right in `text_dim`, 1 px `line` under it. 10 left of the size, the sort order in small (11.5) `text_dim`: "Size ↓", "Name" or "Modified ↓". Hover fills the header with `raised`, shows a pointing hand and the tooltip "Sorted by size, largest first. Click to sort by name, A to Z."; click cycles the order.
- Row anatomy, left to right: share bar behind everything, icon (centre at 15), name from 30 (truncated), size number, unit slot, chevron for folders. The chevron slot is reserved on file rows too, so sizes stay aligned.
- Each folder keeps its own sort order, chosen by a header click or Ctrl+S on the focused column, and cycling Size (largest first, the default) -> Name (A to Z, case-insensitive) -> Modified (newest first, unknown dates last) -> Size. Keys, the selection and scrolling follow the displayed order; share bars stay proportional to size in every order. Only visible rows are laid out.
- Accessibility annotations (row in `columns::row`, header label in `src/columns.rs`): the header carries role button and the label "<folder>, sorted by <order>", with the order worded as in the tooltip ("size, largest first"). A row carries role list box option and the item's name; it is selected when it is its column's selected row and toggled on when it is marked. Section 10 says what is actually exposed.

| State | Background | Bar | Text | Extra |
|---|---|---|---|---|
| Resting | none | accent 0.20 | `text` | |
| Hover | `panel` | accent 0.20 | `text` | Tooltip: name, size, share |
| Selected, column not focused | `raised` | accent 0.20 | `text` | Marks the path through earlier columns |
| Selected, column focused | `select` + 1 px `line_strong` outline | accent 0.36 | `text_strong` | Exactly one row on screen has this state |
| Marked | as above | danger 0.32 | `danger_text` | Icon replaced by a filled check badge |
| Unreadable | as above | as above | name plus a warning glyph | Inspector explains |
| Empty folder | | | "This folder is empty." / "This folder could not be read." in `text_dim` | |

### Value with unit (kit (gpui): `widgets::ValueUnit`, `widgets::big_value`; kit (egui): same names)

`ValueUnit` is a right-aligned number and a left-aligned unit in a fixed slot (`layout::UNIT_SLOT`, 24). `big_value` lays out a large number with a smaller unit on a shared baseline; in the gpui kit, which has no text baselines in layout, the unit is offset by the body font's metrics measured in `theme::install`.

### Meter (kit (gpui): `widgets::meter`; kit (egui): same name)

A 4-high track in `raised` with a fill from the left. Minimum visible fill is 2 points so a non-zero value never looks empty. Used with a label row above it: what the share is of (dim, left) and the percentage (right). Also used as a progress bar: the status bar's delete progress is a 160 x 4 `meter` in `success`.

### Buttons (kit (gpui): `widgets::primary_button`, `button`, `shortcut_button`, `quiet_button`; kit (egui): `widgets::primary_button`, default buttons are themed egui buttons)

| Variant | Look | Use |
|---|---|---|
| Primary | Filled with `accent`, strong `canvas` text | The one reversible main action in a view ("Move 3 items to Recycle Bin...") |
| Primary, destructive | Filled with `danger`, strong `canvas` text | Only the irreversible action, only inside its confirmation |
| Default | `raised`, `text` | Everything else |
| Quiet | No frame, `text_dim` | Secondary links ("Open", "Show in Explorer", "Rescan") |
| With shortcut | Default, full width, key name right-aligned in dim text | Actions that have a key |

States: hover `raised_hover` with a `line_strong` edge and `text_strong`; pressed `select`; disabled is dimmed (egui's dimming; 0.5 opacity in the gpui kit). An action that opens a confirmation ends with an ellipsis.

### Icon button (kit (egui): `widgets::icon_button`, `widgets::glyph`; kit (gpui): `icons::glyph` only, no button)

A 36 x 28 button (`ICON_BUTTON`), the height of every other control, painted by the kit with one Phosphor glyph at `ICON_SIZE` (17) centred in it. It takes the default button's fill, edge and radius in each state. The glyph takes the button's text colour unless a colour is passed (Audio passes `danger` for record, `danger_text` for a muted track, `accent` for solo and snapping, `success` for the track that is playing alone). It has no label, so the caller always attaches a tooltip naming the action and its key. `glyph` holds the codepoints in use; add one there when a new icon is needed. The gpui kit has the glyph element (`icons::glyph(code, size, color, cx)`) but not the button; Disk Cleanup uses no icon buttons.

### Key legend (kit (gpui): `widgets::key_legend`; kit (egui): same name)

Two-column grid, key in `text`, meaning in `text_dim`, both small. It lists only keys that are not already printed on a button.

### Confirmation dialog (kit (gpui): `dialog::confirm_panel`, `subtitle`, `item_list`, `warning`, `checkbox`, `actions`, `backdrop`, `panel`, `fade_in`; focus order and actions are a pattern in `src/dialogs.rs`)

![Confirmation](img/confirm.png)

- Checkbox: a 14-point `raised` box (radius 3) with a `text_strong` tick, label in `text`; hovering the row fills the box `raised_hover` and brightens the label. Role check box, toggled state follows the tick.
- The modal fades in over 1/12 s (`dialog::FADE`) over a black backdrop at 100/255.

- Title is the action as a question with the count ("Move 1 item to the Recycle Bin?"). The next line says what it frees.
- The list of affected paths sits on a `canvas` inset with sizes right-aligned.
- Risky paths (system and profile folders) are listed again in `danger` with a required acknowledgement checkbox; the confirm button is disabled until it is ticked.
- The irreversible variant is a checkbox, "Delete permanently, skipping the Recycle Bin"; ticking it turns the action button into "Delete permanently" in `danger`.
- Buttons are right-aligned, Cancel then the action. The action button's label is the action's name, never "OK".
- Escape or clicking outside cancels. Enter does not confirm.

### Start screen and drive card (pattern)

![Start screen](img/welcome.png)

A title, one line of reassurance, then one card per drive. A card is 64 high, filled from the left to the used share in accent; drive letter strong 26, label dim, free space strong 15 on the right with "used of total" under it. The whole card is the button. A default button below offers a folder instead.

One item always has focus, starting with the first drive. The focused card has a `line_strong` outline, the stronger fill (0.36) and an arrow at its right edge that fades and slides in over 0.12 s; the right-hand text keeps a 44-point slot free so it does not move when the arrow appears. The focused folder button gets the same outline with the arrow beside it. Moving the pointer over an item gives it focus, so there is never a second highlight.

| State | Card |
|---|---|
| Resting | `line` outline, fill 0.24 |
| Focused | `line_strong` outline, fill 0.36, arrow |

An item reached with Tab takes the same focus, and Enter then acts on it once.

### Status bar (pattern)

Left: the result of the last action in `text_dim`. Right, with 18 spacing, left to right: freed space in `success`, totals in `text_dim`, error count in `danger` (opens the error list). While a first scan is running the bar stays empty because the centre of the screen already shows progress.

While a deletion runs, the left side shows a 160 x 4 `meter` in `success` and, 12 to its right, "Deleted 3.2 GB of 12.4 GB · 3 of 7 items" in `text`. The fraction is deleted bytes over the total size of the items at the moment the deletion started (item count when that total is zero); an item that fails adds nothing, so the bar can end short of full. Progress moves once per item: a single large folder goes from 0 to full when it finishes. The freed space on the right is hidden meanwhile. When the deletion ends and the bar has settled, the progress fades out, then the last action and freed space fade in (section 7).

### Title bar and tools row (pattern, Audio)

![Audio tracks](../../../../Audio/docs/img/editor.png)

Audio has two panes under the title bar: the track view and, on the right, a 300-wide panel (260 minimum, resizable, 18 padding) for the selected track. Actions are split by what they act on.

- Title bar, the project: name strong 13.5 (with a dim 11.5 "unsaved"), then icon buttons in groups divided by separators: new, open, save | import, export the mix | undo, redo (each disabled when there is nothing to undo or redo). Right-aligned before the window buttons: a default button holding the microphone glyph and the name of the microphone that would record (truncated, at most 240 wide; `text`, or `text_dim` "No microphone"); it opens the Microphones dialog. While recording the name is the microphone in use in `danger_text`, and a 90 x 6 level `meter` (`success`, `danger` above 0.98) sits to its left, in bar space that was empty, so nothing else moves.
- Tools row, the timeline: 40 high, `panel`, a 1-point `line` under it, as wide as the track view. It stays in place while recording. Its first 180 points sit over the lane headers and hold the transport, inset 10: play/stop, record/stop (glyph in `danger`), and the time in strong 13.5 in a fixed 64 slot (`text_strong`: the playhead, else the cursor; `danger_text`: the elapsed recording time). From the waveform's left edge: split into a new track, cut the selection (scissors, the same glyph a Cut has in the modification list), keep only the selection | snapping (magnet; `accent` when on, `text_dim` when off). Right-aligned, inset 10: zoom out, zoom in, fit. Range actions are disabled without a selection; while recording everything but record is disabled.

Every icon has a tooltip naming the action and its key.

### Microphones dialog (pattern, Audio)

A 460-wide modal opened from the microphone button in the title bar. One dim line explains the order, then one row per known microphone in priority order: an enable checkbox, "1. name" (truncated, 330 wide) over a dim 11.5 state ("recording", "connected", "not connected"), then caret-up and caret-down icon buttons. Name colour: `danger_text` while it is the one recording, `text` when connected and enabled, `text_dim` otherwise. Microphones seen once stay in the list when unplugged, so the order survives. A Close button ends it.

### Track view (pattern, Audio)

- A 22-high ruler over the lanes, under the tools row (ticks `line_strong`, labels dim 11.5, step chosen so ticks are at least 90 apart; a label that would be cut off by the right edge is not drawn). Time runs left to right for the whole project; all lanes share it. The ruler is a grab handle: dragging it pans, clicking it places the cursor.
- A 14-high horizontal scrollbar under the lanes, aligned with the ruler: `panel` track, thumb `raised_hover` (`line_strong` when hovered or dragged), radius 4, at least 24 wide, sized to the visible share of the project plus 10%. Dragging the thumb pans; clicking the track centres the thumb there.
- Snapping: moving a track snaps its start or end, and a selection snaps its edges, to 0:00, the cursor, other tracks' starts and ends, and every cut, within 8 points. A 1-point `accent` guide line spans the ruler and lanes at the snap point while it holds. Alt bypasses snapping.
- Lanes are listed by group, groups in project order. Each group starts with a 26-high row (`panel`, a 1-point `line` under it): the group name strong 13.5 at inset 10, then the track count ("3 tracks") dim 11.5. Right-click offers "New group...". Up and Down move the selection in this order. There is no separate track list.
- One lane per track, 96 high with a 2-point gap. On the left a 180-wide header (`panel`, `select` when the track is selected), its content centred vertically and inset 10: the name strong 13.5 (truncated) with the length right-aligned in 11.5 (`text_dim`, `text` on the selected lane), and under it play only this track (turning into a stop glyph in `success` while that track plays alone; starts at the cursor when it is inside the track, else at the track's start; clicking a lane while it plays keeps playing that track alone from there), mute (speaker; muted glyph in `danger_text`) and solo (headphones; `accent` when on) icon buttons. Right-click opens the track menu; double-click renames.
- The track body starts at the track's offset: `panel` (`raised` when selected), radius 4, with a 16-high `raised_hover` strip. Dragging the strip moves the track in time. The wave below draws each pixel column's min/max of the channel mix in 1-point `accent` (`text_dim` when muted). Every join between kept ranges gets a 1-point `line_strong` line, so cuts stay visible. A take that was just recorded is scrolled into view and selected, and its wave starts in `danger` and blends to `accent` (section 7).
- Selection: `accent` at 0.18 over the selected range, on the selected lane only. Cursor: 1-point `text` line on every lane. Playhead: 2-point `success` line on every lane.
- Mouse: click selects the track and places the cursor (and restarts playback there while playing); drag selects; Ctrl+wheel zooms around the pointer; Shift+wheel, middle-button drag, ruler drag and the wheel over the ruler or scrollbar pan; wheel elsewhere scrolls the lanes. Keys: Left and Right pan by a tenth of the view, Home and End jump to the start and the end.

### Modification list (pattern, Audio)

Right panel for the selected track: name strong 20; a dim line with the kept length "of" the source length and the notes; the source path dim 11.5, truncated with the full path in a tooltip. A "Starts at" time field moves the track; an export icon button at the right end of that row exports this track. Under a separator, "Modifications" strong 14.5 with the count, a dim note that times are positions in the source file, then one card per modification (`raised`, radius 5, padding 10 left, 6 top and bottom, none on the right, so the remove glyph is as far from the card's edge as the glyph on the left): glyph in `accent` (scissors for Cut, crop for Keep only), the name, a remove icon at the right in `text_dim`, and below it two time fields "from to". Time fields are drag values shown as m:ss.cc. The empty state tells how to make the first cut.

### Recording view (pattern, Audio)

While recording, the title bar and the tools row stay where they are; only the ruler and lanes and the content of the right panel are replaced (section 7 has the transition).

- In place of the lanes, inset 18 on each side: "Recording" strong 20 in `danger_text`, the device name dim, the elapsed time as strong 64 `text_strong`, then a `panel` area (radius 4) filling the rest, drawing the incoming peaks as 1-point `danger` columns that scroll left.
- In the right panel: "Microphones" strong 20, a dim line saying that recording carries on with the next connected microphone, then the enabled microphones in priority order, each "1. name" (truncated) over a dim 11.5 state, with 10 x 6 padding; the one in use is `danger_text` on a `raised` card (radius 5). Under a separator, "Log" strong 14.5 and the recorder's events in dim 11.5, newest at the bottom.

### Layout inspector (kit (egui): `inspect`; kit (gpui): `inspect` registry, overlay in `src/devtools.rs` as a pattern)

A development overlay, drawn above everything. It is not the app's right-hand inspector panel. F12 cycles off, structure, issues. The egui kit reads the rectangles egui recorded for the frame. The gpui kit offers only the registry: `InspectExt::inspect_as("name")` (or `inspect::named`) wraps an element and records its bounds, clip, depth and parent during prepaint; `inspect::mark(window, cx, "name", bounds)` records a region painted by hand; `inspect::entries(cx)` returns the frame's list. `src/devtools.rs` draws the views from that list.

| View | Shows |
|---|---|
| Structure | A 1-point outline around every container, coloured by nesting depth, and a fainter one around every leaf. Painted regions registered with `inspect::mark` are outlined in white. Hovering a box fills it, names it with its size, and draws the gap in points to the nearest sibling or the parent edge on each side. |
| Issues | Magenta (`#FF2BD6`): two siblings that partly cover each other, with the shared area filled and its size labelled. Cyan (`#35D0FF`): a box cut off by its clip rectangle, with the hidden amount labelled on each cut side. |

Rules it applies: a sibling lying entirely inside another is layering and is not reported; overlaps smaller than 1 point are ignored; a cut-off box is reported once, at its outermost level, so a scrolled list is one finding and its rows are none. A scroll area therefore always appears as cut off while it has more content than room; that is information, not a defect.

Limit: it sees only what is registered. In the egui kit that is what egui allocates; text and shapes painted directly (rows) are invisible to it unless the code calls `inspect::mark(ui, "name", rect)`. In the gpui kit only elements wrapped with `inspect_as` and regions passed to `inspect::mark` appear. Disk Cleanup marks each row's name and size.

A status chip at the bottom centre names the view and the counts. The same findings and the full tree of boxes are written as text when `UI_KIT_INSPECT_REPORT` names a file.

## 7. Motion

Easing is cubic-out everywhere.

| What | Trigger | Motion | Duration |
|---|---|---|---|
| Column appears | A folder is selected | Slides out from under its parent while fading in | 200 ms |
| Column content changes | Selection moves to another folder | Content fades from 40% to 100%; bars grow from zero | 200 ms |
| Column closes | Selection moves to a file, or back | Retracts and fades | 130 ms |
| Row highlight | Selection moves within a column | Glides to the new row | 80 ms |
| Mark / unmark | Space or the button | Bar blends accent to danger; item fades into the marked list | 180 ms |
| Inspector meter | Selection changes | Glides to the new value | 200 ms |
| Delete progress | An item is deleted | Bar fill and byte count glide to the new value | 400 ms |
| Delete progress ends | Deletion finished and the bar settled | Progress fades out, then the last action and freed space fade in | 120 ms + 120 ms |
| Screen change | Start, scanning, results | New screen fades in | 240 ms |
| Recording starts (Audio) | Record | Lanes and track panel fade out, then the recording view and the microphone list fade in, the recording view rising 8 points | 120 ms + 200 ms |
| Recording ends (Audio) | Stop, once the file is written | Lanes and track panel fade in | 240 ms |
| New take (Audio) | Recording ends | The take's wave blends from `danger` to `accent`, after the lanes have faded in | 400 ms |
| Dialog | Open, close | Modal fades in (`dialog::FADE` in the gpui kit; egui's modal fade in the egui kit) | 1/12 s |

Rules: nothing loops except the scan spinner; hover is instant; an animation never delays input (keys are handled on the frame they arrive).

## 8. Interaction

| Key | Action |
|---|---|
| Up / Down | Move within the column |
| Home / End | First / last row |
| PageUp / PageDown | Move one page within the column |
| Ctrl+PageUp / Ctrl+PageDown | First / last row |
| Right | Enter the selected folder |
| Left | Back to the previous column |
| Backspace | Show the parent as the first column |
| Space | Mark or unmark |
| Enter | Show in the file manager |
| Del | Move to Recycle Bin (opens confirmation) |
| Shift+Del | Delete permanently (opens confirmation) |
| Ctrl+S | Next sort order for the focused column: size, name, date modified |
| Escape | Close a popup menu, else cancel the confirmation, else close the error list |
| F12 | Layout inspector: off, structure, issues (development aid) |

Ctrl means Cmd on macOS (`src/app.rs` binds `cmd-pageup`, `cmd-pagedown`, `cmd-s` there). The keys are bound in the key context `DiskCleanup`; while a confirmation is pending all navigation keys are ignored.

On the start screen: Up / Down move between the drives and the folder button, Home / End jump to the first and last, Right or Enter scans the focused drive or opens the folder dialog.

Mouse: click selects; double-click makes a folder the first column or opens a file; right-click opens the same actions as a menu; path segments navigate; clicking a column header moves that column to its next sort order.

Destructive flow: mark (free, reversible) -> review the marked list and total -> confirm -> the default result is the Recycle Bin. Sizes update in place afterwards and the freed total appears in the status bar.

## 9. Words

- Name things the way the person sees them: "Show in Explorer", not "Reveal". "Marked for removal", not "Selection".
- A button says what it does, and keeps that name through the flow: the button "Move to Recycle Bin..." leads to a dialog titled "Move 1 item to the Recycle Bin?" whose confirm button is "Move to Recycle Bin".
- Counts are grammatical: "1 item", "3 items".
- Empty states say what to do: "Nothing marked yet. Press Space on an item to collect it here, then remove everything in one go."
- Errors say what happened and what it means: "Part of this folder could not be read, so it may be larger."
- Sentence case. No exclamation marks. No "please", no "successfully".

## 10. Accessibility: status

Met:

- Body and secondary text pass AA on every surface they are used on.
- Every action is reachable by keyboard and by mouse.
- Colour is never the only signal for a marked item: the icon changes to a check badge and the item appears in a list.
- Controls carry a role and a label in the code: column headers and rows (section 6, "Column and row"), buttons, the window buttons, drive cards, path segments, menus, the marked list, dialogs and their checkboxes (`role`, `aria_label`, `aria_selected`, `aria_toggled`, `aria_expanded` in `src/`; the `labelled` helper in `crates/ui-kit-gpui`). gpui at the pinned rev has an AccessKit integration (`crates/gpui/src/window/a11y.rs`, adapters for Windows, macOS and Linux) that turns such annotations into a tree for the operating system.

Not verified or not met, known:

- Nothing in this repository exercises the accessibility tree. The e2e tests (`src/e2e.rs`) locate controls with `debug_selector`, not through roles and labels, and have no AccessKit tree to query. Whether a screen reader reads the annotations correctly has not been tested.
- Rows never take keyboard focus (the key context holds it), so a screen reader is not told when the cursor moves, and a row does not announce its size or whether it is a folder.
- There is no Tab order through rows and no visible focus ring on buttons.
- Motion ignores the operating system's reduce-motion setting.
- Dark theme only.
- Rows are 26 points high, below the 44-point touch guideline; the design assumes mouse and keyboard.

## 11. Using it in another project

There are two kits. `crates/ui-kit-gpui` (gpui) is the one Disk Cleanup uses and is a member of this workspace. `crates/ui-kit` (egui 0.37) is consumed by `../Audio` and is excluded from this workspace (`exclude` in the root `Cargo.toml`): gpui's `gpui_web` pins `unicode-properties =0.1.3` while egui 0.37 needs `^0.1.4`, and one workspace has one lock file. Build or test the egui kit from its own directory.

### gpui kit (`crates/ui-kit-gpui`)

What is in the kit:

- `theme`: `Palette` (the sixteen roles of section 3, `PartialEq`), `Theme { palette, body_preference }`, `install(cx, theme)`, `palette()`, `hex`; the scales `text::*` (sizes), `space::*`, `radius::*`, `layout::UNIT_SLOT`, `REGULAR` / `STRONG` weights; `fonts(cx)` (the chosen body family and the Phosphor family), `tint`, `lerp`, `split_size`, `size_color`, and the measured body font metrics (`body_metrics`, `baseline_from_top`).
- `widgets`: `meter`, `ValueUnit`, `big_value`, `primary_button`, `button`, `shortcut_button`, `quiet_button`, `tip` (tooltip view `Tip`), `labelled` / `labelled_as` (role and label), `key_legend`.
- `icons`: `glyph` (Phosphor, with the baseline shift), and painted `folder`, `file`, `check_badge`, `chevron`, `enter_arrow`.
- `motion`: `ease`, `Timing`, `Presence`, `sync`, `Tween`.
- `inspect`: the layout registry (`InspectExt::inspect_as`, `named`, `mark`, `entries`, `begin_frame`, `REPORT_VARIABLE`).
- `chrome`: `title_bar`, `title_content`, `TitleBarState`, `window_edges` and the title bar metrics.
- `columns`: `header`, `row` / `Row`, `focus_outline`, `FocusOutline`, `empty_note`, column metrics and share-bar strengths.
- `dialog`: `panel`, `confirm_panel`, `subtitle`, `item_list`, `warning`, `checkbox`, `actions`, `backdrop`, `fade_in`.

What is not: the layout inspector overlay (`src/devtools.rs`), the column strip and its menu, the inspector panel, the dialog focus order and the drive card. They are patterns in section 6, implemented in `src/`.

Showcase: `cargo run -p ui-kit-gpui --example showcase [page]` opens a window that presents the tokens, every kit component in its states, and the column, dialog and title bar parts, with Disk Cleanup's palette (read from `src/theme.rs`). `page` is the first word of a page name (`colour`, `buttons`, `column`, ...). Code: `crates/ui-kit-gpui/examples/showcase/`.

Adoption:

1. Depend on the kit and on the same gpui rev as the kit's `Cargo.toml`.

   ```toml
   [dependencies]
   ui-kit-gpui = { path = "../DiskCleanup/crates/ui-kit-gpui" }
   gpui = { git = "https://github.com/zed-industries/zed", rev = "498af674abe1f054869a4d77b5a96ed8a3f12008" }
   ```

2. Install the theme once, before the first window opens, with your own palette; keep the roles from section 3. The palette is stored in a process-wide `OnceLock`, so the first `install` wins: a second call with the same palette is harmless, and a second call with a different palette hits a `debug_assert!` in debug builds (it is ignored in release). Tests that open several windows may call `install` again; they must pass the same palette.

   ```rust
   use ui_kit_gpui::theme::{Palette, Theme, hex};

   ui_kit_gpui::theme::install(
       cx,
       Theme {
           palette: Palette { canvas: hex(0x18161F), /* ... the other fifteen roles */ },
           body_preference: &["Bahnschrift", "Segoe UI"],
       },
   );
   ```

3. Build screens from `ui_kit_gpui::widgets`, `icons` and the scales, and time transitions with `ui_kit_gpui::motion` (`ease`, `Presence`, `sync`; `Tween` with `new(value, duration)`, `set(to, now)`, `value(now)`, `moving(now)`, `settles_at()`, `target()`). Give every control that a user acts on a role and label with `labelled` / `labelled_as`.

4. Wrap the elements worth inspecting with `.inspect_as("name")` (call it last, after styling and listeners), call `inspect::mark(window, cx, "name", bounds)` for regions painted inside a `canvas`, and call `inspect::begin_frame(enabled, cx)` once per frame from the root view. The app draws the overlay from `inspect::entries`; Disk Cleanup's is `src/devtools.rs`.

5. Check your work with the capture tool (below) and cover behaviour with end-to-end tests; Disk Cleanup's `src/e2e.rs` is the gpui harness (`testing.md` covers only egui).

   The capture tool launches the app, posts keys to its window and saves a PNG; the window needs no focus. Windows only, needs bun. Keys are named (`Up`, `Space`, `Delete`, `F12`, ...) or single letters and digits; `--settle <ms>` sets the wait after each key; `--inspect structure|issues|off` starts the app in that inspector view and saves the findings as text beside the PNG (the tool sets `UI_KIT_INSPECT` and `UI_KIT_INSPECT_REPORT`). The keys the tool can send do not include Page Up, Page Down or Ctrl chords.

   ```
   bun crates/ui-kit/tools/shot.ts --out shot.png --keys Down,Right,Space --each -- path/to/app.exe [args]
   bun crates/ui-kit/tools/shot.ts --out shot.png --inspect issues --size 1050x600 -- path/to/app.exe [args]
   ```

### egui kit (`crates/ui-kit`, for Audio)

1. Depend on the kit. Its egui version must match your eframe's (0.37 today).

   ```toml
   [dependencies]
   ui-kit = { path = "../DiskCleanup/crates/ui-kit" }
   # or: ui-kit = { git = "<repository url>" }
   ```

2. Install a theme once, at startup. Supply your own palette and typeface; keep the roles from section 3.

   ```rust
   use ui_kit::{FontSource, Palette, TextSizes, Theme, Typeface};

   Theme {
       dark: true,
       palette: Palette { /* your sixteen colours */ },
       typeface: Typeface {
           regular: vec![FontSource::system("bahnschrift.ttf").weight(400.0)],
           strong: vec![FontSource::system("bahnschrift.ttf").weight(600.0)],
       },
       text: TextSizes::default(),
   }
   .install(&cc.egui_ctx);
   ```

   A `FontSource` file name is looked up in the system font folder; an absolute path is used as given. Missing files are skipped.

3. Use the kit's window chrome. Create the window with `.with_decorations(false)`, then:

   ```rust
   egui::Panel::top("titlebar")
       .exact_size(ui_kit::chrome::TITLE_HEIGHT)
       .show(ui, |ui| ui_kit::chrome::title_bar(ui, |ui| { /* your content */ }));
   // ... the rest of the frame ...
   ui_kit::chrome::window_edges(&ctx);
   ```

4. Build screens from `ui_kit::widgets` and time transitions with `ui_kit::motion` (`ease`, `Presence`, `sync`; `Tween` for a number that glides to each new target: `new(value, duration)`, `set(to, now)`, `value(now)`, `moving(now)`, `settles_at()`).

5. Check your work with the capture tool. It launches the app, posts keys to its window and saves a PNG; the window needs no focus. Windows only, needs bun. Keys are named (`Up`, `Space`, `Delete`, `F12`, ...) or single letters and digits (`R`, `S`, `1`); `--settle <ms>` sets the wait after each key.

   ```
   bun crates/ui-kit/tools/shot.ts --out shot.png --keys Down,Right,Space --each -- path/to/app.exe [args]
   ```

6. Install the layout inspector once, next to the theme, and press F12 in the running app. Call `inspect::mark` where you paint text or shapes yourself, so they take part in the overlap check.

   ```rust
   ui_kit::inspect::install(&cc.egui_ctx);
   // inside a hand-painted row:
   ui_kit::inspect::mark(ui, "row name", name_rect);
   ```

   The capture tool can start the app in either view and save the findings and the tree of boxes as text beside the PNG (`shot.txt`); `--inspect off` saves the text without drawing the overlay.

   ```
   bun crates/ui-kit/tools/shot.ts --out shot.png --inspect issues --size 1050x600 -- path/to/app.exe [args]
   ```

   The app reads `UI_KIT_INSPECT` (`structure`, `issues`, `off`) and `UI_KIT_INSPECT_REPORT` (a file path) at startup; the tool sets both.

7. Cover behaviour with end-to-end tests: see `testing.md` for the harness, the seams the app needs and the patterns that hold.

What is in the egui kit: theme and fonts, title bar and window edges, value/unit text, big value, meter, primary button, icon button with the Phosphor icon font, strong text, key legend, four drawn icons, motion helpers (including the value tween), the layout inspector. The capture tool (`crates/ui-kit/tools/shot.ts`) lives in this crate and works with either kit's apps.

What is not: the column browser, the inspector, the dialog layout and the drive card; Disk Cleanup's versions are patterns in section 6 and live in `src/`.

## 12. Open questions

1. **Light theme.** The palette is a struct, so a light preset is possible, but the fill strengths in section 3 were tuned on dark only.
2. **Typeface.** Bahnschrift exists only on Windows. Bundle a font file in the kit, or accept per-platform faces? A bundled font is also what a snapshot test needs to compare across operating systems; until then the gpui snapshot test (`columns_look_like_the_baseline`) only runs where gpui can render headless pixels, which is not Windows.
3. **One palette or one per app.** Disk Cleanup now takes its colours from its icon; Audio keeps the earlier slate, amber and rose. Should Audio adopt the new values, or does each app on the kit derive its palette from its own icon and share only the roles?
4. **Columns opening and closing while arrowing through a mixed list of files and folders.** The column appears and retracts on each step. Keep, shorten, or hold an empty column in place?
5. **Custom title bar cost.** With the egui kit, Windows 11's snap-layout flyout on the maximize button is lost. The gpui app marks the button as `WindowControlArea::Max`, which gpui reports to Windows as `HTMAXBUTTON`, so the flyout should appear there; not yet checked by hand. Acceptable for egui apps on the kit?
6. **Screen reader support.** The annotations exist (section 10) but are untested. Worth the work of testing and completing them for these tools, and if so, at which level?
7. **Column browser in the kit.** It is the most reusable pattern but is still app code. Extract it once a second app needs it?
8. **Density.** 26-point rows and 13.5 body text suit a file list. Does the next app need a roomier preset?
9. **Text centring.** Audio lowers Bahnschrift by 0.1 of the size so text is centred in its boxes (section 4). Should Disk Cleanup adopt it? The gpui kit would need its own way to lower a typeface, its rows and buttons would move by about 1.3 points, and the baseline images in section 13 would need regenerating.
10. **One kit or two.** Audio stays on the egui kit; Disk Cleanup is on the gpui kit. Port Audio to gpui, or keep both kits in step by hand, and where do the shared values (section 3 to 5) live so they cannot drift?

## 13. Baseline images

`docs/img/` holds the reference captures of the gpui app at 150% scaling (1972 x 1211 pixels as captured). Regenerate them after an intended visual change and review the difference. Build first with `cargo build --release`, then run from the repository root, with `<repo>` the absolute Windows path of a folder to scan:

```
bun crates/ui-kit/tools/shot.ts --out crates/ui-kit/docs/img/columns.png --keys Down,Right,Down,Space,Up -- target/release/disk_cleanup.exe <repo>\crates
bun crates/ui-kit/tools/shot.ts --out crates/ui-kit/docs/img/welcome.png -- target/release/disk_cleanup.exe
bun crates/ui-kit/tools/shot.ts --out crates/ui-kit/docs/img/confirm.png --keys Down,Delete -- target/release/disk_cleanup.exe <repo>\src
```

The captures show live folder contents, so sizes, names, paths, drives and dates differ between runs; compare layout, colour and type, not the data. Pass the path with backslashes, or the path bar shows mixed separators. The images in `docs/img/` were captured from a worktree, so the path bar shows its location.

`columns_look_like_the_baseline` in `src/e2e.rs` is the automated counterpart: a fixed-size (1000 x 600) headless render compared with `tests/snapshots/gpui-columns.png` per channel (tolerance 8, at most 200 differing pixels). gpui produces no headless pixels on Windows at the pinned rev, so the test is `#[ignore]`d there and no baseline file is checked in yet; on macOS or Linux the first run fails and writes the candidate image into the OS temp directory (`disk-cleanup-gpui-columns.new.png`) to review and copy to `tests/snapshots/gpui-columns.png`.
