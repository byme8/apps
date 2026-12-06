# UI/UX baseline

Version 3.17, 2026-12-06. Reference implementations: Disk Cleanup (`../DiskCleanup`), Audio Recorder (`../AudioRecorder`), Task Manager (`../TaskManager`), Start (`../Start`), Git (`../Git`) and Whisper (`../Whisper`), which depend on the kit by git tag on `NoBS-OS/core`, all built on the kit `ui-kit-gpui` in this repository with gpui (zed rev `498af674`).

This document records what the interface is today, with exact values, so a change can be compared against it and a second project can start from the same rules. Every number here is taken from the code. Section 12 lists what is undecided; that is where discussion should start.

![Column view](img/columns.png)

## 1. Principles

1. **Size is drawn, not just written.** A quantity that matters gets a mark whose length is the quantity. In Disk Cleanup each row carries a fill as wide as its share of the parent, so a sorted column reads as a bar chart.
2. **One hue per meaning.** The accent means "amount". Danger means "queued for, or warning about, removal". Success means "space got back". Nothing else is coloured, except chart series (principle 8); surfaces, text, selection, hover and the primary action are neutrals (`primary` is white in dark and black in light).
3. **Colour changes when meaning changes.** Marking an item turns its share bar from the accent tint to the danger tint. No separate badge is added to say the same thing twice.
4. **Keyboard first, mouse complete.** Every action has a key and every action is reachable by mouse. The keys are shown on the buttons they trigger and in a legend.
5. **Chrome earns its row.** The title bar carries the location and the global actions. There is no separate toolbar.
6. **Motion answers an action.** Something moves only because the person did something, and the movement shows what changed. Nothing animates on its own.
7. **Destructive actions are reversible by default** and always confirmed. The irreversible variant is opt-in and visibly different.
8. **Categorical colour only tells chart series apart.** A chart with several series of the same kind (one band per application in a stacked chart) colours them from the kit's categorical palette of the active mode (`theme::series()`, with its neutral `other` for a remainder band). Those hues carry no meaning beyond "a different series", are never used outside charts, and avoid `danger` and `success`. A highlight never relies on hue alone: it also changes brightness and outline.

## 2. Layout

```
+--------------------------------------------------------------+-----------+
| path \ as \ clickable \ segments        [Rescan] [Scan...] _ [] X        |  title bar 36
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
| Window | 1300 x 800 default, 700 x 400 minimum | Client-decorated; the app draws the title bar and a 1 px outline with the kit's `chrome` |
| Title bar | 36 high (`chrome::TITLE_HEIGHT`; the macOS traffic lights are centred in it) | Content inset 14 left (`chrome::TITLE_INSET`; 86 on macOS for the traffic lights) and 14 before the window buttons; three window buttons of 46 each on the right |
| Column | 304 wide | Header 26 (`columns::HEADER_HEIGHT`), rows 22 (`columns::ROW_HEIGHT`, 26 before 2.92); columns scroll horizontally as a group |
| Inspector | 340 default, 290 minimum, resizable | A floating card: `panel`, 1 px `line` edge, radius 10 (`radius::CARD`), 8 clear on its left, right and bottom (`INSPECTOR_GAP`); 18 padding; scrolls as one panel; key legend sits at the bottom when there is room |
| Status bar | one small text row (11.5 on a 16 line), 14 x 3 padding, so 23 high with its 1 px top line; 18 spacing | Left: last event. Right: freed space, totals, error count |
| Centred screens (welcome, scanning) | content column 560 wide, left-aligned text | Starts 14% (welcome) or 22% (scanning) down the canvas |

All sizes are logical points.

Start is a popup, not a window with chrome: the launcher is 680 x 440 (`src/theme.rs`), centred, with no title bar, and the Settings window is 760 x 640 (minimum 560 x 400) with a seamless top row. Section 6 has both (pattern (Start)).

Git's window is larger: 1400 x 860 default, 800 x 480 minimum (`Git/src/theme.rs`).

## 3. Colour

The kit takes a `Palette` of these twenty-two roles for each of two modes, dark and light (`Theme { dark, light, .. }`, section 11). Every kit component reads the active mode's palette, fill strengths and series colours, so a mode switch repaints everything. Decided (formerly an open question): every NoBS app uses one suite palette pair, kept in the kit as `suite::DARK` and `suite::LIGHT` (`ui-kit-gpui/src/suite.rs`) and installed as `suite::THEME`; an app no longer defines its own colours, except that it may replace `accent` alone with `suite::with_accent(dark, light)` (Disk Cleanup does, below). The surfaces, lines, text and icons are achromatic: `canvas` is pure black in dark and pure white in light, so a window sits beside other apps and the system without a tint; hue is kept for `accent`, `danger`, `success`, the chart series, the syntax colours and the glow. The values replaced the earlier ones taken from Firefox Nova's design tokens in 2.87. `suite::glow()` is a 96 degree gradient at 0.5 alpha, from 0.3984 to 1.0, `#3E315F` to `#701C07` in dark and `#EADDFF` to `#FFDBC5` in light; `suite::glow_field()`, the fill of a field on it, is black 0.2 in dark and white 0.4 in light. An app with no light palette yet installs `Theme::dark_only`, which uses the dark mode for both, so it is fully dark (palette, fills, series colours, menu shadow, window frame) whatever the appearance. Until an app sets an appearance it is Dark, not System: an app that only installs a theme stays dark and `appearance()` reports `Dark`. Decided (formerly an open question): fill strengths and series colours are tuned per mode, and the choice of System, Light or Dark is one suite-wide setting that every app follows (`appearance_store`, section 11); System tracks Windows' app mode live.

Task Manager, Start and Audio Recorder install `suite::THEME`; Disk Cleanup installs `suite::with_accent` with an orange accent, `#FF8A1F` in dark and `#C25400` in light (`src/theme.rs`), and is otherwise the suite palette. All of them apply and follow the suite-wide appearance with `appearance_store::follow_saved`, and let each window follow it with `frame::follow`. In Audio Recorder `accent` draws waveforms and the selection, `danger` the record button and recording state, `success` the playhead and level meter.

| Kit token | Dark | Light | Role |
|---|---|---|---|
| `canvas` | `#000000` | `#FFFFFF` | Content area |
| `panel` | `#0E0E0E` | `#F3F3F3` | Title bar, inspector, status bar, dialogs, row hover |
| `raised` | `#1C1C1C` | `#EBEBEB` | Meter track, keycaps, selected row in an unfocused column, menus, a disabled primary button |
| `raised_hover` | `#2A2A2A` | `#DEDEDE` | Hovered window button, pressed number field |
| `line` | `#333333` | `#D6D6D6` | Separators, panel edges, keycaps |
| `line_strong` | `#9A9A9A` | `#7A7A7A` | Path separators, window outline and menu edge (both at `window_outline`) |
| `select` | white at 0.14 | black at 0.10 | Selected row |
| `text` | `#E6E6E6` | `#303030` | Body text |
| `text_dim` | `#A3A3A3` | `#5E5E5E` | Secondary text, labels, units |
| `text_strong` | `#F5F5F5` | `#111111` | Headings, focused row text, big values, button labels |
| `accent` | `#8F5CFF` | `#6D3BF5` | Amount: share bars, meters, graphs. Also a focused field's glow, the split divider while dragged, the title bar's app glyph and the diff view's search hits. An app may replace it (`suite::with_accent`) |
| `primary` | `#FFFFFF` | `#000000` | The primary action's fill, the default button's edge, a focused field's edge, a ticked dialog check box, the keyboard focus ring |
| `danger` | `#FF5058` | `#DD0030` | Marked items, removal totals, permanent delete, errors, close-button hover |
| `danger_text` | `#FF817F` | `#B20024` | Text of a marked row, risky-path list |
| `success` | `#00A55E` | `#007F47` | Freed space; added and untracked files |
| `modified` | `#DD7303` | `#AB5703` | Modified and renamed files: their status letters, and in NoBS Git's Files tab the files and the folders that hold them |
| `icon` / `icon_dim` | `#E6E6E6` / `#A3A3A3` | `#6B6B6B` / `#8F8F8F` | Folder glyph / file outline |
| `on_fill` | `#000000` | `#FFFFFF` | Ink on `primary` and `danger` fills (primary buttons, the close button's hover glyph) |
| `control` | `#1C1C1C` | `#FFFFFF` | Text and number fields |
| `control_hover` / `control_active` | `#2A2A2A` / `#3A3A3A` | `#E5E5E5` / `#D4D4D4` | Hovered / pressed default, quiet and icon buttons |
| `control_line` | `#9A9A9A` | `#7A7A7A` | Edge of a resting field |

`widgets::primary_button` still takes its fill from the caller; a caller that passes `accent` gets `primary` instead, so apps written before 2.87 show the monochrome primary action without a change. `danger` is drawn as passed.

`danger`, `danger_text`, `success`, `modified` and the syntax colours were solved for a contrast target on `panel`: each keeps its hue, takes the highest chroma sRGB allows under a cap, and its OKLCH lightness is set so the ratio is met. Dark: `danger`, `success` and `modified` 6.0, `danger_text` 8.0. Light: `danger`, `success` and `modified` 4.6, `danger_text` 6.5. `modified` is OKLCH hue 55 with chroma capped at 0.2.

Fill strengths come from `theme::fills()`, the active mode's `Fills` (`Fills::DARK`, `Fills::LIGHT` in `src/theme_mode.rs`): the hue multiplied by alpha over what is behind it. The column share bar is the exception: it is painted solid in both modes, `canvas` blended toward `accent` (toward `danger` when marked) by the strength below (`src/columns.rs`), so the bar carries the app's accent hue. It has no line along its bottom (removed in 2.87).

| Use (`Fills` field) | Hue | Dark | Light |
|---|---|---|---|
| Share bar, resting (`column_bar_rest`) | `canvas` toward `accent` | 0.19 (`#1B1130`) | 0.14 (`#EBE4FE`) |
| Share bar, focused row (`column_bar_focused`) | `canvas` toward `accent` | 0.36 (`#33215C`) | 0.30 (`#D3C4FC`) |
| Share bar, marked (`column_bar_marked`) | `canvas` toward `danger` | 0.23 (`#3B1214`) | 0.18 (`#F9D1DA`) |
| History graph fill (`graph_fill`) | `accent` | 0.20 | 0.28 |
| Stacked band (`stacked_fill`) | series colour | 0.55 | 0.65 |
| Stacked band, highlighted (`stacked_highlight`) | series colour | 0.85 | 0.92 |
| Stacked band, dimmed fill / edge (`stacked_dim`, `stacked_dim_edge`) | series colour | 0.16 / 0.35 | 0.20 / 0.42 |
| Scrollbar track, expanded (`scrollbar_track`) | `panel` | 0.85 | 0.92 |
| Window outline and menu edge (`window_outline`) | `line_strong` | 0.6 | 0.55 |
| Dialog backdrop (`dialog_backdrop`) | black | 100/255 | 0.20, set by eye |

Disk Cleanup's drive fill is the share bar's blend, `canvas` toward `line_strong`: at rest its own strength (`drive_rest()` in its `src/theme.rs`), 0.30 in dark and 0.20 in light, set by eye; focused, the kit's `column_bar_focused`. Audio Recorder's selection fill (`accent`) is its own too (`theme::selection_alpha()`): 0.18 in dark, 0.28 in light.

An app started through `appearance_store::follow_saved` with `NOBS_APPEARANCE=light`, `dark` or `system` (any case, surrounding whitespace ignored) starts in that mode and neither reads, watches nor saves the suite's appearance file, for captures; any other value is ignored. Start also runs a separate instance with no hotkey while `NOBS_APPEARANCE` is set, and never saves the choice.

Measured contrast (WCAG relative luminance), dark / light:

| Pair | Dark | Light | Verdict |
|---|---|---|---|
| `text` on `canvas` / `panel` / `raised` / `select` | 16.83 / 15.47 / 13.65 / 12.48 | 13.20 / 11.89 / 11.07 / 10.53 | Passes AA and AAA |
| `text_dim` on `canvas` / `panel` | 8.33 / 7.65 | 6.48 / 5.84 | Passes AA |
| `text_dim` on `raised` (keycap text) | 6.76 | 5.44 | Passes AA |
| `on_fill` on `primary` (primary button) | 21.00 | 21.00 | Passes AA and AAA |
| `on_fill` on `danger` (permanent-delete button) | 6.54 | 5.10 | Passes AA |
| `on_fill` on pressed `primary` / pressed `danger` | 11.45 / 4.58 | 10.41 / 7.95 | Passes AA: the press moves the fill by up to `widgets::PRIMARY_PRESS_DARKEN` (0.25), toward the ink when the ink is the darker of the two and toward black otherwise, and less where that would fall under 4.5:1 (`widgets::pressed_fill`); a fill that this leaves unchanged moves toward the ink instead. Dark: `primary` to `#BFBFBF`, `danger` to `#D14248`. Light: `primary` is already black, so it lightens to `#404040`; `danger` to `#A60024` |
| `danger` on `panel` | 6.01 | 4.60 | Passes AA |
| `danger_text` on `canvas` | 8.70 | 7.20 | Passes AA |
| `success` on `panel` | 6.02 | 4.59 | Passes AA |
| `modified` on `canvas` / `panel` | 6.53 / 6.00 | 5.13 / 4.62 | Passes AA |
| `accent` on `canvas` / `panel` / `raised` / `select` (meters, graph lines) | 5.14 / 4.73 / 4.17 / 3.82 | 5.84 / 5.27 / 4.90 / 4.66 | Passes 3:1 for graphics |
| `text` on the resting bar; `text_strong` on the focused bar; `danger_text` on the marked bar | 14.34; 12.71; 6.78 | 10.68; 11.78; 5.20 | Passes AA |
| `line_strong` on `canvas` (path separators) | 7.46 | 4.29 | Passes the 3:1 non-text minimum |
| `line_strong` on `raised` | 6.06 | 3.60 | Passes the 3:1 non-text minimum |
| `text_dim` on `panel` / `raised` / `raised_hover` (checkbox and radio edge) | 7.65 / 6.76 / 5.69 | 5.84 / 5.44 / 4.82 | Passes 3:1 for a control boundary |
| `control_line` on `control` / `canvas` (resting field edge) | 6.06 / 7.46 | 4.29 / 4.29 | Passes 3:1 for a control boundary |
| `primary` on `canvas` / `panel` (default button edge) | 21.00 / 19.30 | 21.00 / 18.93 | Passes 3:1 for a control boundary |
| `text_strong` on `control_hover` / `control_active` (button label) | 13.17 / 10.43 | 14.99 / 12.74 | Passes AA |
| `control_hover` / `control_active` on `panel` | 1.34 / 1.70 | 1.14 / 1.34 | The fill is a state cue beside the label, not the only carrier |
| Disabled (`theme::DISABLED_ALPHA`, 0.8) `text_dim` / `text` / `text_strong` on `panel` | 5.25 / 10.03 / 11.40 | 3.77 / 6.51 / 9.61 | Quiet, icon and default button labels |
| `on_fill` on hovered `primary` / `danger` | 16.75 / 5.39 | 17.49 / 4.76 | Passes AA: the hover fade is cut back where it would fall under 4.5:1 (`widgets::hovered_fill`) |
| Disabled primary or destructive label (`text_dim`) on its `raised` fill, over `panel` / `canvas` | 4.91 / 5.01 | 3.63 / 3.68 | Disabled is exempt from AA; the kit holds 3:1 |
| Disabled primary fill against the enabled `primary` / `danger` fill, over `panel` | 11.24 / 3.80 | 11.14 / 3.74 | The two states are told apart by fill, not only by opacity |
| Menu edge (`line_strong` at `window_outline`) on `canvas`; `raised` menu surface on `canvas` | 3.16; 1.23 | 2.03; 1.19 | Decorative edge |

| `primary` keyboard focus ring on `canvas` / `panel` / `raised` / `select` | 21.00 / 19.30 / 17.04 / 15.58 | 21.00 / 18.93 / 17.62 / 16.75 | Passes 3:1 (WCAG 1.4.11) on every surface a control sits on |
| `primary` ring against `accent` / `danger` fills | 4.08 / 3.21 | 3.59 / 4.12 | Not adjacent: the ring sits 2 points outside the control, so on both its sides it meets the surface (the 2-point gap is painted `canvas`, 1.09 from `panel` in dark, 1.11 in light), never the fill. Around a primary button the ring is the fill's own colour and is told apart only by that gap |
| `icon` / `icon_dim` on `canvas` | 16.83 / 8.33 | 5.33 / 3.23 | Passes 3:1 |
| `icon_dim` on `panel` (the ruled meter's ticks) | 7.65 | 2.91 | Light fails 3:1 |
| `line` on `canvas` / `panel` | 1.66 / 1.53 | 1.45 / 1.31 | Decorative separator and keycap edge only; never the sole carrier of information |

`tests/control_contrast.rs` measures every button state (quiet, icon, default, primary, destructive; rest, hover, pressed, disabled) in both modes from the palette tokens and the `widgets` functions: 4.5:1 for labels, 3:1 for disabled ones and between a disabled primary's fill and the enabled one; it also checks that the menu edge stands out more than `line` on `canvas`.

Categorical palette (kit: `theme::series()`, the active mode's `SeriesColors` with `color(i)` and `other`; `SeriesColors::DARK` and `SeriesColors::LIGHT` in `src/theme_mode.rs`), a separate kit item beside `Palette`, used only to tell chart series apart (principle 8). Apps do not supply it. `categorical::SERIES`, `categorical::OTHER` and `categorical::series(i)` remain as DEPRECATED aliases of the dark set.

Dark set: contrast is WCAG relative luminance on the suite's dark `canvas` `#000000`; every value passes the 3:1 minimum for graphics. The hues sit away from the pre-2.87 `danger` (pink), `success` (green) and `accent`: no hue is closer to them than ΔE 0.117 in OKLab. No two entries, `OTHER` included, are closer than ΔE 0.129 in OKLab under normal vision. The "CVD min ΔE" column is the smallest OKLab distance from that entry to any other entry (`OTHER` included) after simulating protanopia and deuteranopia (Machado et al. 2009, severity 1.0, applied to linear sRGB); the smallest value in the column, 0.128, is the palette's worst pair under either simulation. The earlier palette had a worst CVD pair of 0.002 (yellow and lime under protanopia) and violet and orchid at 0.018.

| Index | Value | Hue | On `canvas` | CVD min ΔE |
|---|---|---|---|---|
| 0 | `#7564F9` | indigo | 4.95 | 0.135 |
| 1 | `#B3F72F` | chartreuse | 16.26 | 0.129 |
| 2 | `#61A6F6` | blue | 8.29 | 0.134 |
| 3 | `#46DFFF` | cyan | 13.26 | 0.130 |
| 4 | `#CE5A36` | brick | 5.14 | 0.136 |
| 5 | `#73FBBE` | mint | 16.27 | 0.130 |
| 6 | `#D4A0A0` | dusty rose | 9.34 | 0.128 |
| 7 | `#C6B705` | mustard | 10.18 | 0.129 |
| `OTHER` | `#857F96` | neutral, for a remainder band such as "Other" | 5.47 | 0.128 |

The distances to `danger`, `success` and `accent` quoted above were measured against the pre-2.87 palette and have not been re-measured for the 2.87 hues.

Light set: darker, more saturated hues for the light `canvas` `#FFFFFF`. Index i is not the same hue as in the dark set, so an app must not assume a series keeps its hue across modes. Every value passes 3:1 for graphics on `canvas` and `panel`. Under normal vision no two entries, `other` included, are closer than ΔE 0.137 in OKLab, and no entry is closer than 0.122 to the light `accent`, `danger` or `success`; the hues are at least 18° apart in OKLab. The worst pair under the protanopia and deuteranopia simulation above is 0.133 (measured when the set was designed; the per-entry CVD column is not recorded for this set).

| Index | Value | Hue | On `canvas` / `panel` |
|---|---|---|---|
| 0 | `#074BFF` | blue | 6.07 / 5.47 |
| 1 | `#888E00` | olive | 3.55 / 3.20 |
| 2 | `#7F4573` | plum | 7.00 / 6.31 |
| 3 | `#138EDB` | azure | 3.55 / 3.20 |
| 4 | `#661E1D` | maroon | 11.88 / 10.70 |
| 5 | `#4003B9` | indigo | 10.87 / 9.80 |
| 6 | `#551A68` | purple | 12.11 / 10.91 |
| 7 | `#765700` | ochre | 6.70 / 6.04 |
| `other` | `#7D8486` | neutral grey | 3.81 / 3.43 |

### Syntax colours and diff fills

![Syntax colours](img/syntax.png)

Code is coloured by role, a separate kit item beside `Palette` like the series colours: `SyntaxRole` (sixteen roles, `SyntaxRole::ALL`), `SyntaxColors` (`DARK`, `LIGHT`; every role but plain has a colour) held in each mode as `Mode.syntax`, and `theme::syntax(role)` / `theme::syntax_colors()` for the active mode (`ui-kit-gpui/src/syntax.rs`). Plain text is the palette's `text`. Apps do not supply them; a highlighter maps its captures to roles and passes spans to the diff view. Each role has a minimum contrast (`SyntaxRole::min_contrast`): 3 for comment, 4.5 for every other.

| Role | Dark | Light | Role | Dark | Light |
|---|---|---|---|---|---|
| keyword | `#BE9AFF` | `#9431FD` | variable | `#E6E6E6` | `#303030` |
| type | `#00BCDB` | `#00798E` | parameter | `#D09CC3` | `#9F5390` |
| function | `#83ABFF` | `#205EFF` | property | `#87AEE5` | `#2F6EC0` |
| string | `#77BE46` | `#407C00` | operator | `#ACACAC` | `#5C5C5C` |
| number | `#FF8F35` | `#AC5700` | punctuation | `#969696` | `#686868` |
| constant | `#FF84BB` | `#D40082` | attribute | `#D6A500` | `#8A6900` |
| comment | `#7A7A7A` | `#6F6F6F` | tag | `#FF87A3` | `#D90061` |
| plain | `text` | `text` | escape | `#CAA85F` | `#8C6800` |

The hued roles were solved for a contrast target on `panel` (the method under the palette table): 8.5 in dark and 4.6 in light, so every role carries the same weight; `variable` is `text`, and comment, operator and punctuation are neutral greys (comment 4.5 in both modes, operator 8.5 / 6.0, punctuation 6.5 / 5.0).

The diff view's fills are `DiffFills` (`DARK`, `LIGHT` in `src/diff_view_row.rs`, read through `DiffFills::active()`), the hue multiplied by alpha over `canvas`:

| Use (`DiffFills` field) | Hue | Dark | Light |
|---|---|---|---|
| Added / removed line (`line`) | `success` / `danger` | 0.13 | 0.10 |
| Changed words inside a line (`word`) | `success` / `danger` | 0.22 | 0.18 |
| Filler row opposite a missing line (`filler`) | `line` | 0.28 | 0.35 |
| Search match (`hit`) | `accent` | 0.30 | 0.24 |
| Current search match (`hit_current`) | `accent` | 0.70 | 0.55 |
| Fold row (`fold`) | `panel` | 0.6 | 0.6 |

Measured contrast (WCAG relative luminance, `theme::contrast`) of each role over `canvas`, `panel`, the added line, the removed line, the added word and the removed word (the fills blended over `canvas` at the strengths above). Dark, then light; `!` is under the role's minimum.

| Role | Dark | Light |
|---|---|---|
| plain (`text`) | 16.83 / 15.47 / 15.08 / 15.09 / 13.28 / 13.33 | 13.20 / 11.89 / 11.50 / 11.05 / 10.25 / 9.53 |
| keyword | 9.26 / 8.51 / 8.29 / 8.30 / 7.31 / 7.33 | 5.10 / 4.60 / 4.44 ! / 4.27 ! / 3.96 ! / 3.68 ! |
| type | 9.22 / 8.47 / 8.26 / 8.26 / 7.28 / 7.30 | 5.09 / 4.59 / 4.43 ! / 4.26 ! / 3.95 ! / 3.68 ! |
| function | 9.23 / 8.49 / 8.27 / 8.28 / 7.29 / 7.32 | 5.11 / 4.61 / 4.45 ! / 4.28 ! / 3.97 ! / 3.69 ! |
| string | 9.24 / 8.49 / 8.28 / 8.28 / 7.29 / 7.32 | 5.12 / 4.61 / 4.46 ! / 4.29 ! / 3.98 ! / 3.70 ! |
| number | 9.23 / 8.49 / 8.27 / 8.28 / 7.29 / 7.31 | 5.10 / 4.60 / 4.44 ! / 4.27 ! / 3.96 ! / 3.68 ! |
| constant | 9.27 / 8.52 / 8.31 / 8.31 / 7.32 / 7.34 | 5.09 / 4.59 / 4.44 ! / 4.26 ! / 3.96 ! / 3.68 ! |
| comment (min 3) | 4.89 / 4.50 / 4.38 / 4.39 / 3.86 / 3.88 | 5.02 / 4.53 / 4.38 / 4.21 / 3.90 / 3.63 |
| variable | 16.83 / 15.47 / 15.08 / 15.09 / 13.28 / 13.33 | 13.20 / 11.89 / 11.50 / 11.05 / 10.25 / 9.53 |
| parameter | 9.23 / 8.48 / 8.27 / 8.27 / 7.28 / 7.31 | 5.10 / 4.60 / 4.45 ! / 4.27 ! / 3.96 ! / 3.69 ! |
| property | 9.22 / 8.47 / 8.26 / 8.26 / 7.28 / 7.30 | 5.11 / 4.60 / 4.45 ! / 4.27 ! / 3.96 ! / 3.69 ! |
| operator | 9.25 / 8.50 / 8.29 / 8.29 / 7.30 / 7.33 | 6.69 / 6.03 / 5.82 / 5.60 / 5.19 / 4.83 |
| punctuation | 7.10 / 6.53 / 6.36 / 6.37 / 5.61 / 5.62 | 5.57 / 5.02 / 4.85 / 4.66 / 4.33 ! / 4.02 ! |
| attribute | 9.24 / 8.50 / 8.28 / 8.29 / 7.30 / 7.32 | 5.12 / 4.61 / 4.46 ! / 4.29 ! / 3.98 ! / 3.70 ! |
| tag | 9.25 / 8.50 / 8.29 / 8.29 / 7.30 / 7.32 | 5.09 / 4.59 / 4.44 ! / 4.26 ! / 3.95 ! / 3.68 ! |
| escape | 9.28 / 8.53 / 8.31 / 8.32 / 7.32 / 7.35 | 5.12 / 4.61 / 4.46 ! / 4.29 ! / 3.98 ! / 3.70 ! |

Misses: none in dark. In light every hued role is under 4.5 on all four diff fills (4.43 to 4.47 on the added line, 4.26 to 4.29 on the removed line, 3.95 to 3.98 and 3.68 to 3.70 on the words), and punctuation is under it on both words (4.33, 4.02): the light roles were solved to 4.6 on `panel` for vividness, which leaves no room for a tinted background. Every role passes over `canvas` and `panel` in both modes. Section 12 lists the light diff-fill contrast as open.

Commit-graph lane colours are the categorical palette above (`commit_graph::lane_color`): lane colour index i is `theme::series().color(i)`, wrapping after eight, so a long history reuses the set; lanes at or beyond the lane cap draw `series().other`. A selected commit's ring is `text_strong`; the head's ring uses the lane's own colour. Index i is a different hue in each mode, as in the series tables.

## 4. Typography

One family in two real weights. Disk Cleanup uses Bahnschrift, the DIN face shipped with Windows, as a variable font: weight 400 for body, 600 for emphasis. The family is the first name of `Theme::body_preference` that the text system knows (Disk Cleanup passes Bahnschrift, then Segoe UI); if none is found the last name is used anyway.

Icons come from Phosphor (regular weight, MIT), bundled in the kit as `assets/Phosphor.ttf` (license in `assets/Phosphor-LICENSE.txt`). The kit registers it in `theme::install` and sets it as the font of a glyph element (`icons::glyph`), centred exactly on its box with no shift.

Text is centred in its line box and is not lowered either. Decided by the user: icons and text are both centred exactly, and the kit has no baseline shift; the basis is a capture measurement at 150% scale taken during the UI-kit audit, which found text already centred. Fixed line heights are `text::LINE_BODY` (18, the text field's line) and `text::LINE_SMALL` (16, small text such as the key legend and table header labels).

Decided (formerly an open question, density): the suite has one compact density and no roomier preset; body text is 13 (`text::BODY`, 13.5 before 2.90) on 22-point rows (26 before 2.92, VS Code Explorer density), and icons in buttons are 15 (`text::ICON`, 17 before 2.90), toward macOS's 12-13 point body.

| Role | Size | Weight | Colour |
|---|---|---|---|
| Screen title (welcome) | 28 | strong | `text_strong` |
| Inspector item name, dialog title | 20 | strong | `text_strong` |
| Section title ("Marked for removal") | 16 | strong | `text_strong` |
| Column header (`columns::header`), current path segment | 13 | strong | `text_strong` |
| Table header label (`table::header_cell`) | 11.5 | medium (500) | `text_dim` |
| Body, buttons, row names (`text::BODY`) | 13 | regular | `text` |
| Glyph in an icon button, app mark (`text::ICON`) | 15 | regular | per component |
| Row size number / unit | 13.5 / 11.5 | regular | by magnitude / `text_dim` |
| Small: paths, byte counts, key legend | 11.5 | regular | `text_dim` |
| Big value (inspector) | 40 number, 18 unit | strong / regular | `text_strong` / `text_dim` |
| Big value (scanning) | 64 number, 26 unit | strong / regular | same |
| Code and hashes (diff view, commit hashes), `text::MONOSPACE` | 12.5 | regular | `text` / `text_dim` |

Monospace is the only second family, used for code and commit hashes: the first of `diff_view::MONO_PREFERENCE` that the text system knows (Cascadia Mono, then Consolas, then Courier New; the last is used when none is found), resolved once in `src/diff_view_render.rs`; `diff_view::MONO_PREFERENCE` is public, so an app that sets a hash or path in monospace uses the same list. Column widths in the diff view come from the measured advance of that family, so it must be monospace.

Rules:

- Emphasis is weight and brightness, never italics or capitals. All labels are sentence case.
- A number and its unit are separate marks. The unit sits in a fixed 24-point slot so units line up down a column, and the number is right-aligned against it.
- In a big value, the unit shares the number's baseline.
- Size text brightness encodes magnitude: GB and above `text_strong`, MB `text`, KB and B `text_dim`.

## 5. Spacing and shape

| Token | Value |
|---|---|
| Edge inset (`space::EDGE`) | 14: the title row's inset (`chrome::TITLE_INSET`), the status bar's side padding, and the column header's side padding and empty-folder note inset (`columns`) |
| Item spacing | 8 horizontal, 6 vertical |
| Button padding | 10 x 5; minimum control height 28 |
| Full-width inspector button | 32 high |
| Row inset | 6 horizontal, 1 vertical inside the 22 row (a 20-high fill around the 18 body line) |
| Inset padding (`space::INSET_PAD`, `INSET_PAD_Y`): the dialog's item list | 12 horizontal and around it, 8 vertical |
| Menu margin / gap before a menu shortcut (`space::MENU_MARGIN`, `MENU_SHORTCUT_GAP`) | 4 / 24 |
| Window margin (`space::WINDOW_MARGIN`) | 20: the clear space a dialog keeps from the window edges (`dialog::backdrop`); Git's branch picker and repository switcher keep it at their sides and bottom |
| Radius: keycaps, check badge, checkbox box (`radius::MARK`) | 4 |
| Radius: rows, menu rows, bars, graph frames (`radius::ROW`) | 6 |
| Radius: buttons, rail items, text and number fields (`radius::BUTTON`, `FIELD`) | 6 |
| Radius: tooltips (`radius::TIP`) | 8 |
| Radius: insets (`radius::INSET`) | 12 |
| Radius: cards, menus (`radius::CARD`, `MENU`) | 10 |
| Radius: dialogs (`radius::DIALOG`) | 12 |
| Segmented control: track / segment (`segmented::SEGMENTED_RADIUS`, `SEGMENT_RADIUS`) | 6 / 4 |
| Radius: meters (`radius::METER`), half the meter's height | 2 |
| Dialog padding (`space::DIALOG_PAD`) and content width (`space::DIALOG_WIDTH`) | 16; 520, so `confirm_panel` is 552 wide outside, at most the window's width less the window margin on each side |
| Popover width and padding (`space::POPOVER_WIDTH`, `POPOVER_PAD`): `dialog::popover_panel`; gap to what it is about (`dialog::POPOVER_GAP`): `dialog::popover_layer` | 440 wide outside; 8 padding; 4 gap |
| Meter height | 4 |
| Strokes (`theme::stroke`) | 1 hairline (rules, edges, separators, dividers); 1.2 icon (file outline, chevrons, window-button glyphs); 1.6 mark (ticks); 2 bold (enter arrow) |
| Disabled (`theme::DISABLED_ALPHA`) | 0.8 opacity on every disabled control and menu row |

Shadows (`ui-kit-gpui/src/elevation.rs`) are two layers of black, y offset / blur: level 2 is 0.25 / 0.75 and 2 / 6 (cards, tooltips), level 3 is 0.375 / 1.5 and 3 / 12 (menus), level 4 is 0.5 / 2 and 4 / 16 (dialogs). The two layers' alphas are 0.02 and 0.04 in light, 0.06 and 0.12 in dark. Buttons and fields cast none, focused or not (the focused text field's inset glow was removed in 2.90; `elevation::focus_glow` stays in the kit, used only by Git's Cite comment block, section 6).

## 6. Components

"Kit" means the component is in `ui-kit-gpui` (Core), which Disk Cleanup, Task Manager, Start, Audio Recorder and Git use. "Pattern" means it is built in the app from kit parts and is described here so it can be rebuilt consistently; Disk Cleanup's patterns live in `src/`, and those marked "pattern, Audio Recorder" live in Audio Recorder's `src/`.

The kit entries and sections 3 to 5 describe the kit in this repository from version 2.55 on: the measure mark, keycaps, outlined default buttons, unboxed icon buttons, the darker dark surfaces, the three-step radius scale and the 16-point section title. Tag `v0.4.0` carries them; all four apps build on `v0.4.1`, which adds the icon button's hover edge.

### Title bar (kit: `chrome::title_bar`, `title_content`, `top_row`, `content_top`, `title_slots`, `sidebar_cell`, `drag_region`, `window_controls`, `app_mark`, `breadcrumb`, `leading_inset`, `leading_inset_from`, `window_edges`, `TitleBarState`)

Two layouts share the same parts.

- Classic: one full-width `panel` bar. App content on the left, app actions right-aligned, then minimize, maximize/restore, close. The app fills `title_content()` (the inset row) and passes it to `title_bar`, which adds the window buttons. No suite app uses it now; the showcase shows it with `SHOWCASE_TITLE=classic`. Unchanged by the seamless layout.
- Seamless: the sidebar runs to the window's top edge and each column owns its own top row (`top_row`, 36 high (`chrome::TITLE_HEIGHT`), a drag region; on macOS `traffic_light_position()` centres the 14-high lights in it, 11 from the top). The sidebar's row holds `app_mark` (the app glyph at 15 (`text::ICON`) in `accent`, the name strong in `text_strong`), indented by `leading_inset()` (14, or 86 on macOS for the traffic lights) or the sidebar's text inset if larger. The content's row holds a `breadcrumb` (segments separated by `›`, earlier ones in `text_dim` at their full width, the last strong in `text_strong` and the one that truncates with an ellipsis when the row is short), the page's actions, then `window_controls(window, surface)`, which draws the three window buttons over the surface they sit on (the content's `canvas`). The showcase uses this layout (`examples/showcase/window_frame.rs`).
- Seamless parts: `sidebar_cell(width)` is the sidebar's cell of a top row: `width` wide, full height, `panel` fill and no line of its own (separation is tone or a hairline, never both; since 2.90 the cell no longer draws a 1 px `line` on its right), children centred vertically 8 apart (`space::ITEM_X`). `title_slots(leading_x, lead, actions)` is the content's cell: it starts `leading_inset_from(leading_x)` in (`leading_inset()` less the `leading_x` the sidebar already covers, at least 14), the `lead` slot takes the remaining width and clips, and the `actions` slot follows with 14 (`TITLE_INSET`) on both sides and 8 between actions, shrinking and clipping before it pushes the window buttons. `content_top(id, state, window, leading_x, lead, actions)` is a whole content row: `top_row`, `title_slots`, then `window_controls(window, canvas)`.
- The app keeps one `TitleBarState` for the drag on macOS and Linux. Every top row, or any element wrapped in `drag_region`, drags the window and double-click toggles maximize (on Windows through gpui's `WindowControlArea::Drag`, `Min`, `Max`, `Close`). Widgets placed in it take clicks first.
- Window buttons (46 wide, `WINDOW_BUTTON_WIDTH`): glyph in `text_dim`; hover fills `raised_hover` with a `text_strong` glyph; close hover fills `danger` with an `on_fill` glyph. Each has a tooltip. The glyph's hover state comes from the button's own hitbox, so a menu or popup lying over a window button does not light its glyph.
- Edges: a 1 px outline in `line_strong` at `fills().window_outline` (0.6 dark, 0.55 light) is drawn when not maximized. On Windows the OS frame (border and caption colour) is kept in the chosen mode by `frame` (section 11). On Windows the OS hit test provides the resize borders; on Linux and FreeBSD a 5-point grip on every side and corner starts a resize and shows the matching cursor. Disabled while maximized.
- Every suite app uses the seamless layout. The top rows have no fill of their own and sit on `canvas`, except Task Manager's rail row, and each passes `canvas` to `window_controls`:
  - Task Manager (`src/views.rs`): the rail column's top row is 52 wide (`RAIL_WIDTH`) and, except on macOS where the traffic lights sit there, holds a `sidebar_cell(RAIL_WIDTH)` with only the app glyph (`glyph::CHART_LINE` at 17, `text::ICON`, in `accent`), centred. The content's row is `content_top` with `leading_x` 52: from 14 in (`TITLE_INSET`), the breadcrumb "Task Manager › Processes" or "Task Manager › Performance", then, 8 apart (`space::ITEM_X`) and inset 14 on both sides, "Restart as administrator", the filter field and "New group" (Processes only) and the update speed, then the window buttons.
  - Disk Cleanup (`src/chrome.rs`), which has no sidebar: one row holding `app_mark` (`glyph::TRASH`, "Disk Cleanup") at `leading_inset()`, then, 24 later (`PATH_GAP`), the clickable path and its actions (Rescan, Scan another…) 8 apart, 14 before the window buttons. **Quick Fixes** is available in the title bar on every scanner screen. The path and scan actions appear when a tree is loaded.
  - Audio Recorder and Start: section 6, "Title bar and tools row" and "Settings page".
  - Git: section 6, "Title status and actions".

### Path (pattern)

Segments separated by `\` in `line_strong`. The folder that is the first column is strong; the selected item is `text`; other ancestors are `text_dim`. Clicking a segment goes there. When the bar is too narrow the path is cut short; the actions never move.

### Column and row (kit: `columns::header`, `row` with `Row`, `empty_note`; the column strip, scrolling, sorting and row menu are a pattern in `src/columns.rs`)

The kit draws one header and one row from plain values (name, size text, share, flags, highlight offset); the caller adds listeners and test selectors. Column width and header and row heights live in `columns`; the share-bar strengths come from `theme::fills()` (section 3), and `columns::BAR_REST`, `BAR_FOCUSED`, `BAR_MARKED` remain as DEPRECATED aliases of the dark values. The bar is the measure mark: a solid fill in the accent's hue, `canvas` blended toward `accent` at that strength, with no line along its bottom (the 2-high `accent` line was removed in 2.87; `columns::BAR_EDGE` and `BAR_EDGE_FOCUSED` remain as unused constants). Marking blends the fill toward the marked fill (`canvas` toward `danger`). Bar strengths in the table are dark / light.

- Header: folder name (strong, truncated) left, total size right in `text_dim`, 1 px `line` under it; its right padding is the row inset plus the chevron slot, so the total lines up with the row sizes below. 10 left of the size, the sort order in small (11.5) `text_dim`: "Size ↓", "Name" or "Modified ↓". Hover fills the header with `raised`, pressed `select`; it shows a pointing hand and the kit tooltip "Sorted by size, largest first. Click to sort by name, A to Z."; click cycles the order.
- Row anatomy, left to right: share bar behind everything, icon (centre at 15), name from 30 (truncated), size number, unit slot, chevron for folders. The chevron slot is reserved on file rows too, so sizes stay aligned.
- Each folder keeps its own sort order, chosen by a header click or Ctrl+S on the focused column, and cycling Size (largest first, the default) -> Name (A to Z, case-insensitive) -> Modified (newest first, unknown dates last) -> Size. Keys, the selection and scrolling follow the displayed order; share bars stay proportional to size in every order. Only visible rows are laid out.
- Accessibility annotations (row in `columns::row`, header label in `src/columns.rs`): the header carries role button and the label "<folder>, sorted by <order>", with the order worded as in the tooltip ("size, largest first"). A row carries role list box option and the item's name; it is selected when it is its column's selected row and toggled on when it is marked. Section 10 says what is actually exposed.

| State | Background | Bar | Text | Extra |
|---|---|---|---|---|
| Resting | none | toward `accent` 0.19 / 0.14 (`column_bar_rest`) | `text` | |
| Hover | `panel` | toward `accent` 0.19 / 0.14 | `text` | Tooltip: name, size, share |
| Selected, column not focused | `raised` | toward `accent` 0.19 / 0.14 | `text` | Marks the path through earlier columns |
| Selected, column focused | `select`, no outline (fill only, as tree rows) | toward `accent` 0.36 / 0.30 (`column_bar_focused`) | `text_strong` | Exactly one row on screen has this state |
| Marked | as above | toward `danger` 0.23 / 0.18 (`column_bar_marked`) | `danger_text` | Icon replaced by a filled check badge |
| Unreadable | as above | as above | name, then 6 after it the Phosphor warning glyph (U+E4E0) at 13.5 in `danger_text` | Inspector explains |
| Empty folder | | | "This folder is empty." / "This folder could not be read." in `text_dim` | |

### Value with unit (kit: `widgets::ValueUnit`, `widgets::big_value`)

`ValueUnit` is a right-aligned number and a left-aligned unit in a fixed slot (`layout::UNIT_SLOT`, 24, including a gap before the unit, `unit_gap`, which is 5 (`widgets::UNIT_GAP`) unless the caller sets it; a 0 slot has no gap). Task Manager's figure grid sets `unit_gap` to `big_value_gap` at its figure size, so fixed and live figures have the same gap. `big_value` lays out a large number with a smaller unit on a shared baseline, separated by `big_value_gap(number_size)`, 0.16 of the number size; because gpui has no text baselines in layout, the unit is offset by the body font's metrics measured in `theme::install`.

### Meter (kit: `widgets::meter`)

A 4-high track in `raised` with a fill from the left. Minimum visible fill is 2 points (`widgets::METER_MIN_FILL`) so a non-zero value never looks empty. Used with a label row above it: what the share is of (dim, left) and the percentage (right). Also used as a progress bar: the status bar's delete progress is a 160 x 4 `meter` in `success`.

`widgets::ruled_meter` is a `meter` with a scale under it: 2 below the track (`widgets::RULE_GAP`), a 4-high row (`RULE_HEIGHT`) of eleven 1-point ticks in `icon_dim`, one every tenth from 0 to 100%, so a share can be read against the scale. Use it where the meter is the main reading of a panel; a progress bar stays a plain `meter`. No suite app uses it yet; the showcase shows it.

### Keycap (kit: `widgets::keycap`, `keycaps`)

A key drawn as a key: small text (11.5 on a 16 line) in `text_dim`, 5 horizontal padding (`widgets::KEYCAP_PAD_X`), a `raised` fill, radius 4 (`radius::MARK`). `keycaps("Shift+Del")` splits a shortcut at each `+` into keycaps 3 apart (`KEYCAP_GAP`); a shortcut with an empty part (a `+` key itself) stays one keycap. The shortcut button uses it; the key legend and menu shortcut hints are still plain text.

### Buttons (kit: `widgets::primary_button`, `button`, `row_action`, `shortcut_button`, `quiet_button`, `quiet_glyph_button`)

![Buttons](img/buttons.png)

| Variant | Look | Use |
|---|---|---|
| Primary | Filled with `primary`, strong `on_fill` text | The one reversible main action in a view ("Move 3 items to Recycle Bin...") |
| Primary, destructive | Filled with `danger`, strong `on_fill` text | Only the irreversible action, only inside its confirmation |
| Default | No fill, 1 px `primary` edge, `text_strong` | Everything else |
| Row action | Filled with `primary` like Primary (same hover, pressed, disabled fill and focus ring), no edge, `on_fill` text at `text::SMALL` (11.5) medium, 22 high (`widgets::ROW_ACTION_HEIGHT`), radius 4 (`radius::MARK`), 8 side padding (`space::ITEM_X`); disabled (`row_action(.., false)`): the disabled fill at `theme::DISABLED_ALPHA`, no tab stop, a press does not take focus | The action of one row in a list, placed by the caller over the row's end (Git's Cite "Send") |
| Quiet | No frame, `text_dim`, control height (`space::CONTROL_HEIGHT`, 28) with the label centred; hover fills `control_hover` with `text_strong`, pressed `control_active` | Secondary links ("Open", "Show in Explorer", "Rescan") |
| Quiet with glyph | Quiet, with a leading Phosphor glyph at 13 (`text::BODY`) and a 6-point gap (`widgets::QUIET_GLYPH_GAP`); the glyph takes the text colour, so it follows the hover and press | A secondary global action that needs a marker (Task Manager's "Restart as administrator" with `glyph::SHIELD`) |
| With shortcut | Default, full width, the key right-aligned as keycaps (`widgets::keycaps`), at least 8 (`space::ITEM_X`) after the label | Actions that have a key |

Every button variant has radius 6 (`radius::BUTTON`, 24 before 2.90). Labels never wrap: a label wider than its button is cut with an ellipsis (primary, default, quiet and shortcut buttons; the shortcut key is never cut). States of the default and shortcut buttons: hover fills `control_hover`; pressed `control_active`; pressed also sets the label to `text_strong`; disabled is at 0.8 opacity (`theme::DISABLED_ALPHA`). A disabled primary or destructive button drops its `primary` or `danger` fill: it fills `raised` with a 1 px `line` edge and a `text_dim` label (`widgets::DisabledFill`), also at 0.8 opacity, so it cannot be mistaken for an enabled one. On hover, primary and destructive buttons move their fill and edge up to 0.10 toward `canvas` (`widgets::PRIMARY_HOVER_FADE`, `widgets::hovered_fill`, less where the label would fall under 4.5:1); pressed, the fill darkens (toward the `on_fill` ink when that is darker, toward black otherwise) as far as its label keeps 4.5:1 (`widgets::pressed_fill`, section 3). An action that opens a confirmation ends with an ellipsis.

Focus and keys: every enabled button, icon button included, is a Tab stop; a disabled one is skipped. Reached with the keyboard it shows the focus ring: a 2-point `primary` ring 2 points outside the button, its corners following the button's radius, with the gap left clear so whatever is behind the button shows through and nothing is filled under it. It is an absolutely placed child of the control (`src/focus.rs`) and takes no layout space; the control does not clip its own content, so its own clipping cannot cut the ring, while a scrolling or clipping ancestor still does. Hover never uses this colour or width on an edge. Space or Enter presses it. A click acts without leaving focus on the button: a focused text or number field gives up focus (and commits) to the nearest focus home (the dialog, or the app's root when the app marks it), and focus that was already on the button's dialog or the app's root stays there. A button can shrink in a tight row when the caller lets it; the ring does not stop it.

### Icon button (kit: `widgets::icon_button`, the `glyph` module)

A 36 x 28 button (`widgets::ICON_BUTTON_WIDTH` by `space::CONTROL_HEIGHT`), the height of every other control, painted by the kit with one Phosphor glyph at 15 (`text::ICON`) centred in it. It is unboxed at rest, so a toolbar reads as a row of glyphs rather than tiles: no fill and no edge, glyph in `text`; hover fills `control_hover` with `text_strong`, the quiet button's hover; pressed `control_active`; disabled 0.8 opacity; radius 6 (`radius::BUTTON`). The glyph takes the button's text colour unless a colour is passed (Audio Recorder passes `danger` for record, `danger_text` for a muted track, `accent` for solo and snapping, `success` for the track that is playing alone). It has no label, so the caller always attaches a tooltip naming the action and its key, and the label through `labelled` (the button already carries role button). `glyph` holds the codepoints in use; add one there when a new icon is needed. Disk Cleanup uses no icon buttons.

### Spinner (kit: `spinner::spinner`)

Shows that work of unknown length is running. A 2-point arc on a circle of the given size less 1 point on each side, rotating once a second while its sweep breathes up to 240 degrees, in the colour the caller passes; the caller supplies the seconds clock and keeps requesting frames while it shows. Start's status slot uses it at 14 in `text_dim`; Disk Cleanup's scan still draws its own copy (14, `text`) until it moves to a kit release that has it.

### Dither motion (kit: `dither`, `dither_wave`, `dither_meter`, `dither_reveal`, `dither_controls`)

![Dither motion](img/dither.png)

A family of effects drawn as ordered dither (an 8 x 8 Bayer matrix): a level between 0 and 1 decides how many cells of a grid are lit, so an effect thins out instead of fading. They are additions beside the meter, spinner and segmented control, which stay as they are; no suite app uses them yet, the showcase's Dither motion page shows them all. Each is a stateless function: the caller owns the seconds clock, a `dither::Surface` per effect and any small state, and keeps requesting frames while an effect runs. Every effect is a layer or element that takes no input, so it never blocks a click.

- How it is drawn: gpui has no shader hook at the pinned rev, so `dither::halftone` renders the cells of one element into one image per frame at device resolution, with the cells snapped to device pixels, and hands it to the window. A cell is 2 points (3 for the card wave).
- Colour (`dither_wave::Spectrum`): `tone(colour)` keeps close to a palette role and is the default, `ink(colour)` is that exact colour for use over a filled button, `rainbow(hue)` runs through the hues by depth and is for rare moments.
- Wave (`dither_wave::Wave` with a `Shape`): a front leaves an origin, lights cells behind it and fades where it has passed, lingering a little at the rim; up to three waves overlap. `Shape::CONTROL` is for a button (1.5 s, from the centre, corners of `radius::BUTTON`), `Shape::CARD` for a card whose content changes (3.4 s, from near the bottom edge, with a soft glow from the lit cells).
- Click ripple (`dither_wave::Ripple`): a sparse ring leaves the point that was clicked, reaches 90 points and is gone in 0.55 s. For a button or row whose action is instant.
- Working button (`dither_meter::working_layer`): while the action a button started is running, two streaks run round its rim and the cells shiver; the label changes to say what is happening, and a `Shape::CONTROL` wave marks the result. Over a filled button it is drawn in the `on_fill` ink.
- Progress (`dither_meter::progress`): a 10-high track (`PROGRESS_HEIGHT`) in `raised` with the meter's radius; the value is a bright front and the fill behind it stays lit at half density with a slow swell.
- Busy (`dither_meter::busy`, 24 by default, `BUSY_SIZE`): for work of unknown length, a pulse leaves the middle of a disc and fades before the edge, a second one half a cycle behind, 1.25 s a cycle. It reads from 24 up; below that use the spinner. `dither_meter::busy_bar` is the same idea on the progress track: a field that flows along the bar.
- Skeleton (`dither_reveal::skeleton` with `Bar`s): placeholder bars that shimmer while content loads. `dither_reveal::cover` then resolves the content along a diagonal front with an edge in the given colour, in 0.9 s (`RESOLVE_TIME`), and dissolves it the same way backwards; it paints the surface colour over the content, so it needs a flat surface behind it.
- Toggle (`dither_controls::toggle` with `Switch`): a 44 x 24 track in `raised` with an 18 knob in `text_strong`. On a change the knob glides in 0.4 s (`TOGGLE_TIME`) while a wide dither front sweeps the track in 0.55 s (`TOGGLE_FILL_TIME`), sparse at its leading edge and thickening into a solid fill in the `accent` tone; switching off runs it backwards. It has no focus ring, role or keys yet (section 10).
- Wake (`dither_controls::wake`): behind a highlight that glides to another segment, a sparse wake between the old and new place fades in 0.7 s (`WAKE_TIME`).
- Pointer light (`dither_controls::pointer_light`): a faint dithered light within 70 points of the pointer over a list or card. It is an option for a surface with few rows; it is too busy for a dense table.

### Skeleton (kit: `skeleton`)

Stands in for a list whose rows are loading, in the shape they will have, so the surface keeps its size when they arrive. `bar(width)` is an 8-high (`BAR_HEIGHT`) fully rounded bar in `line_strong`; `row(i)` is a 28-high (`space::CONTROL_HEIGHT`) row with 8 side padding holding a title bar at 62, 44, 71 or 53% of the row (by `i`) and a 40-wide detail bar at the right end, 8 apart. The caller wraps the placeholders, sets their opacity to `pulse(now)` (40% to 100% over 1.6 s, `PULSE`), keeps requesting frames while they show and gives the wrapper an aria label naming what is loading. Git's Cite dialog uses it for its thread list.

### Divider (kit: `widgets::divider`)

A 1 x 18 (`widgets::DIVIDER_HEIGHT`) vertical rule in `line` that separates groups of icon buttons in a toolbar row. The row's gap provides the space around it.

### Segmented control (kit: `widgets::segmented`, `Segment`; code in `src/segmented.rs`)

One rounded track holding mutually exclusive choices, for tabs and toggles instead of a row of separate buttons. `segmented(id, items, active, on_select)` takes `Segment`s (`Segment::new(label)`, optional `.tooltip(text)` and `.enabled(bool)`), the index of the active one and a callback that receives the chosen index. Track: `raised` fill, radius 6 (`SEGMENTED_RADIUS`), 2 padding (`SEGMENTED_PAD`), 24 high (`SEGMENTED_HEIGHT`), no edge. Segment: 8 side padding (`SEGMENT_PAD_X`), full track height less the padding (20), radius 4 (`SEGMENT_RADIUS`), body 13 medium (500); the active one is filled `select` with `text_strong` text, the others have no fill and `text_dim` text, brightening to `text` on hover. A disabled segment is at 0.8 opacity (`theme::DISABLED_ALPHA`) and does not react. Each enabled segment is a Tab stop with the button's focus ring (radius 4); Space or Enter, or a click, calls `on_select` with its index. Role tab list on the track, tab with the selected state on each segment. Its tooltip is the selectable kit tooltip.

### Tooltip (kit: `widgets::tip`, `Tip`, `tip_surface`, `TIP_MAX_WIDTH`; code in `src/tip_text.rs`)

One look for every tooltip in the kit: `tip(text)` (used by buttons, icon buttons, rail items, column headers and rows, table cells, paths, window buttons and segmented controls) and the graph hover boxes all draw `tip_surface()`: `panel` fill, 1 px `line` edge, radius 8 (`radius::TIP`), the level 2 shadow, 8 by 4 padding (`space::ITEM_X`, `widgets::TIP_PAD_Y`), small 11.5 text in `text`. The graph hover box stays on one line; a `tip(text)` wraps at 360 (`TIP_MAX_WIDTH`).

Selectable (since 2.90): the kit attaches `tip` with gpui's `hoverable_tooltip`, so the tooltip stays open while the pointer is over the tooltip itself, and its text is read-only selectable text over an I-beam: drag selects, Shift+click extends, double-click selects a word, triple-click selects all; the selection is filled `select`. The first press in a tooltip moves focus into it; then Ctrl+C copies the selection and Ctrl+A selects all (Cmd on macOS; key context `KitTip`). When the pointer leaves the tooltip, focus goes back to the element that had it before the press (or the window is blurred when nothing had it). An app opts in per call site by attaching `tip(..)` with `.hoverable_tooltip(..)` instead of `.tooltip(..)`; with `.tooltip(..)` the same view shows but closes when the pointer leaves the trigger, so it cannot be reached.

Which to use: buttons, icon buttons, rail items, column headers, paths, window buttons and segmented controls use `.hoverable_tooltip(tip(..))`. Rows and cells of dense lists (`columns::row`, tree rows and table cells) use plain `.tooltip(tip(..))`: a hoverable tooltip opens under the pointer and stays open while hovered, so moving down a 22-high list lands on it and it blocks hover and clicks on the next rows.

### Radio (kit: `dialog::radio`, `radio_enabled`, `radio_group`, `on_select`)

The checkbox's row with a round mark: a 14-point `raised` circle with a 1 px `text_dim` edge, holding a 6-point `text_strong` dot when chosen, label in `text`; hovering the row fills the mark `raised_hover` and brightens the label, and pressing it fills the mark `select`. `radio_enabled(.., false)` draws it disabled: 0.8 opacity, no hover or press, not a Tab stop, and clicks do not reach it. Role radio button, toggled state follows the dot. The caller keeps which option is chosen and handles the choice with `on_select`, which a click, Space and the arrow keys all reach.

`radio_group` wraps the radios of one choice (role radio group, with the caller's label). Each radio is a Tab stop with the button's focus ring around it. Up / Left and Down / Right move to the previous and next radio of the same group and select it, as Windows and WAI-ARIA do, wrapping at the group's ends. Space selects the focused radio; Enter does not, so it still reaches the dialog's default button. A radio keeps its own focus while it is selected, so a choice never moves focus out of a dialog; a dialog's initial focus therefore never sits on whichever radio is chosen.

### Text field (kit: `text_field::TextField`, `text_field::bind_keys`)

A single-line field, `space::CONTROL_HEIGHT` high and as wide as its parent: `control` fill, radius 6 (`radius::FIELD`), 8 horizontal padding, body text in `text` on an 18 line (`text::LINE_BODY`), placeholder in `text_dim`, and a 1 px `control_line` edge at rest. While focused it has a 1 px `primary` edge, no glow, and a 1-point caret in `text_strong`; the selection is filled with `select`. Typing and IME composition (the composing text is underlined), Left / Right / Home / End with Shift to select, Ctrl+Left / Ctrl+Right (Alt on macOS) to move the caret by word and Ctrl+Shift+Left / Ctrl+Shift+Right (Alt+Shift) to extend the selection by word, Backspace, Delete, Ctrl+Backspace / Ctrl+Delete (Alt on macOS) to delete to the previous / next word start (a selection is deleted instead), select all, copy, cut and paste (line breaks become spaces), click and drag to select. Double-click selects the word, or the whitespace or punctuation run, under the pointer, and dragging after it extends the selection by words; triple-click selects all. Undo is Ctrl+Z (Cmd+Z), redo is Ctrl+Y or Ctrl+Shift+Z (Cmd+Y or Cmd+Shift+Z), each step restoring text, caret and selection and reporting Changed. Consecutive typing is one step that ends at whitespace following a non-space character or after a short pause; a run of Backspace presses, or of Delete presses, that continues where the last one left the caret is likewise one step; any caret move or selection change, including a click, breaks the current run even if the caret lands where it was, and switching between typing and deleting starts a new step. A paste, cut, word delete, deleting a selection or IME commit is a step of its own, and Undo and Redo do nothing during IME composition. History is bounded (see `src/text_field_history.rs`) and is cleared when the owner calls `set_text`. An app-level Cmd+Y on macOS does not fire while a field is focused. A right-click focuses the field, keeps its selection and opens a kit context menu (Shift+F10 or the Menu key opens the same menu under the caret) (`src/text_field_menu.rs`): Undo, Redo, Cut, Copy, Paste, Delete and Select all with their shortcuts, each disabled when it would do nothing (no history step, no selection, no clipboard text, everything already selected); the right-click does not reach the app underneath. Word movement follows the Windows edit control: characters are word (letters, digits, `_`), whitespace or other punctuation, and a word is a run of one class excluding whitespace. Next word skips the rest of the current run and the whitespace after it and stops at the next run or the end; previous word skips whitespace backwards, then the run before it, and stops at its start or the start of the text. Words are measured in grapheme clusters, each classified by its first character, so word movement never stops inside a cluster. macOS uses the same word rule as Windows (start of next word). Word movement starts from the caret end of the selection and collapses it. Text wider than the field scrolls to keep the caret in view. Enter and Escape are reported to the owner, which decides what they mean. Role text input with the caller's label, value and placeholder.

Multi-line (`TextField::multiline(min_lines, max_lines)`, `src/text_field_multiline.rs`, `src/text_field_area.rs`, `src/text_field_rows.rs`): the same field, editing, history, word movement and context menu, holding text with line breaks. It is `min_lines` rows of 18 (`text::LINE_BODY`) high plus 4 vertical padding (`MULTILINE_PAD_Y`, so one row matches `space::CONTROL_HEIGHT`) and grows with the text up to `max_lines` rows; past that the text scrolls inside the field, the caret is kept in view, the wheel scrolls it and the kit scrollbar shows on its right edge. Long lines soft-wrap at the field width. Enter inserts a line break instead of being reported; Ctrl+Enter is not bound in the field, so it reaches the app. Up / Down move the caret to the previous / next visual row, keeping its column across a run of presses (on the first or last row they go to the start or end of the text), with Shift to select; Home / End go to the start / end of the caret's line. Paste keeps line breaks (CR LF and CR become LF). A selection that runs past the end of a line shows a 4-wide band (`NEWLINE_SELECTION_WIDTH`) for the line break. IME composition and the input handler work across rows. The field's key context also carries `multiline`, which the Up / Down bindings require, so a single-line field leaves those keys to the app as before.

Bare (`TextField::bare()`): the same field with no fill, edge, shadow, radius or horizontal padding, for a surface that frames the field itself; Start's search bar uses it.

Disabled (`TextField::disabled(true)` or `set_disabled`): 0.8 opacity, no hover, no I-beam, mouse presses do nothing, not a Tab stop, no editing keys or typed input, `focus()` does nothing, and a field that holds focus when it is disabled hands it to the nearest focus home (or blurs when there is none).

Focus and keys: the field is a Tab stop. While focused, from the keyboard or a click, it shows the `primary` edge described above; they do not wait for keyboard input, because the field is where typing goes. Tab and Shift+Tab are not bound inside the field; they reach the dialog or app around it. A click on a kit control blurs the field when a focus home handles it.

### Number field (kit: `number_field::NumberField`)

At rest it shows the caller's formatting of the value in a control-sized box (`control`, radius 6 (`radius::FIELD`), 8 horizontal padding, `text`, 1 px `control_line` edge) with a horizontal-resize cursor; hover fills `control_hover` with `text_strong`; pressed fills `raised_hover`; during a drag it fills `control_hover` with a `primary` edge. Disabled (`NumberField::disabled(true, cx)` or `set_disabled`, both of which disable its text field too): 0.8 opacity, no hover, no scrubbing or editing, not a Tab stop; disabling it mid-scrub ends the edit, and disabling it mid-edit ends the edit without committing the typed text. Dragging sideways more than 3 points (`DRAG_THRESHOLD`) scrubs the value at the caller's units per point, clamped to its range. A click without a drag turns it into a text field holding the formatted value, all selected; Enter or leaving the field parses it and commits, Escape or unparsable text keeps the old value. A scrub or an edit is bracketed by edit-started and edit-ended events, so an app can make it one undo step. Role spin button with the value and range.

Focus and keys: at rest the field is a Tab stop and shows the kit focus ring, at `radius::FIELD`, when focused from the keyboard. Enter starts editing with the value selected; typing a digit, minus or point starts editing with that character in place of the value. Leaving the edit returns focus to the field at rest when the edit began there, and otherwise to where focus was before. Pressing the field with the mouse does not focus it at rest: focus moves to the nearest focus home, so another field being edited blurs and commits first. While the field is editing, a mouse press anywhere outside it commits the edit at once, before the pressed control acts, so a quick click on Play uses the new value; a keyboard focus change commits on blur. An edit commits once.

### Context menu (kit: `menu::ContextMenu`, `menu::MenuItem`)

![Menu anchored to a button](img/menu.png)

A menu opened at the pointer by a right-click, or at the caret or row by Shift+F10 or the Menu key (`ContextMenu::new(at, items, window, cx)`), kept inside the window with a 4 margin (`space::MENU_MARGIN`). A menu that belongs to a button opens anchored to it (`ContextMenu::anchored_to(button_bounds, items, window, cx)`, bounds in window coordinates): below the button, 2 apart (`menu::ANCHOR_GAP`), its right edge on the button's right edge; when it does not fit below and fits better above, it flips above the button, 2 above its top edge, and it moves inward when it would cross the window's side; it is at most as tall as the larger of the two spaces. Panel: `raised` fill, 1 px `line_strong` edge at the window outline's strength (`menu::edge()`, `Fills::window_outline`), radius 10 (`radius::MENU`), padding 4, the level 3 shadow in both modes, fading in over 120 ms when it opens (`menu::FADE`, section 7), at least 180 wide (`MENU_MIN_WIDTH`), rows 2 apart, and at most the window's height less the margin on both sides; a longer menu scrolls inside the panel (wheel, and the keyboard highlight is scrolled into view). Rows are control height with 8 horizontal padding and radius 8, label in `text`, cut with an ellipsis past 320 (`menu::LABEL_MAX_WIDTH`); the highlighted row, and the row whose submenu is open, fill `raised_hover` with `text_strong`, and a pressed row fills `select`. Submenus are drawn above their parent panel. A submenu is attached to its parent row's bounds, recorded while the parent panel lays out, so it appears one frame after the row opens it: its top-left corner goes 6 right of the row's top-right corner (`MENU_MARGIN` + `SUBMENU_GAP` 2) and 5 above it (`MENU_MARGIN` + the hairline), so its first row is level with the parent row; when it does not fit on the right and the left side fits better, it flips to the row's left side with the same gap, and it is then kept inside the window with the 4 margin. Hover and the keyboard share one highlight, and moving the pointer over a row takes it over. A disabled row is at 0.8 opacity and does nothing. A separator is a 1-point `line` rule. A row with a submenu ends in a `text_dim` chevron; hovering or clicking it opens the submenu beside the row, its first row level with it, while the highlight stays on the row, so Right still enters it; hovering another row closes it. Shortcut hint (optional, `MenuItem::shortcut(keys)`): the item's keys in `text_dim`, right-aligned, at least 24 after the label (`space::MENU_SHORTCUT_GAP`); the keys are never cut. Choosing an item closes the menu and then runs the item. A left or middle click outside closes it without acting; the menu hides on the press and closes on the release, and neither reaches the app, so a closing click never triggers an app's mouse-up handler. A right-click outside also closes it and still reaches the app underneath, so the app's own right-click opens a new menu in one gesture. Pointer hover and the scroll wheel are not blocked: the app under an open menu still shows hover and scrolls. Keys: Up and Down move the highlight, wrapping and skipping separators and disabled rows; Home and End go to the first and last enabled row; Enter and Space choose it, and on a submenu row open the submenu with its first row highlighted, as Right does; Left or Escape in a submenu closes only that level and returns to the parent row, and Escape in the top level closes the menu; Tab and Shift+Tab close the whole menu, any open submenu included; a typed character jumps to the next row whose label starts with it. A menu opened while the last input was the keyboard (Shift+F10, the Menu key) highlights its first enabled row; a menu opened by the pointer highlights nothing until a key is pressed. The menu takes keyboard focus while open and hands it back when it closes. Roles menu and menu item; a submenu row reports whether it is expanded.

Check mark (optional, `MenuItem::checked(on)`): when any item of a panel has a check state, every row of that panel reserves a 16-point slot (`icons::ICON_BOX`) 6 left of its label (`CHECK_GAP`), so labels stay aligned; when on, the slot holds a painted tick (`icons::check`, 1.6-point `stroke::MARK`) in `text_strong`, and the row reports toggled on. A panel with no check states keeps its labels at the row's padding. Task Manager marks the current update speed this way.

### Tree table (kit: `table::header_row` / `header_row_with_totals`, `header_cell` with `HeaderCell`, `tree_row` / `tree_row_tinted` / `tree_row_marked` / `tree_row_glided` / `tree_row_tagged` with `TreeRow` and `RowMark`, `tag_pill`, `Cell`, `Disclosure`, `section_row` / `section_row_glided` with `SectionRow`, `note_row`, `row_shell` with `RowShell`, `text_cell` with `CellWidth` and `CellAlign`, `table_frame`)

A header and rows with several columns: one indented, disclosable name column that takes the rest of the width (at least the row's `name_min_width`; Task Manager and Git pass `NAME_MIN_WIDTH`, 240) and right-aligned numeric columns at the caller's widths. Sizes follow the column component: header 26 (35 with totals) and rows 22 (`columns::HEADER_HEIGHT`, `table::TOTALS_HEADER_HEIGHT`, `ROW_HEIGHT`), rows inset 6 horizontally and 1 vertically, radius 6 (`radius::ROW`). Every cell has 8 horizontal padding (`CELL_PAD_X`). The caller lays rows out with gpui's `uniform_list` when every row is a tree row, or with gpui's `list` when section rows (22 high, level with tree rows) are mixed in, so only rows in view are built, and attaches the click and sort listeners.

- Header: no fill of its own, 1 px `line` under it (hairline only, since 2.90), cells as wide as the row cells below. `header_row()` is 26 high (`columns::HEADER_HEIGHT`) for labels alone; a header whose cells carry totals uses `header_row_with_totals()`, 35 high (`TOTALS_HEADER_HEIGHT`: the 16 label line, the 14 total line, 2 above and below (`TOTALS_PAD_Y`) and the 1 px line), so the total is never clipped. Each cell holds its label in small 11.5, medium weight (500), `text_dim`, on a 16 line and, under it, the column total in `text_dim` 11.5 on a 14 line (`HeaderCell::total` is optional; `None` leaves the label alone); numeric totals keep their unit in the column's unit slot, so it sits above the units of the rows. The active sort column shows ↓ or ↑ in regular `text_dim` 4 after the label. Hover fills the cell with `raised`, pressed `select`; role button with the caller's label.
- Row anatomy, left to right: name cell indented 12 per level (`INDENT`, 16 before 2.92), a 16-point chevron (pointing right when collapsed, down when expanded, `line_strong`, `text_strong` on the selected row; empty on leaf rows so names at one depth line up) at the right end of a 20-wide press target that reaches 4 left of the 16-point slot (`CHEVRON_HIT_WIDTH` 24 less that overhang) and ends at the slot's right edge, so the layout stays that of the 16-point slot and the target never covers the name; then the name truncated with an ellipsis; then each numeric cell: a `ValueUnit` (number, then the unit in the unit slot) and nothing behind it, clipped to the cell; cells show a value only, with no bars.
- Unit slot: 24 points by default (`layout::UNIT_SLOT`, the 5-point gap before the unit included); a column sets its own width with `unit_slot` on both `HeaderCell` and `Cell`, so header and row edges line up. A 0 slot drops the gap, so a unitless column's numbers end at the cell's padding, under the label. Task Manager uses 0 for PID and Started and 32 for Disk, which fits "MB/s".
- A `Cell` may carry its own `tooltip`; it shows while the pointer is over that cell. Task Manager uses it on the Started column.
- Column resize (kit, `resize_grip`, `ResizeStart`, `dragged_width`, `min_width`, `fit_width` in `src/table_resize.rs`): each fixed column has a 10-wide grip (`RESIZE_ZONE`) centred on the divider at its left edge, with the column-resize cursor, drawn over the header row and laid out from the left like the cells. The numeric columns sit right of the flexible name column, so the divider left of a column is the one that moves with the pointer: dragging it left widens that column by the pointer's travel since the press (the grip reports the press position when the drag starts; the caller keeps it with the start width) and the name column gives up the space, never going below its minimum; the caller bounds the width between the column's minimum and its own maximum. When the columns no longer fit, the caller scrolls the header and rows sideways together rather than narrowing them. Once the name column is at its minimum, widening a column grows the table past the view, so the caller shifts the horizontal scroll offset by the change in table width during the drag to keep the dragged divider under the pointer; its maximum is a generous fixed width, not what is left of the view. A column never gets narrower than `min_width`: the wider of its header label with the sort arrow (4 gap, then the arrow) and its unit slot, plus 8 padding on each side. Double-clicking the grip fits the column to the widest number among the rows the caller passes (the visible ones) and the header total. The caller keeps the widths, listens for the drag with `on_drag_move::<ColumnResize>` on the header row, and is told when a drag ends, so it saves once.
- Type-ahead (kit, `table::TypeAhead`): characters typed within about a second of each other form a prefix, and the cursor moves to the next row whose name starts with it, case-insensitive, wrapping; the first character searches from the row after the cursor, a longer prefix from the cursor itself, and repeating one letter cycles through the rows starting with it. The caller decides which rows are candidates and when keys are live.
- `tree_row_tinted` is `tree_row` with the caller's colour for the name on a resting or hovered row (`tree_row` passes `text`); the selected row keeps `text_strong`. Task Manager passes `text_dim` for a row kept only as the ancestor of a filter match.
- `tree_row_marked` is `tree_row_tinted` with the row's state given as a `RowMark` (Plain, Selected, Focused, Cursor) instead of `TreeRow::selected`, for tables with a multi-selection (see Table selection below). `tree_row` and `tree_row_tinted` draw `selected` as Focused and anything else as Plain, as before.
- Tagged row (kit, `tree_row_tagged` with `RowExtras`, `tag_pill`): a tree row with an optional trailing element after the name column and before the cells (the caller's own content, sized to fit) and an optional short tag, such as a branch name, directly after the name: 6 gap (`TAG_GAP`), then a pill with 6 side padding (`TAG_PAD_X`), radius 4 (`radius::MARK`), `panel` blended toward `text_dim` at 0.18 (`TAG_FILL`), small 11.5 text in `text_dim`, at most 160 wide (`TAG_MAX_WIDTH`). The name keeps its full width and the tag shrinks first, truncating with an ellipsis; the rest of the name column stays empty up to the cells. `tree_row_glided` is `tree_row_tagged` without a tag.
- `tree_row_glided` and `section_row_glided` add the row's `Highlight` from a `selection::Glide`, so the `select` fill glides to the newly focused row (section 7); the marked functions pass a settled highlight and do not glide.
- Pressing the chevron toggles the row and does not select it. Role tree item, with the name as label, the selected state and, on rows with children, the expanded state.
- Section row (kit, `section_row` with `SectionRow`): heads a group of rows in the same table, such as Task Manager's pinned groups and "All processes". 22 high (`SECTION_ROW_HEIGHT`, equal to `columns::ROW_HEIGHT`; 24 before 2.92), no fill and no rule of its own (both removed in 2.90; the strong name carries the heading), inset like a tree row. Left to right: 8 padding, the 16-point chevron slot (`line_strong`, `text_strong` when selected), the name in strong 13 `text_strong` directly after the slot, so it starts where a depth-0 tree row's name starts, then 8 gap (`SECTION_COUNT_GAP`, the only gap in the row) and the count in 11.5 `text_dim`, or in the caller's `count_color` (Task Manager passes `danger` for "Invalid pattern", "Duplicate name", "Name too long" and "Empty name"). It has no numeric cells. It is selectable in the same single selection as tree rows; the chevron toggles it without selecting. Role tree item labelled "name, count", with the selected and expanded states.
- Row shell (kit, `row_shell(id, RowShell { height, group, mark, highlight }, content)`, in `src/table_parts.rs`): the box every kit table row is built in, and an app's own rows can use: full width, the caller's height, inset 6 x 1, an inner box at radius 8 with the `RowMark` fill and glide from `row_fill_mark` (Focused full `select`, Selected `select` at 0.5, `selection::BLURRED_SELECT`), a 1 px `line` outline for Cursor only, and the caller's cells as children. Tree rows and section rows use it; Git's log rows do too.
- Text cell (kit, `text_cell(width, align, content)`): a full-height cell with 8 side padding (`CELL_PAD_X`) that clips, its content truncated with an ellipsis; `CellWidth::Fixed(w)` or `CellWidth::Flex { min }` (takes the rest, at least `min`), aligned `CellAlign::Start` or `End`. Git's log header and rows use it.
- Table frame (kit, `table_frame(id, &scroll_x, rows_source, min_width, header_height, header, body)`): the header and body in a column at least `min_width` wide inside a horizontal scroller on `scroll_x`, with the overlay scrollbars of `scrollbar::scroll_area_xy`: the vertical bar for `rows_source` starts under the header at the caller's `header_height` (`HEADER_HEIGHT`, or `TOTALS_HEADER_HEIGHT` for a header with totals), and the horizontal bar runs along the bottom. Task Manager's process table uses it.
- `name_min_width` (on `TreeRow` and `SectionRow`) is the name cell's minimum width.
- Note row (kit, `note_row(message, depth)`): one 22-high line of `text_dim` text at a depth's name position (the chevron slot reserved), used for an empty section ("No matching processes.") or a hint; it is not selectable and has no hover.

| State | Background | Text |
|---|---|---|
| Resting | none | `text`; numbers in the caller's colour, units `text_dim` |
| Hover | `raised` (the kit's one row hover fill, also on section rows, header cells and filter list rows) | as resting; tooltip from the caller |
| Selected, focused (`RowMark::Focused`) | `select`, no outline | `text_strong`, numbers and units included |
| Selected, not focused (`RowMark::Selected`: another selected row of a multi-selection, or the selected row of a list without focus) | `select` at 0.5 (`selection::BLURRED_SELECT`), no outline | `text_strong`, numbers and units included |
| Focused, not selected (`RowMark::Cursor`) | none (hover `raised`) + a faint 1 px `line` outline | as resting |
| Section row, resting | none | name `text_strong`, count `text_dim` |
| Section row, hover | `raised` | as resting |
| Section row, selected | as the tree row states above | name `text_strong`, count `text_strong` unless the caller set its colour |
| Section row, focused but not selected (`section_row_marked` with `RowMark::Cursor`) | none (hover `raised`) + a faint 1 px `line` outline | as resting |

Selection is fill only since 2.90: the 1 px `line_strong` outline on Focused and Cursor rows is gone, and the strength of the `select` fill tells a focused list from a blurred one.

### Table selection (kit: `selection::Selection`, `Gesture`, `RowMark`, `selection::bind_keys`)

A multi-selection for any list or table, generic over the app's row key (`Clone + Eq + Hash`). It holds the focused row (the cursor), the anchor (where a range starts) and the set of selected keys. Every operation takes the ordered keys the app currently allows in a range, so the app decides which rows are selectable and in which order (Task Manager passes only the visible process rows of the anchor's section; group headers and notes are never part of a multi-selection).

- Plain navigation (`set_focus`) moves the focus and collapses the selection to that row.
- Extend (`extend_to`, `extend_by`) selects every key from the anchor to the new focus; a target beyond the keys is clamped to their ends. If the focus is not among the keys, Down starts at the first key and Up at the last.
- Toggle (`toggle`) adds or removes one key and makes it the focus and anchor; the focus may then be unselected (`RowMark::Cursor`).
- Select all (`select_all`) selects every key; the focus moves to the first key if it was not among them.
- Prune (`prune`), after a refresh: drops selected keys the app says are gone, keeps keys that are only hidden, and when the focus can no longer be shown moves it to the app's replacement. A single selection follows the focus there; a multi-selection keeps its other keys. When a multi-selection is left without a focus, the app places one with `place_focus`, which keeps the selected keys.
- `mark(key)` gives the row's `RowMark` for `tree_row_marked`.

Gestures, bound under the key context `UiKitTableSelection` (`selection::KEY_CONTEXT`; the app adds it to its table's focus element next to its own context and handles the actions):

| Gesture | Action |
|---|---|
| Shift+Up / Shift+Down | `ExtendUp` / `ExtendDown` |
| Shift+Home / Shift+End | `ExtendHome` / `ExtendEnd` |
| Ctrl+A | `SelectAll` |
| Ctrl+Space | `ToggleFocused` |
| Click / Shift+click / Ctrl+click | `Gesture::from_click(modifiers)`: Focus / Extend / Toggle |

For Ctrl+A and Ctrl+click, Ctrl is Cmd on macOS, as for the text field. Ctrl+Space stays Ctrl+Space on every platform, because Cmd+Space opens Spotlight on macOS.

Highlight glide (kit: `selection::Glide`, `Highlight`, `row_fill`, `GLIDE`; code in `src/selection_glide.rs`): a list keeps one `Glide`, tells it the focused row's display index each frame (`follow`), asks it for each row's `Highlight` and requests animation frames while it is `moving`. While it moves, the focused row does not draw its own `select` fill; instead every row the moving band overlaps draws the part of it that falls inside the row, so the fill slides from the old row to the new one (section 7). The first focus and a cleared focus do not glide. `row_fill(inner, filled, highlight, group)` applies the resting fill (full `select` when `filled`), the `raised` hover and the band to a row's inner box; `row_fill_mark(inner, mark, highlight, group)` takes a `RowMark` instead (Focused 1.0, Selected 0.5, Cursor and Plain none) and `row_fill_strength(inner, strength, highlight, group)` any strength of `select`; the band moves at the row's own strength; the kit table rows use it, and an app's own rows (log, changes) can too. Selected rows other than the focused one keep their fill throughout.

### Filter list (kit: `filter_list::FilterList`, `FilterItem`, `FooterAction`, `FilterListEvent`)

![Filter list and status cell](img/filter.png)

A popup for picking one item from a list by typing, for a branch picker, a repository switcher or a launcher (code: `src/filter_list.rs` model and keys, `src/filter_list_view.rs` drawing). It is an entity the owner places where it wants; it draws a dialog `panel` 380 wide by default (`with_width`), 6 padding and 6 between parts (`PANEL_PAD`): a kit `TextField` with the caller's placeholder as placeholder and label, the rows (at most 360 high, `LIST_MAX_HEIGHT`, then they scroll with the kit scrollbar), and an optional footer. The field and the footer keep their height; the list slot between them shrinks when the host gives the panel less height than it wants, and then scrolls, so a host that bounds the popup keeps it inside the window. Git's branch picker host spans from under the title bar to 20 above the window's bottom, with 20 at each side (`space::WINDOW_MARGIN`), and pins the list to its top.

- Rows: 28 high (`ROW_HEIGHT`, `space::CONTROL_HEIGHT`), or 44 (`DETAIL_ROW_HEIGHT`) when any item has a second line (`FilterItem::detail`, small `text_dim`, the first line then strong); 8 side padding and 8 between parts, radius 6 (`radius::ROW`). The label in `text`, or the item's `color`; an optional trailing label in small `text_dim` at the right ("current", "remote", "missing"). The selected row fills `select` with `text_strong` text and its fill glides (selection's highlight glide); hover fills `raised`. A disabled row (`FilterItem::disabled`) has no hover, cannot be clicked and is skipped by the keys; `faded` draws a row at `DISABLED_ALPHA`. With no match the list shows the caller's `with_empty` note (`empty_note`, "No matches." by default).
- Filter: case-insensitive substring of the item's `search` text (its label by default). A selected item that still matches stays selected; otherwise the first enabled match is selected, or nothing when none matches.
- Keys (field focused, key context `UiKitFilterList`): Up and Down move the selection, stopping at the ends; Home and End go to the first and last enabled row (they do not move the caret); Enter emits `Chosen(index)` with the item's index in the caller's list; Escape emits `Dismissed`. A click on a row selects and chooses it; a press outside the panel emits `Dismissed`. The keyboard selection is scrolled into view.
- Footer (`with_footer`): under a 1-point `line` with 6 above, `quiet_glyph_button`s 4 apart, those built with `FooterAction::at_end` at the right; a click emits `Action(index)`.
- Roles list box and list box option, with the selected state.

### Status cell (kit: `status_cell::StatusCell`, `FileStatus`, `status_letter`, `conflict_color`)

A file's change status and name, for any list of changed files (`src/status_cell.rs`). Left to right: the status letter in an 18-wide slot (`LETTER_WIDTH`) in the monospace face at 12.5 (`text::MONOSPACE`), the file name in `text` (`text_strong` with `.strong(true)` on a selected row), truncated, and an optional directory (`.dir`) 6 after it (`DIR_GAP`) in small `text_dim`, truncated first. Letters and colours (`FileStatus::letter`, `color`): A added and U untracked in `success`; M modified and R renamed in `modified`; T type changed in `text_dim`; D deleted in `danger_text`; ! conflict in the conflict colour. `describe` gives the word for a tooltip or label, so the letter's hue is never the only carrier.

Conflict colour (decided 2026-12-03, formerly open question 8): a conflict gets its own warning hue, `conflict_color()`: `#FFD27A` in dark and `#7A4A00` in light (`CONFLICT_DARK`, `CONFLICT_LIGHT`, chosen by the active mode). Danger keeps its meaning of removal (principle 2), and a conflict letter no longer shares the deleted letter's colour. It also reads better than `danger_text`, measured (WCAG) dark / light:

| Surface | Conflict colour | `danger_text`, for comparison |
|---|---|---|
| `canvas` | 13.11 / 6.96 | 11.28 / 5.96 |
| `panel` | 12.74 / 6.44 | 10.97 / 5.51 |
| `raised` | 10.83 / 7.48 | 9.32 / 6.41 |
| `select` over `canvas` | 8.00 / 5.06 | 6.88 / 4.34 |
| `select` over `panel` | 7.70 / 4.74 | 6.63 / 4.06 |

Against `danger_text` itself it measures 1.16 in dark and 1.17 in light: the two are told apart by hue (amber against pink) and by the letter, not by lightness. Git's Changes list, commit details and Compare file lists use the cell.

### Navigation rail (kit: `rail::rail`, `rail_item`)

A 52-wide (`RAIL_WIDTH`) column under the title bar (in the seamless layout, under its column's own top row), full height, `panel` fill with a 1 px `line` on its right edge. Items are 43 x 41 (`RAIL_ITEM_WIDTH`, `RAIL_ITEM_HEIGHT`), radius 6 (`radius::BUTTON`), centred across the rail, the first 4 from the top (`RAIL_TOP`), 4 apart (`RAIL_ITEM_GAP`), each holding one Phosphor glyph at 15 (`text::ICON`). Resting glyph `text_dim`; hover fills `raised_hover` with a `text_strong` glyph; the current view fills `select` with a `text_strong` glyph. The rail never uses accent. Each item has a tooltip naming the view and its key ("Processes  Ctrl+1"); the rail has role tab list and each item role tab, with the view's name as label and the current view selected.

Focus and keys: each item is a Tab stop with the button's focus ring around it; the ring's 4-point reach equals the item gap, so it meets but never covers a neighbour. Up and Down move focus to the previous and next item, wrapping at the ends, without switching the view; Space or Enter switches to the focused item's view. A click switches the view without leaving focus on the item.

### History graph (kit: `graph::history_graph`, `mini_graph`, `HistoryGraph`, `Series`, `Scale`, `nice_top`)

A value over time, painted on a `canvas` and registered with `inspect::mark` as "history graph". The caller hands it a `HistoryGraph`: the points of up to two series as (time in seconds, value), the time of the newest point (`now`), the span shown (`window`), a scale, a value formatter for the hover and a separate formatter for the scale-top label (`top_format`; Task Manager prints a fixed percent scale with no decimals, "100 %"). The newest point sits at the right edge; a new sample steps the graph left with no tween. Task Manager's Performance view uses it with a 60-second window.

- Plot: 1-point `line` frame, radius 3; inside it a grid of 1-point `line` rules dividing it into 10 columns and 4 rows (`GRAPH_COLUMNS`, `GRAPH_ROWS`).
- First series: a 1-point `accent` line over an `accent` fill at `fills().graph_fill` (0.20 dark, 0.28 light) down to zero. Second series: a 1-point `text` line with no fill, and a legend under the graph naming both series beside a 12 x 2 swatch of each colour (`GRAPH_SWATCH_WIDTH`, `GRAPH_SWATCH_HEIGHT`), so colour is not the only key.
- Labels in `text_dim` 11.5, 4 from the plot (`GRAPH_LABEL_GAP`): the scale's top, through `top_format`, at the top right, the window ("60 seconds") at the bottom left and "0" at the bottom right.
- Scale: `Scale::Fixed(top)`, or `Scale::Auto { base, floor }`, whose top is the largest value in the window (at least `floor`), rounded up to the next 1, 2 or 5 step of its unit (`nice_top`; `base` is 1000 for bits, 1024 for bytes).
- Hover (`history_graph` only): a 1-point `line_strong` vertical rule at the nearest point and a tooltip-styled box 8 from the top beside it (flipping to the left of the rule past 60% of the width) with the value or the named values and the point's age, "12.3 % · 14 s ago". The hover position is element state (`window.use_keyed_state` under the graph's id).
- `mini_graph` draws the plot only: no grid, labels, legend or hover; the caller sizes it (Task Manager: 72 x 36 in the device list, 120 x 60 per logical processor).
- Role image, labelled by the caller (device and current value, "CPU, 12 percent"); both `history_graph` and `mini_graph` take an element id and apply the role and the `HistoryGraph` label.

### Stacked-area graph (kit: `stacked::stacked_graph`, `StackedGraph`, `Band`, `StackedProbe`)

Several amounts over time that add up to a total, such as Task Manager's CPU share, private working set and dedicated GPU memory per application; on its CPU, Memory and GPU panes it is the only chart and grows to fill the pane, with a fixed 0–100 % scale for CPU and an auto scale for memory. A right-click on a band is the caller's: Task Manager opens a kit context menu of actions for the application under the pointer (pattern, Task Manager, `src/perf/app_menu.rs`). It reuses the history graph's frame, grid, labels, hover rule and tooltip box, and registers with `inspect::mark` as "stacked graph".

- Bands share one time axis and stack bottom-up in the order given, each filled in its categorical colour (principle 8; the caller passes it, normally from `theme::series()`) at `fills().stacked_fill` (0.55 dark, 0.65 light) under a 1-point edge in the same colour.
- Highlight: the band under the pointer, or the caller's `highlight` (from its legend), fills at `stacked_highlight` (0.85 / 0.92) and is outlined top and bottom by a 2-point `text_strong` line (`STACKED_OUTLINE`); the other bands dim to fill `stacked_dim` (0.16 / 0.20) and edge `stacked_dim_edge` (0.35 / 0.42), so the highlight is carried by brightness and outline, not hue alone.
- Hover: the vertical rule at the nearest sample and a tooltip with the caller's `describe(band, sample)` text followed by the age, "chrome.exe · 12 processes · 1.4 GB · 23 s ago". `stacked_graph` returns the `StackedProbe` (band and sample under the pointer) so the caller can highlight its own legend row; the graph draws no legend.
- Scale as in the history graph, over the stacked total. Role image, labelled by the caller.

### Scrollbar (kit: `scrollbar::scrollbar`, `Scrollbar`, `ScrollSource`, `scroll_area`, `scroll_area_xy`)

A Windows 11 style overlay scrollbar, used by Task Manager for every scroll area. It takes no layout room: the caller wraps the scrolling element in a container that covers exactly that element and adds `scrollbar(id, source)` as the container's last child, so it is drawn over the content's edge. The source is anything that implements `ScrollSource`; the kit implements it for gpui's `ListState` (a `list`) and `ScrollHandle` (a `div` with `overflow_y_scroll` and `track_scroll`). Vertical by default, along the right edge; `.horizontal()` puts it along the bottom edge. `.end_cut(points)` shortens the strip by that much at its far end.

- `scroll_area(id, source, content)` is that container: a flexible column that may shrink in both directions, holding the content and a vertical bar over it. Git's log uses it.
- `scroll_area_xy(id, vertical, vertical_top, horizontal, content)` carries both bars: the vertical bar from `vertical_top` down (a table passes its header height, so the bar runs beside the rows only) to the bottom, and the horizontal bar along the bottom. Each bar is cut short at its far end by the 14-wide hit strip (`HIT_WIDTH`, through `end_cut`) while the other bar is shown, so the corner square belongs to neither and the two never meet or overlap. `table::table_frame` uses it.

Sizes and timings are constants in `ui-kit-gpui/src/scrollbar.rs`, the track's opacity is `fills().scrollbar_track` (section 3); painting, hit testing and timers are in `src/scrollbar_paint.rs`.

- Strip: a narrow band along the edge, the full length of the area; the thumb runs inside it, inset a little from each end. The pointer target is a wider hit strip along the same edge (`HIT_WIDTH`, 14, against the 8-wide drawn strip `TRACK_WIDTH`), so the bar is easier to grab than it looks.
- Thumb length is the visible share of the content times the run, with a minimum length; the visible share is the content viewport's length, not the strip's, so a strip shortened by `end_cut` keeps the thumb's proportion, and a track click pages by the viewport's length too; its position is the scroll offset over the maximum offset. A `ListState` reports only the rows it has measured or been given a height hint for, so the caller should give unmeasured rows hints (Task Manager's `src/list_sync.rs` does).
- Resting: a thin thumb in `text_dim`, centred in the strip, fully rounded, with no track. `text_dim` was chosen over `line_strong` because it reads better (5.8 on `canvas`, 5.4 on `panel`, against 3.8 for `line_strong` on `canvas`) and because `line_strong` is the hairline of edges and dividers, so a thumb in it would read as a rule.
- Expanded, while the pointer is over the strip or the thumb is dragged: a wider thumb over a translucent `panel` track filling the strip. The thumb brightens to `text` on hover and `text_strong` while dragged. Hover is instant.
- Reveal: the bar appears on a wheel scroll over the area, on a thumb drag or track click, on a scroll offset change that came with no change in content length (keyboard scrolling), and on any pointer movement inside the area. Content growing or shrinking never reveals it, though the thumb moves to the new position. Scrolling the app does on its own, wrapped in `quietly(&source, ...)`, does not reveal it either: the bar over that source stays hidden when it next sees exactly the offset that scroll left.
- Hide: it holds for the hold time after the last reveal, then fades out (section 7). Only hovering the strip itself or an active drag keeps it fully visible; resting the pointer elsewhere in the area, or leaving the window, lets it fade. One hide timer per scrollbar is re-armed rather than restarted. Hidden entirely, with no hit area, when the content fits.
- Mouse: dragging the thumb scrolls with the thumb under the pointer, and a move with no button pressed ends a drag whose release was lost. Clicking the track pages by one viewport toward the click; holding it repeats after a delay at a steady rate until the thumb reaches the pointer, and releasing stops it. The wheel scrolls the content and passes through the strip. While the bar is visible the strip blocks clicks and hover from the content under it and shows the arrow cursor; while hidden, hovering the strip reveals the bar but clicks reach the row beneath. The thumb follows keyboard scrolling because it reads the offset every frame.
- Accessibility: role scroll bar with orientation, value the scroll offset in points, minimum 0, maximum the maximum offset, on a node covering the strip; absent when the content fits.
- `dialog::item_list_rows_scrolled` is `item_list_rows` with a caller-owned `ScrollHandle` and the scrollbar over exactly the scrolling rows, not the inset's padding.

### Key legend (kit: `widgets::key_legend`)

Two-column grid, key in `text`, meaning in `text_dim`, both small on a 16 line (`text::LINE_SMALL`), rows 3 apart and columns 14 apart (`widgets::LEGEND_ROW_GAP`, `LEGEND_COLUMN_GAP`). It lists only keys that are not already printed on a button.

### Confirmation dialog (kit: `dialog::confirm_panel`, `subtitle`, `body`, `item_list`, `item_list_rows`, `item_list_rows_scrolled`, `warning`, `checkbox`, `checkbox_enabled`, `actions`, `backdrop`, `popover_layer`, `panel`, `popover_panel`, `fade_in`; focus order and actions are a pattern in `src/dialogs.rs`)

![Confirmation](img/confirm.png)

- Size: the backdrop keeps 20 clear on every side (`space::WINDOW_MARGIN`), and the panel is at most the space inside that, so a dialog never runs past the window. `confirm_panel` is 552 wide (520 of content, `space::DIALOG_WIDTH`, plus 16 padding each side, `space::DIALOG_PAD`) and narrower only when the window is. When the window is too short, the title, subtitle and `actions` keep their height and stay in view; the part that gives is the content in `body(id, &scroll, content)`, a column that shrinks and scrolls on the caller's `ScrollHandle` with the kit scrollbar over it. Git's dialog list inset is built on it.
- Popover: `popover_panel()` is `panel()` (fill, radius 12) 440 wide outside (`space::POPOVER_WIDTH`) with 8 padding (`space::POPOVER_PAD`), lifted like a menu rather than a dialog: the menu's 1 px edge (`menu::edge()`, `line_strong` at `window_outline`) and the menu shadow (`elevation::menu()`, level 3), for a small untitled dialog; Git's Cite dialog uses it. `popover_layer(id, near, alpha, content, window, cx)` holds a popover instead of `backdrop`: a full-window layer that blocks the window behind it but draws no wash, with the same fade on its content. `Some(near)` (a rectangle in window coordinates, the thing the popover is about) puts the content 4 below it (`dialog::POPOVER_GAP`), its left edge on the rectangle's left edge, or 4 above its top edge, and never covers it: the room on a side is the distance from the rectangle to the window edge minus the 4 gap and 20 (`space::WINDOW_MARGIN`), and the content is at most that tall, so a taller content shrinks (a `min_h_0` scrolling list inside gives way first; parts that cannot shrink keep their height). It goes below when its content fits there or when below has at least as much room as above, and above otherwise; the layer remembers the content's last laid-out height (keyed state under the layer's id) to choose, and redraws once when that height changes. It is then moved sideways to keep 20 from the window's left and right edges. `None` centres it horizontally, 20 from the top.
- Checkbox: a 16-point `raised` box (radius 4, `radius::MARK`) with a 1 px `text_dim` edge and a `text_strong` tick (`icons::paint_tick`, 1.6 stroke), label in `text`; hovering the row fills the box `raised_hover` and brightens the label, pressing it fills the box `select`. `checkbox_enabled(.., false)` draws it disabled like a disabled radio. Role check box, toggled state follows the tick. The row is a Tab stop with the button's focus ring around it; Space toggles it, Enter does not (it reaches the dialog's default button), and a click toggles it without leaving focus on it.
- The modal fades in over 200 ms (`dialog::FADE`) over a black backdrop at `fills().dialog_backdrop` (100/255 dark, 0.20 light).

- Title is the action as a question with the count ("Move 1 item to the Recycle Bin?"), strong 20 on a 20 line. The next line says what it frees.
- The list of affected paths sits on a `canvas` inset with sizes right-aligned, and scrolls past its maximum height. `item_list_rows` caps that height at a number of rows instead, for a list that must show every item. A path too long for its row keeps its last component whole and cuts the folders before it in the middle, keeping their start and end; a name too long even for that, or text with no `\` or `/`, is cut in the middle instead. Cuts fall between whole characters (grapheme clusters), never inside one. Hovering the path shows it in full in a tooltip (`dialog::path_text`, code in `src/path_fit.rs`); the risky paths below do the same.
- Risky paths (system and profile folders) are listed again in `danger` with a required acknowledgement checkbox; the confirm button is disabled until it is ticked.
- The irreversible variant is a checkbox, "Delete permanently, skipping the Recycle Bin"; ticking it turns the action button into "Delete permanently" in `danger`.
- Buttons are right-aligned, Cancel then the action. The action button's label is the action's name, never "OK".
- Escape or clicking outside cancels. Enter does not confirm.

### Dialog focus (kit: `dialog_focus::DialogFocus`, `DialogAccept`, `DialogCancel`)

Keyboard focus for a modal dialog built from the kit's dialog parts. The app keeps one `DialogFocus` and wraps the dialog's backdrop with `scope` (no default button) or `scope_with_default`.

- Trap: Tab and Shift+Tab cycle through the Tab stops inside the dialog, wrapping at its ends, and never reach the window behind it.
- Initial focus: opening moves focus into the dialog, to the target the app names (a text field, say) or to the element that tracks `initial()`. That element must not depend on the dialog's state: a radio that is chosen today is not chosen after an arrow key, so the initial focus goes on a button or the first field, never on the chosen radio.
- Default button: with `scope_with_default`, Enter anywhere in the dialog accepts it, unless the focused control uses Enter itself (a button presses itself, a text or number field submits or starts editing). A destructive dialog never has a default button; it uses `scope`, where Enter does nothing, and its initial focus is Cancel.
- Escape: cancels through the app's cancel handler, the same one the Cancel button and clicking outside use. A text field in the dialog reports Escape to its owner, which should call the same handler.
- Click: a click on a kit control inside the dialog moves focus to the dialog itself, so the keys above keep working and a field in it blurs.
- Close: focus returns to the element that had it when the dialog opened, if it is still on screen; otherwise the app focuses its root.

### Commit graph (kit: `commit_graph::CommitGraph`, `commit_graph_row`, `CommitGraphRow`, `GraphRow`, `Segment`, `Span`, `lane_color`)

![Commit graph](img/commit.png)

The lane picture beside a commit log. `CommitGraph<K>` is plain data with no gpui types in its layout: the caller feeds commits newest first, each as its id and parent ids (`push`, `extend` for a chunk, so a long history can load in pieces), and reads one `GraphRow` back per commit (`row(i)`, `width()` for the lane count). A lane carries the colour it was given until its branch ends; a first parent continues its child's lane, a merge's other parents get a lane to the right, and a lane freed by a merge is reused. `commit_graph_row(row, lanes)` is the element for one log row: it paints on a `canvas`, `lanes` times `LANE_WIDTH` wide and as high as the caller's row (`columns::ROW_HEIGHT` unless `.height` says otherwise), so the app puts it at the start of the row and every row lines up. Code: `src/commit_graph*.rs`; the showcase page `commit` shows it on a generated history.

- Lanes: 2-point (`stroke::BOLD`) lines in the lane colour (section 3, `lane_color`), straight down a lane, or an S-curve across the half row where a branch starts, ends or merges. Lane width 16 (`LANE_WIDTH`, twice `space::ITEM_X`).
- Node: a filled disc of radius 4 (`NODE_RADIUS`) in the lane's colour; a merge commit is a smaller disc of 2.5 (`MERGE_RADIUS`). The head (`.head(true)`) gets a 1.6-point ring of radius 7 (`RING_RADIUS`) in the lane's colour, and the selected commit (`.selected(true)`) a ring in `text_strong`, which wins if both apply. A selected commit is therefore marked by outline, not hue.
- Lane cap: `CommitGraph::with_lane_cap(n)` (default and maximum `MAX_LANES`) limits how wide the graph gets; lanes past it collapse into the last lane drawn in the neutral `series().other`, so a repository with many parallel branches stays a fixed width.
- The graph shows a filtered history wrongly (rows are no longer neighbours), so an app hides it while a filter is on (Git does).

### Diff view (kit: `diff_view::DiffView`, `PreparedDiff`, `prepare`, `DiffMode`, `Side`, `StyleSpan`, `DiffFills`, `MONO_PREFERENCE`, `DiffSelection`, `TextPoint`, `Column`)

![Diff view](img/diff.png)

Two texts compared line by line, side by side or unified, with word changes inside changed lines, folded unchanged stretches, text search, a change overview strip and syntax colours supplied by the caller. `DiffView` is an entity; the caller gives it the two texts (`set_texts`, `set_lines`) and sets the mode, context and search on it. Code: `src/diff_view*.rs`; the showcase page `diff` shows it on sample files. The line diff uses the `similar` crate (Myers, a two-second budget, `LINE_DIFF_BUDGET`; past it the diff is coarser, never absent).

- Off-thread use: computing the diff is the slow part, so `prepare(old, new)` (or `PreparedDiff::from_lines`) is plain data a background task can build, and `set_prepared` hands it to the view on the UI thread. `set_texts` is the two combined. Git loads a large file this way and shows a spinner meanwhile.
- Rows: 18 high (`DIFF_ROW_HEIGHT`, `text::LINE_BODY`) in the monospace family (section 4) at 12.5. Per half: a right-aligned line-number gutter in `text_dim` (as many digits as the longest text, at least 3, plus 8 padding each side), a 16-wide marker slot with "-" in `danger` or "+" in `success`, then the text with 4 of padding; tabs are 4 columns. Side by side puts removed lines left and added lines right, with a 1-point `line` divider and a filler row (`line` at 0.28 dark, 0.35 light) opposite a line the other side lacks; unified shows both gutters before one marker and text column, removed lines first. A changed line is filled with its hue at the line strength and the changed words in it at the stronger word strength (section 3), so the change is carried by fill and by the marker, not hue alone. Words are only compared for lines of at most 4,000 characters (`MAX_WORD_DIFF_CHARS`) and within a short time budget; a longer line, or a pair that shares under 30% (`MIN_SHARED`, a rewrite), shows line fill only.
- Auto-unified: a file that is entirely added or entirely deleted would show one half as filler in side by side, so the view draws it unified instead. The mode setting stays as the caller set it (`mode()`, `set_mode`); `auto_unified()` is true while the override is in effect, for an app header to say so. A normal file shown next goes back to side by side.
- Folds: unchanged stretches of at least 4 rows (`MIN_FOLD`) beyond the context lines (3 by default, `DEFAULT_CONTEXT`, `set_context`) collapse into a row reading "Show N unchanged lines" ("Show 1 unchanged line"): `panel` at 0.6 with a 1-point `line` above and below, `text_dim`, 8 left padding; hover fills `raised` and brightens the text to `text_strong`. A click expands that fold only. `set_collapse(false)` shows everything. Changing mode or context re-folds.
- Search: `set_query` marks every case-insensitive (ASCII) match with an `accent` fill at 0.30 dark, 0.24 light, and the current one at 0.70, 0.55; `next_match` and `prev_match` step and wrap, open a fold that hides the match and scroll the row to the centre and, if it is off screen, the text sideways. `match_count` and `current_match` give the "3 of 12" the caller prints.
- Changes: `next_change` and `prev_change` jump to the next block of changed rows, centred; `counts` gives lines added and removed; `change_count` the blocks.
- Overview strip: 12 wide (`OVERVIEW_WIDTH`) on the right with a 1-point `line` edge. One mark per change block at its share of the content, at least 2 high; the strip scales at most one row height (`DIFF_ROW_HEIGHT`) per row, so a one-line change in a short file stays a small mark rather than a full-height bar. Marks are `danger` for removals, `success` for additions and half and half for both, at the word strength (`DiffFills::word`, section 3), not full colour; search matches are 2-high `accent` marks in the middle third. A click scrolls the diff to that fraction of its length.
- Scrolling: the kit overlay scrollbars, vertical and horizontal. The wheel scrolls vertically; a horizontal wheel or Shift+wheel scrolls sideways (section 8). Only the columns in view (the viewport width in characters plus 2) are shaped for each row, and the horizontal range comes from the widest line, so a file with very long lines stays fast.
- Wrap (`src/diff_view_wrap.rs`; `set_wrap`, `wrap()`; off by default): a long line continues on further 18-high rows instead of running past the edge. The wrap width is the text column's width less its 4 padding each side, in whole characters, at least 8 (`MIN_WRAP_COLUMNS`); a line breaks after the last whitespace that fits, or mid-word when a word is wider than the column, and whitespace at a break stays on the row it ends. Side by side, a row takes as many display rows as the longer of its two lines, the shorter side left blank below its text. The line number and the +/- marker sit on the first display row only. With wrap on there is no horizontal scrolling; search, change navigation, the overview strip and selection count display rows, and a selection still stores model rows and byte offsets.
- Editing (`src/diff_view_edit*.rs`; `set_editable`, `editable()`, `is_dirty()`, `mark_saved`, `undo`, `redo`, `DiffViewEvent::Edited`, `Pos`): an editable view lets the new side be typed into in place, as VS Code's diff editor does; the old side stays read-only, and in unified a removed line cannot be edited. A press places a 2-wide `text_strong` caret (steady, no blink), shown while the view has focus; the selection is the caret's. Keys while editable (key context `KitDiffEdit`, which a deeper binding wins over an app's): arrows move by character and line (Up / Down keep their column across a run), Ctrl+arrows by word, Home goes to the first non-blank and then column 0, End to the line end, Ctrl+Home / Ctrl+End to the start / end of the file, Page Up / Down by a list height, Shift with any of these selects; Backspace, Delete and their Ctrl word forms; Enter splits the line and repeats its leading whitespace; Tab inserts a tab when the line starts with one and 4 spaces otherwise; Ctrl+X / Ctrl+V cut and paste (CR LF and CR become LF); Ctrl+Z undoes, Ctrl+Y and Ctrl+Shift+Z redo (Cmd forms on macOS). Typing runs on one line within 1 s (`TYPING_RUN`) undo as one step; history keeps 1,000 steps (`MAX_UNDO`). IME composition works on the caret's line. Each edit recomputes the line diff at once, so fills, markers, folds, counts and the overview follow the text; in contents mode the old side follows the new one, so nothing shows as changed. The syntax colours of edited lines are dropped until the app sends new spans after `Edited`. `is_dirty` is true until `mark_saved`; setting new texts clears the history.
- Colour: `set_spans(side, spans)` takes one list of `StyleSpan` (byte range, colour) per line; the app maps syntax roles to colours with `theme::syntax` (section 3). Plain text is `text` on the `canvas` fill.
- Selection and copy (since 2.90; `src/diff_view_select.rs`, `src/diff_view_select_mouse.rs`; `DiffSelection`, `TextPoint`, `Column`, `DIFF_CONTEXT`): the view keeps one text selection as an anchor and a head, each a model row and a byte offset in that row's line, plus the column it belongs to; it lives in the model, so rows scrolled out of the list keep it. Side by side, a selection stays in the column it started in (`Column::Old` or `New`), as GitHub and VS Code do; unified has one column (`Column::Unified`, each row's shown line). The code text has an I-beam cursor. A press on code text focuses the view and places the caret, a drag extends the selection across rows, and dragging past the list's top or bottom edge scrolls it by the pointer's overshoot on each move; double-click selects the word, triple-click the line, Shift+click extends the current selection in the same column. A press on a fold row, the overview strip or a scrollbar does not select. The gutter (line numbers and the +/- marker) is never selected or copied. The selection is filled `select` under the text, over the row's line fill. Keys while the view has focus (key context `KitDiffView`): Ctrl+C copies the selected code text, rows joined with "\n" and rows hidden in a fold left out; Ctrl+A selects all of the column last pressed in (the new side before any press); Escape clears the selection (Cmd for Ctrl on macOS). With nothing selected, Ctrl+C and Escape pass on to the app. Setting new texts or a new mode clears the selection. API: `DiffView` is `Focusable`; `selection()`, `selected_text()`, `selected_lines()` (the side and the first and last 1-based file lines the selection covers, a last row selected only at its start left out; unified reports the new side, or the old one when only removed lines are selected), `selected_span()` (the side and the 0-based line and byte offset where the selection starts and ends in the file), `side_lines(side)` (that side's file lines), `selection_contains(point)` (whether a window point is on the selected text), `selection_bounds()` (the rectangle, in window coordinates, around the part of the selected text that is on screen: from the top of its first visible row to the bottom of its last, a last row selected only at its start left out, and from the leftmost to the rightmost selected character, tabs expanded, kept inside the selection's column; none while nothing selected is on screen), `selection_released_at()` (the window point where a pointer selection was finished, by releasing a drag or by a double or triple click, while that selection is not empty; a drag released outside the view's text area gives the nearest point on its edge; none for a selection made with keys), `scroll_selection_into_view(cx)` (scrolls the list the least that shows every visible row of the selection, or puts its first row at the top when it is taller than the list; nothing when it is already in view or nothing is selected), `select_side(column, cx)`, `clear_selection(cx)`.

### Split pane (kit: `split::split`, `SplitState`, `SplitSize`)

![Split pane](img/split.png)

Two panes with a draggable divider, along either axis. The app keeps one `SplitState` per divider (`SplitState::ratio(axis, ratio, min_first, min_second)` or `fixed(axis, first_px, ..)`; it is cheap to clone and shared, so it survives the view being rebuilt) and calls `split(id, &state, first, second)` each frame. `size()` and `set_size` let the app save and restore the position. Code: `src/split.rs`; the showcase page `split` shows nested splits.

- Divider: a 1-point `line` rule (`stroke::HAIRLINE`) with a 9-point grab zone centred on it (`HIT_ZONE`), so it is easy to hit but takes no more room. Hover turns the rule `line_strong`; while dragging it is `accent`. The cursor is the column-resize cursor on a horizontal split and the row-resize cursor on a vertical one.
- Drag: the first pane follows the pointer, clamped so that neither pane goes under its minimum; no drag ghost is shown. The divider keeps the offset at which it was grabbed within its 9-point zone, so pressing it does not make it jump to the pointer.
- Sizes: `resolved_first(total)` is the first pane's size for a total extent, the stored size clamped to the minimums as the drag and layout clamp it (Git's title bar uses it to match the sidebar cell to the branch panel). `min_extent()` is the least room the split needs: both minimums plus the 1-point divider. `set_min_second(min)` changes the second pane's minimum at any time.
- Nesting: an outer split whose second pane holds another split must keep that pane's minimum at least the nested split's `min_extent()` along the same axis; otherwise the nested split is squeezed below its own minimums and its panes overlap. Git does this every frame in `Shell::fit_outer` (`src/ui/layout.rs`, called from `src/ui/shell.rs`): the outer split's second minimum is the larger of 420 and what the centre shows (the log's bottom split's `min_extent()`, 521, in the Log view; the Compare view's `min_width()`, the larger of its two splits' `min_extent()`; 420 in Changes mode or with no repository). A ratio split stores the ratio (so it follows the window as it resizes), a fixed split stores points for the first pane and the second pane takes the rest. Double-click resets to the size the state was created with.
- Content is clipped to its pane; the click and mouse-down on the divider do not reach the panes.

### Start screen and drive card (pattern)

![Start screen](img/welcome.png)

A title, one line of reassurance, then one card per drive. A card is 64 high and carries the measure mark: a neutral violet fill from the left to the used share (section 3) with a 3-high `accent` line along its bottom (`DRIVE_MARK`), and above that line a scale of nine 1-point ticks in `icon_dim`, 5 high (`DRIVE_RULE`), one every tenth of the card's width; drive letter strong 26, label dim, free space strong 15 on the right with "used of total" under it. The whole card is the button. A default button below offers a folder instead.

One item always has focus, starting with the first drive. The focused card has a `line_strong` outline, the stronger fill (section 3) and an arrow at its right edge that fades and slides in over 0.12 s; the right-hand text keeps a 44-point slot free so it does not move when the arrow appears. The focused folder button gets the same outline with the arrow beside it. Moving the pointer over an item gives it focus, so there is never a second highlight.

| State | Card |
|---|---|
| Resting | `line` outline, fill 0.30 (light 0.20) |
| Focused | `line_strong` outline, fill 0.62 (light 0.30), arrow |

An item reached with Tab takes the same focus, and Enter then acts on it once.

### Quick Fixes (pattern, Disk Cleanup)

The title bar’s **Quick Fixes** button opens a separate window (840 × 680 initially, 520 × 360 minimum). A new window starts all developer storage checks in the background. Each active row shows the kit’s 14-point accent spinner and **Checking…**, then displays its result or error as soon as it finishes. **Check again** reruns the entire list. Pressing the title bar button while Quick Fixes is open brings that window forward.

The list fills the available height and uses the kit scrollbar. Categories with removable data have checkboxes. **Clean selected…** shows the selection count and opens one confirmation listing the selected categories, with Cancel as the default. Selected categories are cleaned in order. Each row shows its progress and refreshed usage or error. On macOS, **Open Xcode** opens the app for simulator runtime management in Settings › Components. Tab at the end of the drive picker reaches the Quick Fixes button.

### Status bar (pattern)

The bar itself is in the kit, `chrome::status_bar()`: one row with no fill of its own (it sits on what is behind it, `canvas` in every suite app) and a 1 px `line` along its top, 14 x 3 padding (`space::EDGE`, `chrome::STATUS_PAD_Y`), its children spread to both ends 18 apart (`chrome::STATUS_GAP`), small 11.5 text on a 16 line (`text::SMALL`, `text::LINE_SMALL`) in `text_dim`, no wrapping. Task Manager (`src/status_bar.rs`), Git (`src/ui/status.rs`), Audio Recorder (`src/ui_bar.rs`) and Disk Cleanup (`src/screens/status_bar.rs`) fill it. Disk Cleanup's bar keeps a fixed minimum height, `min_h(STATUS_HEIGHT)` (`src/screens.rs`: the 16 line, twice `STATUS_PAD_Y` and the hairline), so it does not jump while its contents change; its contents are described below.

Left: the result of the last action in `text_dim`. Right, with 18 spacing, left to right: freed space in `success`, totals in `text_dim`, error count as a link in `danger`, `danger_text` on hover (opens the error list). While a first scan is running the left stays empty because the centre of the screen already shows progress. While a rescan runs over an existing tree, the left shows a 14-point spinner in `text`, "Scanning… N files, X" in `text`, and Cancel as a dim text link (`text_dim`, `text` on hover) that cancels the scan.

While a deletion runs, the left side shows a 160 x 4 `meter` in `success` and, 12 to its right, "Deleted 3.2 GB of 12.4 GB · 3 of 7 items" in `text`. The fraction is deleted bytes over the total size of the items at the moment the deletion started (item count when that total is zero); an item that fails adds nothing, so the bar can end short of full. Progress moves once per item: a single large folder goes from 0 to full when it finishes. The freed space on the right is hidden meanwhile. When the deletion ends and the bar has settled, the progress fades out, then the last action and freed space fade in (section 7).

### Performance device list and apps legend (pattern, Task Manager)

- Device list (`src/perf/list.rs`): 260 wide (`LIST_WIDTH`), `panel`, a 1-point `line` on its right, 6 padding (`LIST_PAD`), entries 2 apart (`LIST_GAP`), the kit `scrollbar`. An entry is 64 high (`ENTRY_HEIGHT`) with 10 x 8 padding, radius 6 (`radius::ROW`): the name strong 13 in `text_strong` over its figure line in `text_dim`, and a 72 x 36 `mini_graph`. Selected: a fill only, no `line_strong` border, from `select_fill`, the same strengths as `row_fill_mark`: full `select` while the list has keyboard focus, `select` at 0.5 (`selection::BLURRED_SELECT`) when it does not; hover on other entries `raised_hover`.
- Apps legend (`src/perf/legend.rs`): rows 22 high (`LEGEND_ROW_HEIGHT` = `columns::ROW_HEIGHT`), radius 6 (`radius::ROW`), 6 side padding plus 22 per depth, small 11.5: chevron (`line_strong`, `text_strong` when lit), a 10-point swatch at radius 2, the name in `text`, then count 96, size 80 and share 52 wide. The row lit from the graph or by hover fills `raised_hover` with `text_strong`; the selected row takes the same `select_fill` as the device list, with no border.

### Title bar and tools row (pattern, Audio Recorder)

![Audio Recorder tracks](../../AudioRecorder/docs/img/editor.png)

Audio Recorder has two panes under the title bar: the track view and, on the right, a fixed 300-wide panel (18 padding, a 1-point `line` on its left edge) for the selected track. Actions are split by what they act on. The root view is `src/view.rs`; the panes sit between the title bar and the kit `chrome::status_bar` (section 6, Status bar; `src/ui_bar.rs`): the last status message left, truncated, and "3 tracks, 0:14.50" right.

- Title bar, the project (`src/ui_bar.rs`): a seamless kit `top_row` with no fill of its own, on `canvas`, with no line under it. From `leading_inset()`: `app_mark` (`glyph::MICROPHONE`, "Audio Recorder"), then, 12 further on (`PROJECT_GAP`), the project name as a one-segment `breadcrumb` (strong `text_strong`) with a dim 11.5 "unsaved" 8 after it, then, 12 further on, icon buttons 8 apart in groups divided by kit `divider`s (2 extra on each side): new, open, save | import, export the mix | undo, redo (each disabled when there is nothing to undo or redo). The button groups and the microphone part occlude the drag region, so clicks reach them. Right-aligned, 14 from each side (`TITLE_INSET`), before `window_controls(window, canvas)`: a kit `button` holding the microphone glyph (`icons::glyph` at 13, `text::BODY`; `src/ui_mic.rs`) and, 8 after it, the name of the microphone that would record (truncated, 80 to 240 wide; `text`, or `text_dim` "No microphone"); it opens the Microphones dialog. While recording the name is the microphone in use in `danger_text`, and a 90-wide level `meter` (`success`, `danger` above 0.98) sits to its left, in bar space that was empty, so nothing else moves.
- Tools row, the timeline (`src/ui_tools.rs`): 40 high, `panel`, a 1-point `line` under it, as wide as the track view. It stays in place while recording. Its first 180 points sit over the lane headers and hold the transport, inset 10: play/stop, record/stop (glyph in `danger`), and the time in strong 13 (`text::BODY`) in a fixed 64 slot (`text_strong`: the playhead, else the cursor; `danger_text`: the elapsed recording time). From the waveform's left edge: split into a new track, cut the selection (scissors, the same glyph a Cut has in the modification list), keep only the selection | snapping (magnet; `accent` when on, `text_dim` when off). Right-aligned, inset 10: zoom out, zoom in, fit (zoom steps by 1.5). Range actions are disabled without a selection; while recording everything but record is disabled.

Every icon button has a tooltip naming the action and its key (`tip`) and the action as its label (`labelled`). Shortcuts are gpui actions bound under the `Audio` key context in `src/keys.rs`; while a dialog is open or a text field, number field or menu holds focus they propagate instead, so the key reaches the field.

### Microphones dialog (pattern, Audio Recorder)

A dialog with 460 of content width opened from the microphone button in the title bar, built in `src/ui_dialogs.rs` like Audio Recorder's other dialogs (Rename track, New group, Export with one kit `radio` per format, Discard unsaved changes): a kit `confirm_panel` widened to the content plus `DIALOG_PAD` on each side, the body 8 under the title, kit `actions` with Cancel and a `primary_button` in `accent`, over a `backdrop` that fades in with `fade_in` and cancels on click; Escape cancels too. Rename and New group hold a kit `TextField`, made when the dialog opens, focused with its text selected; Enter confirms. One dim line explains the order, then one row per known microphone in priority order: a kit `checkbox` (no visible label; labelled "Use name", tooltip "Use this microphone"), "1. name" (truncated, 330 wide) over a dim 11.5 state ("recording", "connected", "not connected"), then caret-up and caret-down icon buttons. Name colour: `danger_text` while it is the one recording, `text` when connected and enabled, `text_dim` otherwise. Microphones seen once stay in the list when unplugged, so the order survives. A Close button ends it.

### Track view (pattern, Audio Recorder)

The track view is `src/ui_wave.rs` (lanes and their painting), `src/ui_nav.rs` (ruler, scrollbar, wheel, snapping) and `src/ui_gesture.rs` (pointer drags, tracked through window mouse listeners while a press lasts); menus are kit `ContextMenu`s built in `src/ui_side.rs`. Each lane's body and wave are painted on a gpui `canvas`, one 1-point quad per pixel column. The view measures its own bounds each frame, and fitting divides the project length plus 5% by the measured width.

- A 22-high ruler over the lanes, under the tools row (6-high ticks `line_strong`, labels dim 11.5 at 3 right of the tick, step chosen so ticks are at least 90 apart; a label that would be cut off by the right edge is not drawn). Time runs left to right for the whole project; all lanes share it. The ruler is a grab handle: dragging it pans, clicking it places the cursor.
- A 14-high horizontal scrollbar under the lanes, aligned with the ruler: `panel` track, thumb `raised_hover` (`line_strong` when hovered or dragged), radius 4, at least 24 wide, sized to the visible share of the project plus 10%. Dragging the thumb pans; clicking the track centres the thumb there.
- Snapping: moving a track snaps its start or end, and a selection snaps its edges, to 0:00, the cursor, other tracks' starts and ends, and every cut, within 8 points. A 1-point `accent` guide line spans the ruler and lanes at the snap point while it holds. Alt bypasses snapping.
- Lanes are listed by group, groups in project order. Each group starts with a 22-high row (`GROUP` = `columns::ROW_HEIGHT`, `src/ui_wave.rs`) with no fill and no rule: the group name strong 13 (`text::BODY`) in `text_strong` at inset 10, then, 8 after it (`space::ITEM_X`), the track count ("3 tracks") dim 11.5. Right-click offers "New group...". Up and Down move the selection in this order. There is no separate track list.
- One lane per track, 96 high with a 2-point gap. On the left a 180-wide header (`panel`, `select` when the track is selected), its content centred vertically and inset 10: the name strong 13 (`text::BODY`, truncated) with the length right-aligned in 11.5 (`text_dim`, `text` on the selected lane), and under it play only this track (turning into a stop glyph in `success` while that track plays alone; starts at the cursor when it is inside the track, else at the track's start; clicking a lane while it plays keeps playing that track alone from there), mute (speaker; muted glyph in `danger_text`) and solo (headphones; `accent` when on) icon buttons. Right-click opens the track menu; double-click renames.
- The track body starts at the track's offset: `panel` (`raised` when selected), radius 3, with a 16-high `raised_hover` strip. Dragging the strip moves the track in time. The wave below draws each pixel column's min/max of the channel mix in 1-point `accent` (`text_dim` when muted). Every join between kept ranges gets a 1-point `line_strong` line, so cuts stay visible. A take that was just recorded is scrolled into view and selected, and its wave starts in `danger` and blends to `accent` (section 7).
- Selection: `accent` at 0.18 in dark, 0.28 in light (`theme::selection_alpha()`), over the selected range, on the selected lane only. Cursor: 1-point `text` line on every lane. Playhead: 2-point `success` line on every lane.
- Mouse: click selects the track and places the cursor (and restarts playback there while playing); drag selects (a press becomes a drag after 3 points); Ctrl+wheel zooms around the pointer; Shift+wheel, middle-button drag, ruler drag and the wheel over the ruler or scrollbar pan; wheel elsewhere scrolls the lanes (a wheel line counts as 50 points; there is no vertical scrollbar). The ruler shows the open hand, and the closed hand while it or the middle button pans. Keys: Left and Right pan by a tenth of the view, Home and End jump to the start and the end, Escape clears the selection.

### Modification list (pattern, Audio Recorder)

Right panel for the selected track: name strong 20; a dim line with the kept length "of" the source length and the notes; the source path dim 11.5, truncated with the full path in a tooltip. A "Starts at" time field moves the track; an export icon button at the right end of that row exports this track. Under a separator, "Modifications" strong 16 with the count, a dim note that times are positions in the source file, then one card per modification (`raised`, radius 6, padding 10 left, 6 top and bottom, none on the right, so the remove glyph is as far from the card's edge as the glyph on the left): glyph in `accent` (scissors for Cut, crop for Keep only), the name, a remove icon at the right in `text_dim`, and below it two time fields "from to". Time fields are kit `NumberField`s, 76 wide, shown as m:ss.cc; dragging scrubs 0.01 s per point, a click opens them for typing m:ss.cc or plain seconds. A scrub, a typed edit or a strip drag is one undo step: it starts at the first change and ends at the field's `EditEnded` or the mouse release. The panel is `src/ui_mods.rs`; the fields are rebuilt when the selected track or its number of modifications changes. The empty state tells how to make the first cut.

### Recording view (pattern, Audio Recorder)

While recording, the title bar and the tools row stay where they are; only the ruler and lanes and the content of the right panel are replaced (section 7 has the transition). Both are in `src/ui_record.rs`; the app polls every 30 ms while recording, playing, decoding, importing, exporting or fading, and every second otherwise.

- In place of the lanes, inset 18 on each side: "Recording" strong 20 in `danger_text`, the device name dim, the elapsed time as strong 64 `text_strong` (line height 76), then a `panel` area (radius 3) filling the rest, drawing the incoming peaks as 1-point `danger` columns that scroll left.
- In the right panel: "Microphones" strong 20, a dim line saying that recording carries on with the next connected microphone, then the enabled microphones in priority order, each "1. name" (truncated) over a dim 11.5 state, with 10 x 6 padding; the one in use is `danger_text` on a `raised` card (radius 6). Under a separator, "Log" strong 16 and the recorder's events in dim 11.5, newest at the bottom; the log follows new lines while it is scrolled to the end.

### Launcher popup (pattern, Start)

Start's `src/theme.rs` keeps only its layout values and installs `suite::THEME`; `src/appearance.rs` applies the suite appearance and keeps the watch running, and the popup and the Settings window each keep a `frame::follow`. The popup is `src/launcher.rs` (frame), `src/launcher_frame.rs` (search bar, footer, highlight, motion) and `src/launcher_results.rs` (list, ranking, scrolling). It is a 680 x 440 pop-up window with no title bar, `canvas` fill, body 13 (`text::BODY`), and the kit's `window_edges` outline. It hides on Escape, on losing activation and after a launch. Its content fades in and rises each time it is shown, and the selection highlight glides (section 7). Top to bottom:

- Search bar: 56 high on `suite::glow()` with a 1-point `line` under it and 8 side padding, holding a 36-high field (radius 6, `radius::BUTTON`, 1-point `line` edge, `suite::glow_field()` fill) whose parts line up with the rows': a magnifying glass glyph (16, `icon_dim`) centred in a 20 x 20 slot, then, 10 later, a bare kit `TextField` (placeholder "Search apps and commands", label "Search") that fills the width. It holds focus whenever the popup is shown and no dialog is open.
- Result list: fills the rest, 6 vertical padding (`launcher_frame::LIST_PAD_Y`), scrolls with the kit overlay `scrollbar`. At most 60 matches, plus the built-in entries "Path" (folder glyph), "Environment variables" (list glyph), "Start Settings" (all three tag "Start", gear glyph for Settings) and "Create command..." (tag "Command", plus glyph); the first two open the environment variables window. The selected row is scrolled into view without showing the scrollbar (`quietly`). An empty query lists "Create command..." with the ranked items.
- Footer: 36 high, `panel` fill, 1-point `line` above, 18 left and right padding (`result_row::CONTENT_X`), small text 11.5. Left, truncated: "N results" / "1 result" / "No matches." / "Indexing apps..." in `text_dim`, or a failure note in `danger_text`. Right, `text_dim`: a kit `keycap` "Enter" 6 before "Open", then, 14 later, a `keycap` "Esc" 6 before "Close".

### Result row (pattern, Start)

`src/result_row.rs`. A row is 36 high with 6 x 1 outer inset (`space::ROW_INSET_X`, `ROW_INSET_Y`) around an inner box: 12 side padding, 10 between parts, radius 6 (`radius::ROW`), no border. Left to right:

- Icon slot: 20 x 20 (`icons::SIZE_PX`), content centred. A Windows shell icon or a brand image fills it; a glyph (16) stands in when there is none (plus, gear, app window), in `icon_dim`, `icon` when selected.
- Name: fills the width, truncated, `text`, `text_strong` when selected.
- Status slot, only on a status line (a user command whose kind is Status), 10 from the name and at most 240 wide, right-aligned: the kit spinner (14, `text_dim`) while its command runs, then the result in small 11.5, truncated, in the name's colour, or an error in `danger_text`; the result or error fades in (section 7). A status line runs when its row appears in the results, once per showing of the popup; Enter on its row runs it again and keeps the popup open. Hiding the popup stops every run still going.
- Kind tag on the right, small 11.5, 16 from the name: "App", "URL", "Command", "Status" or "Start", `text_dim`, `text` when selected. NoBS apps have an empty tag.
- NoBS mark in place of the tag, for the suite's own apps: a 15 x 15 brand image 16 from the name. An app whose executable is not built yet also gets "build" (small 11.5, `text_dim`) 6 to the left of the mark.

| State | Row |
|---|---|
| Resting | no fill |
| Hover | `panel` fill |
| Selected | no fill of its own; the list draws one `select` bar (radius 6, `radius::ROW`, the inner box's size) behind the rows at the selected row |

The bar glides when the selection moves by one row and jumps otherwise: on a wrap, Home, End, a click or a new result list (section 7). Selection is the only highlight; hover never moves it. Click runs the row. Right-click on a user-made command opens the row menu (`src/launcher_menu.rs`), a kit `ContextMenu` with "Edit..." and "Delete" at the pointer; apps and built-in entries have none.

### Command dialog (pattern, Start)

`src/command_dialog_view.rs`, used by the launcher and the Settings page through the same host trait. A kit `confirm_panel` titled "Create command" or "Edit command", 460 of content width plus `DIALOG_PAD` (16) on each side, over a `backdrop` that fades in (`fade_in`) and cancels on click. Body 16 under the title, fields 12 apart. Each field has a dim 11.5 caption 4 above it: "Name" (kit `TextField`), "Kind" (a kit `radio_group`, choices 16 apart), then the target field captioned for the kind with a dim 11.5 hint 6 below it. The kinds are URL, Program, Shell and Status; Status adds a "Display" field under the command line, the text the row shows, with `{path}` placeholders filled from the command's JSON output and its own hint. An error shows below the fields in `danger_text`. Actions: Cancel and a `primary_button` in `accent`, "Create" or "Save". Name has focus on open; Enter accepts and Escape cancels through the kit `DialogFocus`.

### Settings page (pattern, Start)

`src/settings.rs` (window) and `src/settings_view.rs`, `src/settings_appearance.rs` (sections). A 760 x 640 window (minimum 560 x 400), client-decorated, with a seamless kit `top_row` on `canvas` (no fill of its own): `app_mark` (`icons::MAGNIFYING_GLASS` U+E30C, "Start") at `leading_inset()`, then, 16 later (twice `space::ITEM_X`), the breadcrumb "Settings", then `window_controls(window, canvas)`. The page scrolls under it with the kit scrollbar; its content is at most 760 wide with 24 padding and 28 between sections. A section is a title in section type 16, strong, `text_strong`, 10 above a card; the title row can carry a button on the right.

- Card: `panel` fill, 1-point `line` border, radius 10 (`radius::CARD`), content clipped. Rows inside are 34 high with 12 side padding and 12 between cells; a 1-point `line` divides rows.
- Commands: "Add command..." button in the title row; a card with a small 11.5 header row (Name 160 wide, Kind 80, Target filling, a 92-wide actions slot) over one row per command (name `text_strong`, kind and target `text_dim`, "Edit..." and "Delete" kit `quiet_button`s 16 apart). Empty: a dim note in 12 x 12 padding. A save failure shows above the card in `danger_text`.
- Appearance: a 42-high first row, "Theme for every NoBS app" left and a kit `radio_group` (label "Theme") right with System, Light and Dark 16 apart; choosing one saves the suite appearance file and applies it ("Theme not saved: ..." in the page's note on failure). A 1-point `line` divides it from the kit `checkbox` "Show Windows app icons", in 12 x 10 padding.
- Hotkey (`src/settings_hotkey.rs`): a 42-high row, "Show the launcher" left and a kit `radio_group` (label "Hotkey") right with Alt+Space, Ctrl+Space and Windows key 16 apart; choosing one registers it at once and saves it. While Windows key is chosen a `text_dim` line under the row says the Windows Start menu stays on Ctrl+Esc and that Win shortcuts work as before. A failed registration adds a `danger_text` line under the row and the previous choice stays in force.
- Apps index: a 42-high row with the status ("N apps indexed from the Start menu." or "Indexing apps...") and a "Rescan" button, disabled while scanning.
- Start (`src/settings_start.rs`): the kit `checkbox` "Run Start when you sign in to Windows" in 12 x 10 padding ("Startup not changed: ..." in the page's note on failure); a 1-point `line` divides it from a 42-high row with a dim line about running in the background and a "Quit Start" button.

### Environment variables window (pattern, Start)

`src/env_window.rs` (window, filter bar, footer) and `src/env_list.rs` (sections), opened from the launcher entries "Environment variables" (list glyph) and "Path" (folder glyph), both tagged "Start". A 960 x 680 window (minimum 600 x 420), client-decorated like the Settings page: a seamless kit `top_row` with `app_mark` "Start", the breadcrumb "Environment variables" and `window_controls`. A second open activates the window already there. Top to bottom:

- Filter bar: a kit `TextField` (label "Filter variables", placeholder "Filter by name or value") with 24 side padding, 4 above and 12 below, and a 1-point `line` under it. It has focus on open and filters both sections live by name or value, case-insensitive.
- Page: fills the rest and scrolls with the kit `scrollbar`; 24 side and 20 vertical padding, 28 between sections. Each section is the Settings page's section title over a card ("Your variables (N)" with an "Add variable" button in the title row; "System variables (N), read only"). A card starts with a small 11.5 `text_dim` header row, Name and Value. Rows have 12 side padding, 12 between cells and a 1-point `line` between them. The name cell is 28% of the row (at least 160, at most 340); the value cell takes the rest, so both grow with the window.
- Your variables: 6 vertical padding, a kit `TextField` for the name and one for the value, then an `icon_button` X ("Remove variable"). The Path row adds a kit `quiet_glyph_button` before it: caret right "Edit as list", or caret down "Hide list" while open. Open, the value cell reads "N folders, one per line below" in `text_dim`, and under the row each folder is a line aligned with the value column: a `TextField`, a "Missing" mark (small 11.5, `danger_text`) when the folder does not exist, then caret-up, caret-down and X `icon_button`s 4 apart; the last line is an "Add folder" field and button. A blank list reads "You have no variables of your own yet." or "No variables match." in `text_dim`.
- System variables: 8 vertical padding, top-aligned, all `text_dim`; the value wraps rather than being cut. The system Path is one folder per line, 2 apart, each with the "Missing" mark.
- Footer: 52 high, `panel` fill, 1-point `line` above, 24 side padding, 16 between parts: a note (truncated; `danger_text` for errors such as "Not saved: ..."; `text_dim` for "Saved. Programs started from now on see the change." or, with no note, "Unsaved changes. Programs started after saving see them."), the hint "Enter  Save    Esc  Close" in small `text_dim`, a "Revert" `button` and a "Save" `primary_button` in `accent`, both disabled until something changed.

Keys: Enter in any field, or on the window, saves. Escape in a non-empty filter clears it; otherwise it closes the window, and with unsaved changes the first Escape shows "Unsaved changes. Esc again discards them and closes." in `danger_text` and the second closes.

### Settings page (pattern, Whisper)

`src/ui/settings_window.rs` (window, page, section, card, row) with the sections in `src/ui/settings_models.rs`, `settings_keys.rs` and `settings_system.rs`. A client-decorated window, "NoBS Whisper Settings", minimum 560 x 420, with a seamless kit `top_row`: `app_mark` "Whisper", the breadcrumb "Settings", `window_controls`. The page is centred (`mx_auto`), at most 760 wide (`PAGE_MAX`), with 24 padding (`PAGE_PAD`) and 28 between sections (`SECTION_GAP`); a notice shows above the sections in `danger_text`. Sections: models, keys, devices, listening, permissions. A section title is section type 16, strong, `text_strong`, 10 above its content, with an optional aside on the right. Card: `panel` fill, 1-point `line` border, radius 10 (`radius::CARD`), content clipped; rows inside are at least 42 high (`ROW_HEIGHT`) with 12 side padding and 12 between cells (`CELL_PAD`), a 1-point `line` between rows. Vocabulary terms are chips: 24 high, `raised` fill, radius 6 (`radius::BUTTON`), 8 left and 6 right padding, the term then its remove button 4 apart.

### Git window layout (pattern, Git)

App code is `Git/src/ui/` (`layout.rs` frame, `shell.rs` state and split sizes). NoBS Git is a branch viewer and comparer with the everyday branch actions (title status and actions, below). The body is three kit split panes (`split::split`), each with its own `SplitState`. Left, the branch tree on `panel`, a fixed 280 (`SIDEBAR_WIDTH`; minimum 200; the right side keeps at least 420, or more when the centre's own splits need it: section 6, "Split pane", Nesting). Right, the centre directly under the title bar: there is no view row (since 2.91 its controls sit in the title bar, "Title status and actions" below). In the Log view the centre is the log over a bottom split of the commit details and the file diff (vertical, 0.58 to the log, minimums 140 and 160; the bottom is horizontal, 0.38 to the details, minimums 260 each). In the Compare view the centre is the compare view (below). With no repository open the body is the start screen (below).

- View controls (`view_row.rs`, `Shell::view_controls`): in the title bar's lead slot after the branch button, 8 apart, only with a repository open and not in Changes mode. First the Log / Compare tabs, a kit `segmented` control labelled "Log" and "Compare a ↔ b" (short ref names), or "Compare" while no pair is chosen; their tooltips name the key (Ctrl+L, Ctrl+D; Cmd on macOS). In the Log view a kit `TextField` filter follows (320 wide, shrinking to 120: `FILTER_WIDTH`, `FILTER_MIN_WIDTH`). In the Compare view with a pair chosen: the "Search in changes" field (same widths) and its search-kind `quiet_button` 4 apart (Compare view, below), the compare mode toggle, and the kit spinner (14, `text_dim`) while the comparison loads. There is no scope label. Controls in the title bar call `.occlude()` so the window drag area does not take their clicks.
- Separation: the branch panel is `panel` and the centre `canvas`; the split divider's 1-point `line` runs from the title bar's bottom to the status bar, and the title bar's sidebar cell draws a 1-point `line` on its right (Git adds it, `title.rs`; the kit `sidebar_cell` has none since 2.90), so one line runs from the top of the window to the status bar.
- Content fade: switching Log and Compare, the compared pair or the branch scope fades the centre in from 40% to 100% (section 7).
- Status bar: the kit's `chrome::status_bar` (section 6, "Status bar"); hidden on the start screen. Its left side holds the commit count, or in Changes mode "2 staged · 3 changed · 1 untracked" in `text_dim`, preceded by "1 conflicted · " while any file is conflicted (empty until the list has loaded; the read error in `danger_text` when the working tree could not be read). An open-folder error while a repository is open ("<path> is not inside a Git repository and holds none.") appears there as an operation note in `danger_text`, and the repository stays open.

### Title status and actions (pattern, Git)

`title.rs`, `title_state.rs`, `picker.rs`, `ops_ui.rs`, `dialogs.rs`, `cleanup.rs`, `log_menu.rs`. The seamless layout (kit `top_row` on `canvas`, then `window_controls(window, canvas)`) in two cells. The sidebar cell is the kit's `sidebar_cell`, as wide as the branch panel (`SplitState::resolved_first`) plus its 1-point divider, with a 1-point `line` on its right that Git adds (`border_r_1`), continuing the split divider; from `leading_inset()` it holds `app_mark` (`glyph::SPLIT_HORIZONTAL`, "NoBS Git") and, 8 later, the repository switcher button (below). The content cell is the kit's `title_slots` with the sidebar cell's width as `leading_x`: the status buttons in the lead slot from 14 in, 8 apart, and the actions in the actions slot, 14 after the status buttons (8 before 2.88) and 14 before the window buttons. The status buttons are the branch button (a `quiet_button` in `text_strong` with the branch name or "Detached at abc1234" and a caret-down glyph; tooltip "Check out another branch (Ctrl+B)") and the view controls (Git window layout, above). The actions, end-aligned and 4 apart, are two icon-only `icon_button`s, Refresh (`glyph::REDO`, tooltip "Refresh (F5)") and Fetch (`glyph::CLOUD_ARROW_DOWN`, tooltip "Fetch: download from every remote and prune deleted branches"), then the `quiet_glyph_button`s Pull (`glyph::IMPORT`) and Push (`glyph::EXPORT`), which keep their text and counts. Every Git tooltip is a kit `hoverable_tooltip(tip(..))`, so its text can be reached, selected and copied. Pull and Push carry the upstream counts in their labels ("Pull ↓1", "Push ↑2"; no count when there is nothing to move); their tooltips name the upstream ("Fast-forward from origin/main: 1 commit to pull", "Push to origin/main: 2 commits to push", "Tracks origin/x, which no longer exists"). Pull is one split control: the Pull button, a 1 x 14 `line` rule, and a caret that is the same quiet glyph button with 4 side padding, so both halves share the quiet colours. Pull runs a fast-forward pull; the caret opens a kit `ContextMenu::anchored_to` the split control's bounds with "Pull (fast-forward)", "Pull (rebase)" and "Pull (merge)". The caret opens the menu on click or Enter/Space, and only while Pull is enabled; the menu items share that state. Pull is disabled without an upstream and Push when detached. With no repository open the row holds only `app_mark` and the window buttons.

- Branch picker: a kit `FilterList` ("Check out a branch", default width) anchored under the branch button: its top at the button's bottom (the title bar's height before the button has been drawn), its left at the button's left, kept `space::WINDOW_MARGIN` from the window's sides and bottom, so at the minimum height the list shrinks and scrolls (`chrome_state.rs`, `popup_frame`): local branches, then remote ones with the trailing "remote"; the current branch in `accent` with the trailing "current", disabled, so the keys skip it. The first other match starts selected; Up and Down move the selection, Enter checks out the selected branch, a click checks out its row, Escape or a click outside closes it and returns focus to the element that had it when the popup opened (the Shell root if that element is gone). A remote branch checks out as a tracking branch. Ctrl+B opens it from anywhere in the window.
- Operations: one at a time, in the background; every action button is disabled while one runs. The button that started Fetch, Pull (either half) or Push shows the kit spinner (13.5, `text_dim`) in place of its glyph while it runs. The status bar's left shows the kit spinner (14, `text_dim`) and "Pulling..." while it runs, then the result line ("Pulled with fast-forward.") in `text`, or git's message in `danger_text` with the full text in a tooltip, fading in (section 7); the commit count (or the Changes counts) moves to the right. Every operation reloads the repository afterwards.
- Context menus: a local branch adds "Checkout" and "Delete branch", a remote branch "Checkout" and "Delete from remote"; every branch menu ends with "Clean up branches...". A log row's right-click menu has "Cherry-pick onto main", "Checkout this commit (detached)" and "Copy hash". Cherry-pick, detached checkout and remote delete confirm first in a kit `confirm_panel` (confirm in `primary_button`, `danger` for deletes, `accent` otherwise). A local delete that git refuses as not fully merged asks "Delete x anyway?" with "Delete anyway". A cherry-pick that stops with conflicts lists the files with the kit `warning` and offers "Abort cherry-pick".
- Branch actions: one `icon_button` (`glyph::LIST`, `text_dim`, tooltip "Branch actions: flow, clean up") right of the branch filter opens a `ContextMenu::anchored_to` the button with "Branch flow..." and "Clean up branches...". Top-row buttons call `.occlude()` so their clicks are not taken by the window drag area.
- Clean up branches: from "Clean up branches..." in the branch actions menu or the branch menu. A `confirm_panel` listing the local branches merged into HEAD whose upstream is gone as kit checkboxes on the dialog inset, all checked ("No merged branches whose remote is gone." when none), with an outlined "Fetch" at the left and "Cancel" and "Delete N branches" (`danger`) at the right; Fetch reloads the list.
- Dialogs (confirm, conflict, clean up, branch flow, propagate): one body recipe in `dialogs.rs`: title, the kit `subtitle`, 12, then the content (a list on a `canvas` inset with `INSET_PAD` x `INSET_PAD_Y` padding, radius `radius::INSET`, rows at least `dialog::LIST_ROW_HEIGHT` high, scrolling past `dialog::LIST_MAX_HEIGHT`; or a note, error or warning), then the kit `actions`. The backdrop fades in with `dialog::fade_in`. Keyboard focus goes through the kit's `DialogFocus` (one per window): dialogs with a non-destructive main action (an `accent` confirm, branch flow, propagate) take Enter as that action and start focus on the panel; destructive ones (a `danger` confirm, clean up, the conflict dialog) have no default and start focus on Cancel or Close. Escape, Cancel and a click outside close the dialog, and focus returns to the pane that had it (the Changes list, branch tree or log).

### Start screen and repository switcher (pattern, Git)

`start_screen.rs`, `repo_switch.rs`; the recent list is `src/recent.rs`, kept as JSON in a `Git` folder beside the suite appearance file (a state folder named by an environment variable replaces it for tests and the demo). Every repository that opens moves to the top of the list; the same folder is listed once (case-insensitive on Windows).

- Start screen: the body with no repository open. A 560-wide column 96 from the top, 12 between parts: "Open a repository" (heading 20, `text_strong`); a `text_dim` line ("Open a folder that holds a Git repository, or a folder of repositories."); an error in `danger_text` when opening failed; the recent list in a kit `card` with 4 padding (at most 400 high, then it scrolls); and an "Open folder..." `primary_button` that opens the system folder picker.
- Repository row (start screen): 44 high, 12 side padding, radius 6 (`radius::ROW`), 8 between parts. The folder name in weight 600 (`theme::STRONG`), `text` (`text_strong` when selected), over the full path in small 11.5 `text_dim`, both truncated. Selected `select`; hover `raised_hover`. A folder that no longer exists is drawn at 0.8 opacity (`DISABLED_ALPHA`) with "missing" in small `text_dim` at the right; opening it says "<path> no longer exists. Remove it from the list with ×." in `danger_text`. On the start screen each row ends with an × `icon_button` in `text_dim` (tooltip "Remove from the list").
- Start screen keys and mouse: Up, Down, Home and End move the selection; Enter or a click opens the row; with an empty list, Enter opens the folder picker.
- Repository switcher: the title bar's repository name is a `quiet_button` with a caret-down glyph (tooltip "Switch to another repository (Ctrl+O)"; disabled while an operation runs, tooltip "Wait for the running operation to finish"). It opens a kit `FilterList` 440 wide, anchored under the switcher button the same way as the branch picker (left at the button's left, clamped to `WINDOW_MARGIN`, with `WINDOW_MARGIN` clear at the bottom): "Find a repository" (matches the full path, case-insensitive), the recent repositories except the open one as two-line rows (folder name over the full path; a missing one faded with the trailing "missing"; "No other repository opened before." when none), and the footer actions "Open folder..." (folder glyph) at the left and "Close repository" (× glyph, back to the start screen) at the right. Up and Down move the selection; Enter or a click opens the selected repository (a missing one says it no longer exists); Escape or a click outside closes it and returns focus to the element that had it when the popup opened (the Shell root if that element is gone). Opening another repository resets the window: the log stream is cancelled, filters, selection, the compare pair, menus and dialogs are cleared.

### Branch tree (pattern, Git)

`branches.rs` (tree model), `branches_view.rs`. The top has a filter field (kit `TextField`; the row has 8 side and 4 vertical padding, `FILTER_PAD_Y`, and no rule under it), and beside it, only while exactly two branches are selected, an outlined "Compare" `button` (tooltip "Compare the two selected branches"); with any other selection the filter takes the full width, and the how-to stays on the Compare view's idle note. Below, kit tree rows (`table::tree_row_marked`) in three sections, Local, Remote and Tags (empty ones left out), with an "All branches" row first while no filter is typed; folders come from the `/` in branch names and open and close with the disclosure triangle. A filter keeps the rows whose name contains the text, case-insensitive, and every folder on the way open. Row text is `text`; the current branch is `accent`; sections and "All branches" are `text_strong`. With a filter that matches nothing the tree says "No branches match the filter."

- Tracking info: a 72-wide cell at the right of a branch that has an upstream, reading "↑2 ↓1" (ahead, behind), nothing when level, and "gone" in `text_dim` when the upstream no longer exists. The row's tooltip spells it out ("Tracks origin/x: 2 ahead, 1 behind"; "Current branch").
- Mouse and keys: a click opens that branch's history in the Log view; Ctrl-click toggles and Shift-click extends the selection over branches (the kit `selection::Selection`); double-click on a folder opens or closes it; right-click opens a kit `ContextMenu` of branch actions at the pointer (Shift+F10 or the Menu key, under the focused row, 8 in from its left edge). Shift+Up / Shift+Down extend and Ctrl+Space toggles the selection from the keyboard (kit selection keys, only while the branch pane has focus; no select-all); from a folder, section or "All branches" row, Shift+Up / Shift+Down select the nearest branch above / below it. Keys are in section 8.

### Repositories mode (pattern, Git)

`src/git/workspace.rs` (scan), `src/ui/workspace.rs` (model, open, activate), `src/ui/workspace_view.rs` (tree and keys). Opening a folder the user chose (a command-line folder, the folder picker, a recent entry; never the working directory NoBS Git was started in) scans it for Git repositories: a folder holding a `.git` folder is a repository (a `.git` file, as in a submodule or a linked worktree, is not, so a superproject opens as one repository); inside a repository a folder its `.gitignore` rules ignore (`git ls-files --others --ignored --exclude-standard --directory`) is skipped unless it is itself a repository, so a meta repository that ignores its project folders still lists them; `.git` and symbolic links are never followed. Each repository's linked worktrees come from `git worktree list --porcelain` (`src/git/worktree.rs`), wherever they are on disk; the main worktree, bare entries, prunable ones and any whose folder no longer exists are left out. With two or more repositories and worktrees found the folder opens as a workspace, so one repository with a linked worktree opens as one too. A repository opened without a scan (the working directory NoBS Git was started in, or a path inside a repository) also opens as a workspace when it has linked worktrees: the main worktree is the workspace root and its only repository, the repository opened is active (a linked worktree's `.worktrees` row is opened to show it); with fewer it opens as one repository, as before, and a folder that holds none says "<path> is not inside a Git repository and holds none."

- Levels (`src/ui/folder.rs`): the repository list is a level above the tabs, not a tab. At the folder level the left panel is a header row "Repositories · N" (32 high, `text_dim`) over the tree, the right side is the folder summary (below), the title bar holds `app_mark`, the switcher with the folder name, and in the actions slot Refresh, "Fetch all" and "Pull all ↓N" with a caret menu, and the status bar reads "N repositories · M with changes". Inside a repository the left panel shows the scope row, then the Branches / Changes / Files tabs. Entering a repository opens it on the tab it last showed this session (Branches the first time); the "‹" back button or Alt+Up returns to the folder level with the repository still loaded and focused in the list.
- Scope row (`src/ui/scope_row.rs`): 32 high, 1-point `line` under it: a "‹" `quiet_button` (tooltip "Back to the repositories (Alt+Up)"), the repository name in `text_strong` at `MEDIUM` weight, its branch as a kit tag, the same numbers as its list row, and a caret `quiet_glyph_button` that opens a kit `ContextMenu` of every repository in the folder with its "~N ↑N ↓N", the current one checked; choosing one enters it on the current tab.
- Folder summary (`src/ui/folder_view.rs`, `src/ui/folder_rows.rs`): a 32-high totals row ("N repositories · M with changes · B behind · P to push", `text_dim`), then, in a kit `scroll_area`, groups titled in `SMALL` `MEDIUM` text: "Changed · N" with one 26-high line per repository with changes (name, branch tag, numbers, a "Push ↑N" `row_action` when it tracks an upstream and is ahead without having diverged) followed by up to 8 of its files as kit `StatusCell` rows (name and folder, indented 26) and "… N more"; "Needs attention · N" in `danger_text` (detached, upstream gone, diverged, or skipped or failed in the last batch, with the reason); "Behind · N" and "To push · N"; then "Clean and up to date: <names>". All clean: "All N repositories are clean and up to date."; before the statuses load: "Reading the repositories...". The summary is read-only: a click on a file opens its repository on Changes with that file selected, on "… N more" or a changed repository's line on Changes, on any other line on its remembered tab.
- Fetch all / Pull all (`src/git/batch.rs`): run on every repository at once, each in the background; the whole run is one operation (other actions are disabled and the status bar shows a spinner and "Fetching 3 of 11..."); each repository's row shows a spinner while it runs and then its outcome in `SMALL` text with git's message as tooltip ("fetched", "pulled", "skipped: no upstream", "failed" in `danger_text`). Pull all uses the Pull mode chosen in its caret menu (fast-forward by default, rebase, merge); a repository that is detached, has no upstream or a gone one, or has diverged under fast-forward is skipped, and git refusing because local changes would be overwritten counts as skipped, not failed. One failure never stops the others. The result reads "Pulled 6 · 2 skipped · 1 failed." (`danger_text` when any failed). There is no Push all.
- Tree: kit tagged tree rows (`table::tree_row_tagged`). A repository inside another is its child; folders that are not repositories are folded into the child's label as a path ("deep/nested"); the opened folder's own repository, when it is one, is the root row. A repository with linked worktrees has a `.worktrees` row as its first child (name in `text_dim`, tooltip "Linked worktrees of this repository", no tag or cells) that starts closed and holds one row per worktree, named by its folder and sorted by name; a click or Enter on it opens or closes it and never opens a repository. A worktree row behaves like a repository row. A row with children has a disclosure and opens and closes on its chevron; repository rows start open. The active repository's name is `accent`; the focused row is `RowMark::Focused` only while the repository list has keyboard focus, `Selected` otherwise. Tooltip: the full path, with "(on <branch>)" once the status has loaded. The tab counts repositories only, not worktrees.
- Status: each row shows its repository's state, read with one `git status --porcelain=v2 --branch` per repository, plus `git diff HEAD --shortstat` (`git diff --shortstat` before the first commit) when it has changes, all in parallel in the background (`src/git/workspace_status.rs`, `src/ui/workspace_status.rs`), after a scan, on F5, when the window is activated and after every operation. The current branch ("detached" without one) is the row's tag, right after the name. The numbers sit together at the right end of the row (the row's trailing element, 8 side padding, 6 between values, sized to its values), and a value that is zero or empty is left out rather than kept as a gap: changed files as "~3" (tooltip "3 changed files"), lines added as "+12" in `success` and lines removed as "−4" in `danger_text` (staged and unstaged together against the last commit, untracked files not counted; tooltips "12 lines added", "4 lines removed"), and the upstream counts as "↑2 ↓1" in `text_dim` (shown only when ahead, behind or gone; the branch tree's tracking format; tooltip "2 commits to push, 1 commit to pull (origin/main)", "Up to date with origin/main" or "No upstream"; "gone" with tooltip "Tracks origin/x, which no longer exists" when the upstream was deleted). A row shows none of these until its status has loaded.
- Select and open: a click or Enter enters the repository (one gesture; no double-click meaning); newly opened, its log is scoped to its current branch (all branches when detached or unborn). The opened folder's own repository is named "<name> (root)". The title's switcher reads "<folder> / <repository>". Up, Down, Home, End, Page Up and Page Down move the focus without starting git; Right and Left open and close a row, Left on a closed or leaf row moves to its parent; Ctrl+1 / Ctrl+2 / Ctrl+3 enter the focused repository on that tab. F5 rescans the folder.
- Memory: the recent list keeps the workspace folder, not each repository, with the last active repository (`active` in `recent.json`); reopening the folder makes that repository active again; with none remembered, a folder that is itself a repository opens with that repository active, any other folder with none. The repository switcher lists recent entries except the open workspace.

### Files mode (pattern, Git)

`src/git/files.rs` (folder listing), `src/git/file_changes.rs` (change colours), `src/ui/files.rs` (model), `src/ui/files_view.rs` (tree and keys). "Files" is the last tab of the left panel's mode switch (tooltip "Files and folders of this repository: click a file to see its contents", Ctrl+3) and shows the folder tree of the active repository or worktree, the worktree's own folder for a worktree. Kit tree rows (`table::tree_row_marked`), folders first then files, each sorted case-insensitively; every entry is listed except `.git`; a folder's entries are read when it is first opened, in the background. Entries git ignores (`git check-ignore`) and everything inside an ignored folder are in `text_dim`. Other rows take their colour from the working tree's status (the Changes tab's `git status`, refreshed with it): modified and renamed files in `modified`, added and untracked in `success`, and a folder in the colour of the changes inside it, `modified` before `danger_text` (deleted) before `success`, so a folder whose only change is a deleted file is `danger_text`; unchanged rows are `text`. A click selects a row, focuses the list and opens or closes a folder; a selected file's contents show on the right in the kit diff view, read-only, unified, with nothing collapsed, in contents mode (`DiffView::set_contents`: one line-number column instead of the old and new pair). Up, Down, Home, End, Page Up and Page Down move the selection; Right and Left open and close a folder, Left on a closed or file row moves to its parent; Enter opens or closes a folder. A folder that is another repository of the open workspace is a leaf tagged "repository" (tooltip "A repository of its own: click to open it") and a click enters that repository. An empty folder root says "This folder is empty." The title bar hides Log | Compare in Changes and Files.

### Branches and Changes modes (pattern, Git)

`changes.rs` (model), `changes_view.rs` (mode switch, commit box, list), `changes_rows.rs` (rows), `changes_ops.rs` (stage, unstage, discard, commit). The top of the left panel is a two-tab switch, "Branches" and "Changes N" (N is the working tree's change count; the tooltip gives the breakdown, "Working tree changes: stage, discard and commit. 1 staged, 1 not staged, 1 untracked.", and the key Ctrl+2; Ctrl+1 for Branches), a kit `segmented` control (always three tabs, Branches, Changes and Files, with the scope row above them in a workspace), the same look as the Log and Compare tabs, in a row 32 high (`compare::BAR_HEIGHT`, the same as the file diff header, so the lines under them meet; 8 side padding, 1-point `line` under it); the chosen mode lasts for the session. Branches shows the branch tree; Changes replaces it with a VS Code style Source Control list and the right side shows the selected file's diff at full size, directly under the title bar (Refresh is in the title actions) (kit diff view in the file diff pane; the log is hidden). Switching mode fades the left pane and the right side in from 40% (section 7); a file that moves to another group (staged, unstaged) fades into its new place over 180 ms. Entering Changes with nothing selected selects the first file (Conflicts, Staged, Changes, Untracked order) and shows its diff. When the working tree cannot be read, the list says "Could not read the working tree: <git's message>" in `danger_text` instead of "clean", the tab shows no count, and Refresh tries again.

- Commit box: 8 padding, 6 between parts, no rule under it. A multi-line message field, 1 to 6 rows (`MESSAGE_LINES` in `src/ui/changes_ops.rs`); a "Description" disclosure, a `quiet_glyph_button` (caret down while closed, caret up while open; a Tab stop, so Enter or Space opens it) that shows the multi-line "Description (optional)" field, 3 to 8 rows (`DESCRIPTION_LINES`), and focuses it; the field stays shown, and the disclosure disabled, while it has text. Both fields are kit `TextField::multiline`. Then a full-width `primary_button` "Commit", enabled when something is staged and the message is not blank. Enter starts a new line in either field; Ctrl+Enter (Cmd+Enter on macOS) commits from anywhere in the pane, the fields included. The commit message is the message (its first line the subject, any further lines kept), then a blank line and the description. A successful commit clears both fields. `--mode changes --message <text>` pre-fills the message for screenshots (`\n` in the text is a line break).
- List: kit section rows (`table::section_row`) Conflicts, Staged changes, Changes and Untracked with counts, empty groups left out, each opening and closing on click; on hover a header shows "+" (Stage all) or "−" (Unstage all). Inside a group the files form a folder tree (`changes_tree.rs`, `path_tree.rs`), folders first then files, each sorted case-insensitively; a chain of folders holding only one folder shows as one row ("specs/launcher"), as in the Compare tree. Folder rows are kit tree rows (`table::tree_row_glided`) indented 12 per level (`INDENT`), open by default, opening and closing on click, with the folder path as tooltip. Group headers and folders are selectable like files (a click selects the row and opens or closes it); with one selected the diff pane is empty. File rows are 22 high (`columns::ROW_HEIGHT`, `changes_rows.rs`) and hold a kit `StatusCell` (M, A, D, R, T; U untracked; ! conflict in the conflict colour) with the file name only, indented like a leaf tree row (`CELL_PAD_X` + depth × `INDENT` + `ICON_BOX`). Selected rows take a fill only, no outline: `select` while the list has keyboard focus, `select` at 0.5 (`selection::BLURRED_SELECT`) when it does not; hover is `raised`; the fill glides between rows, headers included (`row_fill_mark`, `section_row_glided`, section 7); a rebuilt list (repository open, refresh, stage or unstage, a group opened or closed) starts a fresh glide, so the fill appears on the selection's new row without sliding there. The commit log and changed-files lists do the same when they reload.
- Row actions: on the selected file row they sit in the row's flow after the name, with no backing, and the name truncates before them; on hover over another row, and on a group header, they appear at the right over an opaque fill of the row's colour (`raised` on hover; on a selected header `select`, or `select` at 0.5 while the list is not focused) so the glyphs never draw over the name: "+" Stage or "−" Unstage, and on unstaged and untracked rows an undo-glyph Discard that asks first (a danger confirm; for an untracked file it says the file is deleted from disk).
- Diff sides: staged rows HEAD → index, unstaged rows index → working tree, untracked rows empty → working tree, conflicts HEAD → working tree; the header caption names the sides.
- Keys and mouse: Up, Down, Home, End, Page Up and Page Down move the selection over every row, headers and folders included; Right opens a closed group or folder and on an open one moves to its first child; Left closes an open group or folder and otherwise moves to the parent row; Enter or a double-click stages or unstages the row; Space stages or unstages it and moves the selection to the next file (the previous one when it was last), for walking through the changes. Space and Enter act only while the list has focus, so both still type in the commit fields. Delete (and Cmd+Backspace on macOS) discards the selected file through the same confirmation. The list refreshes after every operation, on F5 and when the window becomes active.

### Branch flow and propagate (pattern, Git)

`ui/flow.rs`, `ui/flow_menu.rs`, `ui/propagate.rs`, `ui/propagate_view.rs`; the data in `git/flow.rs`, `git/flow_plan.rs`, `git/flow_merge.rs`. The flow is read from `.branchflow.yml` at the repository root.

- Flow group: when the file exists, a "Flow" section heads the branch tree, listing the local branches it names flat (full names, no folders) in the file's entry order; a pattern entry places its matches there sorted by name. Local lists the rest.
- Behind-flow hint: when a branch that propagates into a flow branch has commits it lacks, the row shows a neutral pill "3 behind main" at the right of the name area, left of the tracking cell: small 11.5 `text_dim` on `text_dim` blended 0.18 into `panel` (opaque), 6 side padding, radius 4 (`radius::MARK`), drawn over the row so a long name runs under it (a cell does not fit beside the 240 name minimum). Arrows are kept for upstream tracking only. Every flow branch's tooltip adds where it propagates and, when behind, how many commits it lacks from which branch.
- Flow view: "Branch flow..." in the branch actions menu opens a `confirm_panel` "Branch flow" with the dialog inset listing the edges, one row each ("release → main", truncated, with "propagates" or "manual merge" at the right), the parse error in `danger_text` when the file is malformed, or "This repository has no .branchflow.yml." with a primary "Create .branchflow.yml" that writes a template from the branches found. Outlined "Reload" at the left, "Close" and primary "Edit file" (opens it in the system's default app) at the right.
- Propagate dialog: "Propagate from X..." and "Merge X into Y..." in the branch menu open a `confirm_panel` listing each step on the dialog inset, every line one row high: "main → develop" in `text_strong` with "fast-forward · 3 commits", "merge · N commits" or "up to date" in `text_dim` at the right, and "Conflicts in <paths>" in `danger_text` below (it wraps when long). "Cancel" and primary "Merge N steps"; after the run each step reads its result ("merged: fast-forward", "stopped here: conflicts" in `danger_text`, "not run") and one "Close" remains. Nothing is pushed. The result subtitle tells three cases apart: every step merged ("Merged locally. Push each branch when you are ready."), stopped after some steps merged ("Merged 1 step. Stopped at a → b because of conflicts in <paths>. The steps before it stay merged locally. Nothing is pushed."), and stopped before any merge ("Nothing was merged. Stopped at a → b because ...").

### Log row (pattern, Git)

`log_view.rs`. A kit `header_row` (no fill, 1 px `line` under it) holding Git's own `heading` cells rather than the kit's `header_cell`: Subject, Author 160, Date 150, Hash 84, each a kit `text_cell` (8 cell padding) in body 13, strong, `text_strong`, where a kit `header_cell` label is small 11.5, medium weight, `text_dim`. This differs from every other table header in the suite. It sits over 22-high rows (`columns::ROW_HEIGHT`, 6 x 1 outer inset, radius 6 inner box). Left to right: the commit graph (kit `commit_graph_row`, 8 left padding, hidden while a filter is on), the subject with ref pills before it (8 padding, 4 between), then author and date in `text_dim` and the short hash in the monospace face at 12.5. Selected: `select` fill and every cell `text_strong`, gliding between rows (`row_fill`, section 7); hover `raised`; no outline: the fill is full `select` while the log pane has keyboard focus and `select` at 0.5 (`selection::BLURRED_SELECT`) when it does not (the same rule holds for the branch tree, the repository list, the Changes list, the commit details' files, Compare's file tree and a commit's files: `row_fill_mark`, or `row_look::status_tree_row`). The filter marks its matches in the subject, author and hash with an `accent` fill at 0.38.

- Ref pill: a small 11.5 `text_strong` label, 6 side padding, radius 4 (`radius::MARK`), filled with its hue at `fills().graph_fill` (0.20 dark, 0.28 light): `accent` for the checked-out branch (HEAD), `success` for a local branch, `line_strong` for a remote branch, `text_dim` for a tag or other ref. The name is always printed, so hue is never the only signal.
- Empty: "No commits on this branch yet." or, with a filter, "No commits match the filter."

### Commit details pane (pattern, Git)

`details_view.rs`. Left of the diff, below the log. A message block (12 padding, 8 between lines, at most 240 high, scrolls with the kit scrollbar): the subject strong in `text_strong`, the body in `text`, then small 11.5 label and value lines in `text`, labels `text_dim`: Commit (full hash), Author (name, email, date), Committer only when it differs, and Parent or Parents (short hashes). Under a 1-point `line`, "Changed files · N" strong in `text_strong`, then 22-high file rows (`columns::ROW_HEIGHT`; selected `select` gliding between rows, hover `raised`, focus outline as in the log): a kit `StatusCell` (copied files show R), and for a rename "from old path" in small `text_dim`. Empty, loading and failure notes are kit `empty_note`s ("Select a commit to see its message and changed files."; a failure in `danger_text`). Selecting a file shows its diff in the diff pane to the right.

### Compare view (pattern, Git)

`compare/mod.rs` (frame), `header.rs`, `commits.rs`, `commit_rows.rs`, `files.rs`, `tree.rs`. Opened from "Compare" in the branch tree, on `canvas`; with no pair chosen it says "Pick two branches to compare: Ctrl-click a second branch, or right-click a branch and choose Compare with the current branch." (Cmd-click on macOS). It has no header of its own: the pair, the search and the mode toggle sit in the title bar's view controls (Git window layout, above). Under the title bar, a vertical split (0.34 to the top, minimums 120 and 200) of the commit lists over a horizontal split (380 fixed, minimums 220 and 360) of the file tree and the file diff. On first load, and when a commit is inspected, the first file is selected and its diff shown once the results settle, without taking focus from the commit list.

- Mode toggle: a kit `segmented` control: "Since fork" (`a...b`, tooltip "Changes on b since it forked from a (a...b). Forked at 1a2b3c4." or "No common ancestor."; the fork point is no longer shown as text) and "Now" (`a..b`, tooltip "b versus a now: the latest a against the latest b (a..b)"). With no common ancestor the first is disabled and its tooltip says why.
- Commit lists: the title bar's view controls hold a kit `TextField` ("Search in changes", 320 wide shrinking to 120) that finds commits whose changes add or remove the text, and a `quiet_button` naming the current search kind, "Exact text" or "Regular expression" (a click switches); there is no search row in the view. While a query is active one list "Commits that change “text” (N)" replaces the two lists "Only in a (N)" and "Only in b (N)" (side by side, 0.5, minimums 200), and the focused list follows: a search that starts while "Only in a" or "Only in b" is focused moves focus to the results, and one that clears moves it back to "Only in a". Each has a 24-high heading (`HEADING_HEIGHT`), small 11.5 medium-weight `text_dim` text, no rule, and the kit scrollbar. A row is 22 high (`columns::ROW_HEIGHT`; hash 7 characters in the monospace face, 64 wide, `text_dim`; subject; author 140 wide in `text_dim`), selected `select`, hover `panel`. A commit with an equivalent on the other side (same change, cherry-picked) shows "=" before its hash at 0.5 opacity with a tooltip saying so. Past the list limit the heading reads "(first N shown)". An empty side says "b contains every commit of a.".
- Clicking a commit replaces the file tree with that commit's files (status rows as in the file tree, with the folder after the name) and shows the chosen file's diff; Left returns to the list.
- File tree, grouped by conflict: two kit `section_row`s, "Would conflict" with its count in the conflict colour and "Changed files", each opened and closed with its disclosure; a conflicting file is listed only under "Would conflict" (with its folder after the name), so "Changed files" counts the rest ("Every changed file would conflict." when none is left). Folders (`tree_row_tinted`, `text`) nest by path; a file row (`row_look::status_tree_row`, laid out like a leaf tree row) holds a kit `StatusCell`, "!" for a conflicting file, with no row tint. Tooltips name the status ("Modified, would conflict").
- Conflict bar: above the diff while a conflicting file is selected (and no commit is being inspected): 28 high (`CONFLICT_BAR_HEIGHT`), no fill (`canvas`), 1-point `line` under it, 12 side padding, small 11.5 text. "Would conflict (kind)" medium weight in the conflict colour (`status_cell::conflict_color()`) at 0.8 alpha, then the git message truncated in `text_dim` (full text in a tooltip). When git gave the three stages, the file diff header (below) carries a kit `segmented` control "Base → a" / "Base → b" after the title that picks which side's change the diff shows; the header has no caption then.

### File diff header (pattern, Git)

`compare/diff_header.rs` (`compare/diff_title.rs` for the title and the conflict side toggle), over a kit diff view. Height 32 (`compare::BAR_HEIGHT`), no fill of its own (`canvas`), 1-point `line` under it, 12 side padding, 8 between. The title, "old → new" for a rename, in `text_strong` medium weight, truncated, with a `text_dim` caption after it (the sides in Changes mode, "would conflict"), or for a conflicting file the "Base → a" / "Base → b" `segmented` control. Then the counts, "+N" in `success` and "−N" in `danger_text`; "Find in diff": an `icon_button` magnifier (Phosphor U+E30C, tooltip "Find in diff (Ctrl+F)") until it is clicked or Ctrl+F is pressed with focus in the pane, then a kit `TextField` (144 wide, shrinking to 72, placeholder and label "Find in diff") with its result beside it in small `text_dim` ("3 of 12", "12 found", "No matches"), shown only while the query has text; the field stays while it has text and folds back to the icon on Escape; two `icon_button`s, caret up "Previous change (Shift+F7)" and caret down "Next change (F7)", disabled when the diff has no changes; and an `icon_button` for the layout (aria label "Diff layout"), `glyph::SPLIT_HORIZONTAL` while side by side and `glyph::LIST` while unified (a click switches; the tooltip names the current layout and what a click does). While the kit diff auto-unifies a wholly added or deleted file (`DiffView::auto_unified`), the button shows `glyph::LIST`, disabled, with the tooltip "Unified: a file that is entirely new is always shown unified" (or "entirely deleted"). Last, a `quiet_button` reading "Wrap" or "No wrap" for the current state (tooltip "Long lines wrap in .md files: click to keep each line on one row" or "Long lines scroll sideways in .rs files: click to wrap them"; a file without an extension reads "files named LICENSE"); a click flips the kit diff's wrap and remembers the choice for that extension (lower-cased, or the whole file name when there is none) in `wrap.yaml` in the state directory (`src/wrap_prefs.rs`, `src/ui/wrap_pref.rs`), shared by every diff pane. An extension never set wraps when it is prose (`PROSE`: md, markdown, mdx, txt, text, rst, adoc, asciidoc, org) and does not otherwise. Editing: when the new side is the working-tree file and it is UTF-8 (a BOM kept), the kit diff is editable (the Files view, unstaged changes, and compares against the working tree; ref-to-ref diffs stay read-only), with no edit button. A staged diff is editable too while the working-tree file still equals the staged version: the edits are saved to the working-tree file and the index is left as staged, and the pane then switches to that file's "Index → working tree" diff under Changes (selected there, the list refreshed), where editing continues. When the file also has unstaged changes, its staged diff is read-only and the header shows a `quiet_button` "Edit unstaged changes" after the name (tooltip "This file also has unstaged changes, so its staged version is read-only: open the unstaged version to edit it") that opens the same "Index → working tree" diff the same way. The switch does not wait for the list: the diff opens at once, the list refreshes, and the row is selected once it appears. Any other successful save runs Refresh. A refresh that moves the shown file in or out of a group (for example discarding its unstaged changes) reloads its diff, so the staged diff becomes editable again. A file diff opened before is shown at once from memory (up to 64 MB of file contents, least recently used dropped first) while it is read again in the background; if the content changed it is redrawn, unless it has unsaved edits. A successful save empties that memory. While it has unsaved edits the title starts with "● ". Ctrl+S (Cmd+S) saves (`src/ui/compare/diff_save.rs`): the lines joined with LF whatever endings the file had (a CR LF file is rewritten to LF), its final newline and BOM kept as loaded; it refuses, with "<path> changed on disk since it was opened, so it was not saved." in a bar under the header, when the file's bytes differ from those loaded. Syntax colours of the new side are recomputed 250 ms after typing stops (`HIGHLIGHT_DELAY`). Opening another file with unsaved edits keeps the current one and shows a bar under the header, "<path> has unsaved changes.", with `primary_button` "Save", `button` "Discard" and `quiet_button` "Keep editing" (8 apart, 16 by 6 padding, a `line` rule below); reloading the same file keeps the edits. Escape in the find field clears it and returns focus to the diff. A file over 5 MB (`MAX_BYTES`) is not diffed and the pane says "This file is larger than 5 MB, so its changes are not shown."; a loading file shows the kit spinner (14, `text_dim`). Syntax colours come from the app's highlighter (`Git/src/syntax`) as `theme::syntax` roles.

### Cite popup and dialog (pattern, Git)

Lets you send lines selected in a file diff, with a comment, to a coding-agent thread. When a mouse selection in the diff is finished (`DiffView::selection_released_at`), a chip floats 6 right and 10 below the pointer: the kit `tip_surface` (the tooltip's `panel` fill, 1-point `line` border, `radius::TIP`, tip shadow, `text::SMALL`) holding "Cite" in `text_strong` medium and "Ctrl+K" in `text_dim`, filled `raised_hover` on hover; a new press in the diff, Escape or opening the dialog hides it. Cite, a middle click on the selected text (`DiffView::selection_contains`) or Ctrl+K opens the dialog; with nothing selected, Ctrl+K puts "Select lines in the diff to cite them." in the status instead. The dialog is a kit `popover_panel` (440 wide, 8 padding) with no title, subtitle or buttons (Escape or a click outside closes it), on the kit `popover_layer`: no wash over the window, the same 200 ms fade. It opens next to the selection so it never covers it, the same way whether it was opened by Cite, a middle click or Ctrl+K: anchored to the on-screen part of the selection (`DiffView::selection_bounds`), 4 below its last line (`dialog::POPOVER_GAP`) with its left edge on the selection's leftmost character, or 4 above its first line when it does not fit below and above has more room, kept 20 (`space::WINDOW_MARGIN`) from the window edges and never taller than the room on its side, the thread list shrinking first and the comment field keeping at least its 2 lines. It is aligned with the selection rather than the pointer so it lands in the same place whichever way it was opened and sits under the cited text. The diff keeps the selection filled `select` while the dialog is open, so the diff itself shows what is cited. Before it opens, the diff scrolls the selection into view (`DiffView::scroll_selection_into_view`) when part or all of it is scrolled out, so Ctrl+K anchors it the same way. Its sections are 6 apart (`space::ITEM_Y`). First the comment field on its own `canvas` block (radius 6, `radius::ROW`, a 1-point edge in `control_line`, the kit text field's resting border, in both states; while the comment has focus the block also carries the kit's inset accent glow (`elevation::focus_glow`: `accent` at 0.24, 3-point spread, inside the edge, so the block's size and the text do not move), and 7 by 5 padding inside the edge, so the text sits 8 by 6 from the block's outer edge): a bare multiline kit `TextField` (no border of its own; 2 to 6 lines, label "Comment", placeholder "What should the agent do with these lines?") that has focus as the dialog opens. Below the block, straight on the panel, the threads of every installed harness, scrolling past 240 (`dialog::LIST_MAX_HEIGHT`): grouped under each project's name (`text::SMALL` medium on a 16 line, `text_dim`, 6 above every group but the first; "project · harness" when more than one harness is installed), projects ordered by their newest thread and threads newest first; a row is at least 28 high (`space::CONTROL_HEIGHT`) with 8 padding at each side: the title in `text_strong`, then, right-aligned, "working" or "waiting for you" and the age ("7 min ago") in `text::SMALL` `text_dim`. Comment text, group names and thread titles start 8 inside the block's edge. Hovering a row fills it `raised_hover`, hides the state and age, and shows a kit `row_action` "Send" over the row's right end, which sends to that thread: Send sits, vertically centred, on a strip over the row's right end filled `raised_hover` (opaque, as the hovered row) with 8 (`space::ITEM_X`) before and after it, so Send's right edge lines up with the state and age and its 4-point focus ring (`focus::RING_OFFSET` + `focus::RING_WIDTH`) stays inside the row (the list has 1 below its last row so the ring is not clipped there), and so it never paints over the title; the strip takes no room at rest. While Send has keyboard focus (Tab from the comment reaches it) the row looks hovered: filled `raised_hover`, the strip shown, the state and age hidden (each row's Send tracks its own focus handle, so the row knows). When the list can scroll, the rows leave 14 (`scrollbar::HIT_WIDTH`) on their right, so Send and its strip stay clear of the scrollbar's hit strip. Send is disabled (the row action's disabled look, no tab stop) while the comment is empty or blank and while a send from this dialog is in flight; it updates as the comment is typed, and typing also clears a shown send error. The row that is sending says "sending…" with a disabled Send after it, in the row's flow at the same place, meanwhile. Threads are listed while the dialog opens, so the list is usually ready; until then each harness shows a kit skeleton of the same shape and height as a loaded group (a 88-wide bar on the 16-point group header line and 3 skeleton rows, aria label "Looking for threads"), so the panel does not change size when the threads arrive; the harness's error in `danger_text`, or "No open threads.". An empty comment is not sent; a refused send keeps the dialog with the reason; a sent one closes it, clears the selection and the status says "Sent to “title” in T3 Code.". Thread lists and send results apply only to the dialog that started them; one that arrives after that dialog was closed, or closed and opened again, is dropped, so a reopened dialog keeps its own comment and list. The message is the path and lines, a fenced block with the selection between ⟦ and ⟧ inside the same 64 characters of context, and the comment. Projects come from the open repository and the recent ones, each matched to its T3 Code project, because the `t3` command lists one project's threads at a time. Code: `Git/src/ui/ask_agent*.rs`, `Git/src/ui/compare/diff_snippet.rs`; harnesses in `Git/src/harness/`.

### Image preview (pattern, Git)

`compare/diff_load.rs` (format by extension), `compare/diff_body.rs` (drawing), in every file diff pane (log details, Changes, Compare). A file named `.png`, `.jpg`/`.jpeg`, `.webp`, `.gif`, `.svg`, `.bmp`, `.tif`/`.tiff`, `.ico` or `.pbm`/`.pgm`/`.ppm`/`.pnm` is shown as images instead of the "Binary file" note (unless both sides are text, such as a Git LFS pointer, which keeps the text diff), through gpui's `img` with `ObjectFit::ScaleDown` (shown at its own size unless it does not fit, then scaled down): two columns 12 apart with 12 padding, each a small `text_dim` caption over the image centred in the rest of the column. The captions are "Before · 12.3 KB" and "After · 13.0 KB"; a new file shows only "Added · …", a deleted one only "Deleted · …" (sizes in B, KB or MB, one decimal). An image that cannot be decoded shows "This image could not be shown." in `text_dim`. The 5 MB limit applies as for text. While an image shows, the header keeps only the title; counts, find, change navigation and the diff mode button are hidden. An SVG is also diffed as text: its header ends with a `quiet_button` naming the current view, "Rendered" (tooltip "Show the SVG source as a text diff") or "Text" (tooltip "Show the rendered image"); a click switches, and every newly selected SVG starts rendered.

### Layout inspector (kit: `inspect` registry, `inspect::overlay`, `DevView`)

A development overlay, drawn above everything. It is not the app's right-hand inspector panel. F12 cycles off, structure, issues. The registry: `InspectExt::inspect_as("name")` (or `inspect::named`) wraps an element and records its bounds, clip, depth and parent during prepaint; `inspect::mark(window, cx, "name", bounds)` records a region painted by hand; `inspect::entries(cx)` returns the frame's list. The overlay (`inspect::overlay(mode, cx)`, code in `ui-kit-gpui/src/inspect/overlay*`) draws the views from that list. The view is a `DevView` (`Off`, `Structure`, `Issues`; `next()` cycles them in that order); `DevView::from_env()` reads the starting view from `UI_KIT_INSPECT` (`DevView::VARIABLE`: `structure` or `issues`, anything else is off). An app keeps one `DevView`, calls `inspect::begin_frame(view != DevView::Off, cx)` at the start of its root's render, adds `inspect::overlay(view, cx)` as the root's last child, and binds F12 to `next()`. Disk Cleanup and the showcase do; Task Manager and Git register boxes but do not show the overlay yet.

| View | Shows |
|---|---|
| Structure | A 1-point outline around every container, coloured by nesting depth, and a fainter one around every leaf. Painted regions registered with `inspect::mark` are outlined in white. Hovering a box fills it, names it with its size, and draws the gap in points to the nearest sibling or the parent edge on each side. |
| Issues | Magenta (`#FF2BD6`): two siblings that partly cover each other, with the shared area filled and its size labelled. Cyan (`#35D0FF`): a box cut off by its clip rectangle, with the hidden amount labelled on each cut side. |

Rules it applies: a sibling lying entirely inside another is layering and is not reported; overlaps smaller than 1 point are ignored; a cut-off box is reported once, at its outermost level, so a scrolled list is one finding and its rows are none. A scroll area therefore always appears as cut off while it has more content than room; that is information, not a defect.

Limit: it sees only what is registered: only elements wrapped with `inspect_as` and regions passed to `inspect::mark` appear. Disk Cleanup marks each row's name and size.

A status chip at the bottom centre names the view and the counts. The same findings and the full tree of boxes are written as text when `UI_KIT_INSPECT_REPORT` names a file.

## 7. Motion

Easing is cubic-out everywhere.

| What | Trigger | Motion | Duration |
|---|---|---|---|
| Column appears | A folder is selected | Slides out from under its parent while fading in | 200 ms |
| Column content changes | Selection moves to another folder | Content fades from 40% to 100%; bars grow from zero | 200 ms |
| Column closes | Selection moves to a file, or back | Retracts and fades | 130 ms |
| Row highlight | Selection moves within a column | Glides to the new row | 80 ms |
| Row highlight (kit table, filter list) | The focused row moves, by key or click | The `select` fill glides from the old row to the new one (`selection::Glide`); the first focus appears in place | 80 ms (`selection::GLIDE`) |
| Mark / unmark | Space or the button | Bar blends accent to danger; item fades into the marked list | 180 ms |
| Inspector meter | Selection changes | Glides to the new value | 200 ms |
| Delete progress | An item is deleted | Bar fill and byte count glide to the new value | 400 ms |
| Delete progress ends | Deletion finished and the bar settled | Progress fades out, then the last action and freed space fade in | 120 ms + 120 ms |
| Screen change | Start, scanning, results | New screen fades in | 240 ms |
| Recording starts (Audio Recorder) | Record | Lanes and track panel fade out, then the recording view and the microphone list fade in, the recording view rising 8 points | 120 ms + 200 ms |
| Recording ends (Audio Recorder) | Stop, once the file is written | Lanes and track panel fade in | 240 ms |
| New take (Audio Recorder) | Recording ends | The take's wave blends from `danger` to `accent`, after the lanes have faded in | 400 ms |
| Launcher shown (Start) | The popup is shown | Search bar, list and footer fade in while rising 6 points | 200 ms |
| Launcher highlight (Start) | Selection moves by one row | The `select` bar glides to the new row | 80 ms |
| Status result (Start, Git) | A status line's command (Start) or an operation (Git) finishes | Its result or error fades in where the spinner was | 200 ms |
| Content swap (Git) | Branches / Changes, Log / Compare, another compared pair or branch scope | The new pane fades from 40% to 100% (gpui `with_animation`, kit `motion::ease`; skipped when the app asks for reduced motion) | 200 ms |
| Stage / unstage (Git) | A file moves to another group of the Changes list | The row fades in from 0 in its new group | 180 ms |
| Skeleton pulse (kit) | A list is loading | Its placeholder bars breathe between 40% and 100% opacity (`skeleton::pulse`, cosine), until the content replaces them | 1.6 s per cycle (`skeleton::PULSE`) |
| Dialog | Open, close | Modal fades in (`dialog::FADE`) | 200 ms |
| Menu opens | A context or button menu opens | The top panel fades in (`menu::FADE`); a submenu appears at once, and keys and clicks act during the fade | 120 ms |
| Scrollbar hides | 1 s (`scrollbar::HOLD`) after the last reveal; hovering the strip or dragging the thumb holds it; leaving the scroll area does nothing by itself | Thumb (and track, if expanded) fades out; appearing, widening and narrowing are instant | 150 ms (`scrollbar::FADE`) |
| Button result (kit `dither_wave::Wave`, `Shape::CONTROL`) | The work a button started finishes | A dither wave leaves the centre and fades where it has passed | 1.5 s |
| Card content changes (kit `Wave`, `Shape::CARD`) | A card swaps its content | A dither wave rises from near the bottom edge over the swap | 3.4 s |
| Click ripple (kit `dither_wave::Ripple`) | A click on a button or row with an instant action | A sparse ring leaves the clicked point | 0.55 s |
| Content resolves (kit `dither_reveal::cover`) | Loaded content replaces its skeleton; a notice appears or leaves | The content appears along a diagonal dither front, or leaves the same way | 0.9 s (`dither_reveal::RESOLVE_TIME`) |
| Toggle (kit `dither_controls::toggle`) | The toggle changes | The knob glides; a dither front sweeps the track into its new fill | 0.4 s knob, 0.55 s fill |
| Segment wake (kit `dither_controls::wake`) | A gliding highlight moves to another segment | A sparse wake behind it fades | 0.7 s (`dither_controls::WAKE_TIME`) |

A history graph has no motion: a new sample is data, so the graph steps left by one sample without a tween.

Rules: nothing loops except an indicator of work in progress (the kit spinner, the skeleton pulse, `dither_meter::busy` and `busy_bar`, the working button and the dither skeleton), and only while the work it stands for is running; hover is instant, and the pointer light shivers only while the pointer is over its surface; an animation never delays input (keys are handled on the frame they arrive, and no dither layer takes a click).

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

Mouse: click selects; double-click makes a folder the first column or opens a file; right-click opens the same actions as a menu; path segments navigate; clicking a column header moves that column to its next sort order. A middle click in the columns starts autoscroll (`src/autoscroll.rs`): a 22 round mark (`panel` fill, 1-point `line_strong` edge, a 4 `text_dim` dot) stays where the press landed, and the further the pointer is from it past an 8 dead zone, the faster the strip scrolls sideways and the column under the mark scrolls up or down (10 per second for each 1 of distance). Releasing after moving ends it; a middle click without moving keeps it going until the next mouse press, which is not passed on, or any key.

Start (key context `StartLauncher`, `src/keys.rs`; typing goes to the search field, which keeps focus):

| Key | Action |
|---|---|
| Alt+Space, or Ctrl+Space or the Windows key alone when chosen in Settings | Global hotkey (`src/hotkey.rs`, `src/winkey.rs`): show the launcher from anywhere |
| Up / Down | Previous / next result, wrapping at the ends |
| PageUp / PageDown | First / last result |
| Enter | Run the selected result |
| Escape | Hide the launcher (a dialog open over it takes Escape first) |

Mouse: click a row runs it; right-click a user-made command opens "Edit..." / "Delete"; a click on the backdrop cancels the command dialog. Home and End are not bound by Start; they move the caret in the search field.

Git (key context `NoBSGit`, `Git/src/ui/keys.rs`; Ctrl means Cmd on macOS: chords are bound as `cmd-` on macOS and `ctrl-` elsewhere through `chord!`, never gpui's `secondary-`, which panics at the pinned rev; the root also carries the kit's `TAB_ORDER_CONTEXT` and `selection::KEY_CONTEXT` (`Git/src/ui/root.rs`); the filter fields keep their own keys while focused):

| Key | Action |
|---|---|
| Up / Down | Previous / next row in the focused pane: branch, commit, changed file, a Changes list row, or in the Compare view the file tree or commit list |
| Home / End | First / last row |
| PageUp / PageDown | One page up / down (the Changes list included) |
| Right | Branch tree and file tree: open a folder or section, else move to its first child (also on an open branch folder); commit list: show that commit's files |
| Left | Close a folder or section, else move to its parent; in a commit's files, back to the commit list |
| Enter | Branch tree: show that branch's history; file tree: open or close a folder, or show a file's diff; log: move focus to the changed files; commit list: show its files; empty start screen: open the folder picker |
| Shift+Up / Shift+Down, Ctrl+Space | Branch tree with focus: extend the selection / toggle the focused branch (Ctrl+Space is Ctrl on macOS too); from a folder, section or "All branches" row, select the nearest branch in the arrow's direction |
| Delete, Cmd+Backspace (macOS only) | Changes list: discard the selected file (asks first) |
| Shift+F10, Menu | Open the context menu of the focused branch (Branches mode), or of the selected log row when the log has focus (Branches or Repositories mode) |
| Ctrl+F | Focus and select the filter of the branch tree or the log; in the Compare view with two branches chosen and focus in its lists, "Search in changes"; in the Compare view with no pair, the branch filter; nothing in Changes mode, in Repositories with no repository, and in Repositories while the repository list has focus or the Compare view has no pair. With focus in a file diff pane: open and focus its "Find in diff" field |
| Ctrl+Enter | Commit the staged changes (Changes mode, from anywhere in the pane) |
| Ctrl+1 / Ctrl+2 / Ctrl+3 | Left panel: Branches / Changes / Files; at the folder level, enter the focused repository on that tab |
| Alt+Up | Back from a repository to the folder level (in a workspace) |
| Ctrl+L / Ctrl+D | Log view / Compare view |
| Ctrl+B | Open the branch picker |
| Ctrl+O | Open the repository switcher |
| F7 / Shift+F7 | Next / previous change in the diff that is shown |
| Ctrl+K | Cite the lines selected in the diff that is shown: open the Cite dialog |
| Escape | Clear the branch filter when it has text and the tree has focus; else leave the Compare view for the log; else clear the log filter; else reduce a multiple branch selection to the focused branch |
| Down | In a filter field: move focus to its list |
| Tab / Shift+Tab | Next / previous control or field in layout order (kit `tab_order` on the root). The row panes (branches, log, changed files, Compare) share one Tab stop, the window root, and F6 moves between them; in Changes mode the root is not a stop, and the left panel walks Message, Description, Commit, then the Changes list |
| F6 / Shift+F6 | Next / previous pane among those shown, wrapping. Log view: branches, log, changed files. Compare view: branches, "Only in a", "Only in b", file tree; while a search is active, branches, the search results, file tree; with no pair chosen, the branches only. Changes mode: the Changes list only. Repositories with no repository open: the repository list only |
| F5 | Reload branches and history, anywhere in the window |

Ctrl+1 / Ctrl+2 / Ctrl+3, Alt+Up, Ctrl+L / Ctrl+D, Ctrl+F, F6 / Shift+F6, F7 / Shift+F7 and Ctrl+K do nothing while a dialog, a menu, the branch picker or the repository switcher is open. Ctrl+B and Ctrl+O toggle their own popup: pressed while it is open they close it; they do nothing while a dialog, a menu or the other popup is open, so the two popups never stack.

Mouse: a click selects and focuses the pane (a click in the Compare view makes it the key pane); Ctrl-click and Shift-click on branches build a selection (two branches show the "Compare" button); right-click on a branch or a log row opens its menu; a click on a folder's triangle opens or closes it, and so does a double-click on its row; the wheel scrolls the list under the pointer.

Diff view (kit; the app steps it with `next_change`, `prev_change`, `next_match` and `prev_match`; its own keys, bound under `KitDiffView` while it has focus, are only for its text selection: Ctrl+C copies the selection, Ctrl+A selects all of the side last pressed in, Escape clears the selection, Cmd for Ctrl on macOS; Ctrl+C and Escape pass on to the app when nothing is selected): drag over code text selects it (double-click a word, triple-click a line, Shift+click extends; a drag past the top or bottom scrolls); the wheel scrolls vertically; Shift+wheel, or a horizontal wheel, scrolls sideways (the text only, the gutters stay); the scrollbars drag as everywhere; clicking a "Show N unchanged lines" row expands that fold; clicking the overview strip jumps to that place. Split pane (kit): dragging the divider (a 9-point zone around the 1-point rule) resizes the panes up to their minimums; double-clicking it restores the default size.

Kit controls, in every app built on the kit:

| Key | Where | Action |
|---|---|---|
| Tab / Shift+Tab | A focused kit control or field, a kit dialog, or an app root that opts in with `tab_order` | Next / previous Tab stop; inside a kit dialog the cycle stays in the dialog |
| Space / Enter | A focused button, rail item or segment of a segmented control | Press it (a segment calls `on_select` with its index) |
| Ctrl+C / Ctrl+A (Cmd on macOS) | A tooltip after a press in it (`KitTip`) | Copy the selected tooltip text / select all of it |
| Ctrl+C / Ctrl+A / Escape (Cmd on macOS) | A focused diff view (`KitDiffView`) | Copy the selected code text / select all of the side last pressed in / clear the selection |
| Space | A focused checkbox or radio | Toggle the checkbox, select the radio |
| Up / Left, Down / Right | A focused radio | Move to the previous / next radio of its group and select it |
| Up / Down | A focused rail item | Move focus to the previous / next item |
| Enter | A focused multi-line text field | Insert a line break (a single-line field reports Enter to its owner) |
| Up / Down, Shift+Up / Shift+Down | A focused multi-line text field | Move the caret to the previous / next visual row; with Shift, extend the selection |
| Home / End | A focused multi-line text field | Start / end of the caret's line |
| Enter | A focused number field at rest | Start editing |
| A digit, `-` or `.` | A focused number field at rest | Start editing with that character in place of the value |
| Enter | Anywhere in a kit dialog with a default button | Accept, unless the focused control uses Enter itself |
| Escape | Anywhere in a kit dialog | Cancel |

The focus ring appears only around the control that holds focus, and only while the last input was the keyboard; it takes no clicks and is drawn outside the control without being clipped by it. A click on a kit control presses it (the pressed fill shows) and acts, but does not leave focus on it: the press first focuses the control, then focus moves on to the focus home, which is the dialog, or the app's root when the app marks it as the focus home. Moving there blurs a focused text or number field, and a number field being edited commits as soon as the press lands outside it. Where no focus home handles the click, focus goes back to whatever held it before; a click inside a focused container that holds the control returns focus to that container. A disabled control takes neither focus nor a press.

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
- Controls carry a role and a label in the code: column headers and rows (section 6, "Column and row"), buttons, the window buttons, drive cards, path segments, menus, the marked list, dialogs, their checkboxes and their paths, the kit scrollbar (role scroll bar with its offset as value) (`role`, `aria_label`, `aria_selected`, `aria_toggled`, `aria_expanded` in `src/`; the `labelled` helper in `ui-kit-gpui`). gpui at the pinned rev has an AccessKit integration (`crates/gpui/src/window/a11y.rs`, adapters for Windows, macOS and Linux) that turns such annotations into a tree for the operating system.

Not verified or not met, known:

- Nothing in this repository exercises the accessibility tree. The e2e tests (`src/e2e.rs`) locate controls with `debug_selector`, not through roles and labels, and have no AccessKit tree to query. Whether a screen reader reads the annotations correctly has not been tested.
- Rows never take keyboard focus (the key context holds it), so a screen reader is not told when the cursor moves, and a row does not announce its size or whether it is a folder.
- Tab order and the focus ring are met for kit controls inside kit dialogs. App main windows own their keys: a kit control there is a Tab stop and shows the ring, but Tab only moves between stops where the app opts in (`tab_order` is available for its root). Git opts in: its root uses `tab_order`, so Tab moves through its controls and fields, and its row panes share one Tab stop (rows move with the arrow keys, panes with F6).
- Motion ignores the operating system's reduce-motion setting.
- The dither toggle (`dither_controls::toggle`) is mouse only: it is not a Tab stop, shows no focus ring and carries no role or label yet. The other dither effects are decoration over controls that keep their own keys and roles; the working button's state is told by its label, not by the effect alone.
- A disabled primary or destructive button's label (`text_dim`) on its `raised` fill measures 4.91 / 5.01 (over `panel` / `canvas`) in dark and 3.63 / 3.68 in light; WCAG exempts disabled controls and the kit holds 3:1.

Contrast tests: `tests/syntax_contrast.rs` (code colours) and `tests/control_contrast.rs` (every button state in both modes).
- Rows are 22 points high, below the 44-point touch guideline; the design assumes mouse and keyboard.

## 11. Using it in another project

There is one kit, `ui-kit-gpui` (gpui), in the Core repository (`D:\m\TheApp\Core`), used by Disk Cleanup, Audio Recorder, Task Manager, Start and Git; it is the member of Core's workspace, and every app depends on it by git tag on `NoBS-OS/core` with the same gpui and gpui_platform rev. This settles the former open question "one kit or two": Audio Recorder was ported from the egui kit to gpui on 2026-11-13 and the egui kit was retired, so the shared values (sections 3 to 5) live in this one crate and cannot drift between kits.

What is in the kit:

- `theme`: `Palette` (the twenty-two roles of section 3, `PartialEq`), `Theme { dark, light, body_preference }` and `Theme::dark_only(palette, body_preference)`, `Mode` (`Mode::dark(palette)` / `Mode::light(palette)`: a palette with that mode's `Fills`, `SeriesColors` and `kind`), `Fills` (`DARK`, `LIGHT`), `SeriesColors` (`DARK`, `LIGHT`, `color(i)`, `other`), `ModeKind` (`Dark`, `Light`), `Appearance` (`System`, `Light`, `Dark`), `install(cx, theme)`, `set_appearance(appearance, cx)` (refreshes every window when the mode changes), `follow_system(window, cx)` (a subscription that tracks the OS setting while the appearance is `System`), `appearance()` (`Dark` until `set_appearance` is called, although `Appearance::default()` is `System`), `mode()` (the active `Mode`'s `kind`, so `Dark` for both modes of `dark_only`), `palette()`, `fills()`, `series()` (all of the active mode), `hex`; the scales `text::*` (sizes and the `LINE_BODY` / `LINE_SMALL` line heights), `space::*`, `radius::*`, `stroke::*`, `layout::UNIT_SLOT`, `REGULAR` / `STRONG` weights, `DISABLED_ALPHA`; `fonts(cx)` (the chosen body family and the Phosphor family), `tint`, `lerp`, `split_size`, `size_color`, and the measured body font metrics (`body_metrics`, `baseline_from_top`).
- `suite`: the suite palette pair every NoBS app installs (section 3), `DARK` and `LIGHT` (`Palette`s), `BODY_PREFERENCE` (`.SystemUIFont` on macOS; Bahnschrift, then Segoe UI elsewhere) `THEME` (the `Theme` built from them) and `with_accent(dark, light)` (that theme with `accent` alone replaced, for an app with its own accent hue).
- `widgets`: `meter`, `ruled_meter` (`RULE_HEIGHT`, `RULE_GAP`), `keycap` and `keycaps` (`KEYCAP_PAD_X`, `KEYCAP_GAP`), `ValueUnit`, `UNIT_GAP`, `big_value`, `big_value_gap`, `primary_button`, `button`, `row_action` (`ROW_ACTION_HEIGHT`), `shortcut_button`, `quiet_button`, `quiet_glyph_button`, `icon_button`, `divider`, `tip` (tooltip view `Tip`, selectable read-only text; attach it with `.hoverable_tooltip` on controls and chrome, with `.tooltip` on rows and cells of dense lists), `TIP_MAX_WIDTH`, `tip_surface` (the tooltip look), `segmented` and `Segment` (the segmented control), `labelled` / `labelled_as` (role and label), `key_legend`, `METER_MIN_FILL`, `TIP_PAD_Y`, `LEGEND_ROW_GAP`, `LEGEND_COLUMN_GAP`, `pressed_fill` (the fill a pressed button takes from its resting fill and text colour).
- `glyph`: the Phosphor codepoints in use, as `char`s for `icon_button`, `quiet_glyph_button` and `icons::glyph` (`SHIELD` U+E40A and `CHART_LINE` U+E154 added for Task Manager, `CLOUD_ARROW_DOWN` U+E1AC for Git's Fetch).
- `graph`: the history graph, `history_graph`, `mini_graph`, `HistoryGraph`, `Series`, `Scale`, `nice_top`, and its metrics.
- `stacked`: the stacked-area graph, `stacked_graph`, `StackedGraph`, `Band`, `StackedProbe`.
- `categorical`: DEPRECATED aliases of the dark series colours (`series`, `SERIES`, `OTHER`); read `theme::series()`.
- `appearance_store`: the suite-wide Light / Dark / System choice, one word (`system`, `light`, `dark`) in `%APPDATA%\NoBS\appearance.txt` on Windows, `~/Library/Application Support/NoBS/appearance.txt` on macOS, or `$XDG_CONFIG_HOME/NoBS/appearance.txt` (`~/.config/NoBS/appearance.txt`) on other Unix (`default_path`): `load` (a missing file is `System`, an unreadable one an error), `save` (written through a temporary file unique to the process and the call, renamed into place and removed on failure), `parse`, `word`, `apply` (sets the appearance; when that switches the active palette set, every window repaints and its frame is re-synced), `apply_saved` (load and apply; an unreadable file keeps the current appearance), `watch` (a task that checks the file about once a second and applies a change; a tick whose read fails is skipped and retried; the caller keeps or detaches the task), `follow_saved` (the startup call every app makes: in capture mode applies the forced mode and leaves the file alone, otherwise `apply_saved` and a `watch` detached for the app's lifetime; with no `default_path` it leaves the appearance Dark), `capture_override` (the mode `NOBS_APPEARANCE` forces, if any, so an app knows not to save a choice), `parse_override`.
- `frame`: keeps the Windows window frame (border, caption colour) in the chosen mode; `follow(window, cx)` replaces `theme::follow_system` for a window, `apply`, `sync_all`. It works around gpui setting the frame from the system setting (`workarounds.md`); on other systems it does nothing.
- `path_fit`: `path_text` and `fit`, which shorten a path to a width by measuring text.
- `text_field_word`: the word boundaries the text field uses (`word_at`, `next_word_start`, `previous_word_start`).
- `icons`: `glyph` (Phosphor, centred on its box), painted `folder`, `file`, `check_badge`, `chevron`, `chevron_down`, `check`, `enter_arrow`, and `paint_tick` (the tick the check badge and checkbox share).
- `text_field`: `TextField` (an entity; `TextFieldEvent` Changed, Submit, Cancel) and its key bindings; `TextField::multiline(min_lines, max_lines)` makes it multi-line (`text_field_multiline`, which also holds its actions and key context, and `text_field_area`, its text element and `TextScroll` scroll source).
- `number_field`: `NumberField` (an entity; `NumberFieldEvent` Changed, EditStarted, EditEnded).
- `menu`: `ContextMenu` (an entity that emits gpui's `DismissEvent`) built from `MenuItem`s (with the optional check mark `MenuItem::checked`), and its key binding.
- `selection`: the table multi-selection, `Selection<K>`, `Gesture`, `RowMark`, its actions and key bindings.
- `table`: the tree table, `header_row` / `header_row_with_totals`, `header_cell` / `HeaderCell`, `tree_row` / `tree_row_tinted` / `tree_row_marked` / `TreeRow`, `RowMark`, `Cell`, `Disclosure`, `section_row` / `section_row_marked` / `SectionRow`, `note_row`, `row_shell` / `RowShell`, `text_cell` with `CellWidth` and `CellAlign`, `table_frame`, `TypeAhead` (type-to-find over rows), the column resize API (`resize_grip`, `ColumnResize`, `ResizeStart`, `dragged_width`, `min_width`, `fit_width`), and its metrics (`SECTION_ROW_HEIGHT`, `SECTION_COUNT_GAP` and `RESIZE_ZONE` included).
- `rail`: the navigation rail, `rail`, `rail_item`, and its metrics.
- `focus`: keyboard focus for kit controls; `focus_home` marks the app's root as where a click on a kit control sends focus (without it, focus stays where it was), `app_owned` hands a control's focus to a handle the app owns when the app runs that control's keys itself, `tab_order` lets Tab move between stops in an app root, `radio_group` and `on_select` for radios, `ring` for the keyboard focus outline.
- `dialog_focus`: `DialogFocus` (section 6, "Dialog focus").
- `syntax`: `SyntaxRole` (`ALL`, `name`, `min_contrast`), `SyntaxColors` (`DARK`, `LIGHT`, `color`) and `syntax(role)`, the code colours of section 3; each mode carries its set as `Mode.syntax` and `theme::syntax_colors()` returns the active one.
- `commit_graph`: `CommitGraph<K>` (lane layout from ids and parents, `with_lane_cap`, `MAX_LANES`), `GraphRow`, `Segment`, `Span`, `commit_graph_row` / `CommitGraphRow` and `lane_color` (section 6, "Commit graph").
- `diff_view`: `DiffView` (an entity), `PreparedDiff` and `prepare` (for building the diff off the UI thread), `DiffMode`, `Side`, `StyleSpan`, `DiffFills`, `DIFF_ROW_HEIGHT`, `OVERVIEW_WIDTH`, `MONO_PREFERENCE`, and the text selection (`DiffSelection`, `TextPoint`, `Column`, `DIFF_CONTEXT`; `DiffView` is `Focusable`) (section 6, "Diff view"). Depends on the `similar` crate (version 2) for the line and word diffs.
- `split`: `split`, `SplitState` (`resolved_first`, `min_extent`, `set_min_second` among its methods), `SplitSize` (section 6, "Split pane").
- `filter_list`: `FilterList` (an entity: a text field over a keyboard-driven list; `FilterListEvent` Chosen, Action, Dismissed), `FilterItem`, `FooterAction`, `bind_keys`. Selection survives `set_items` by the item's search text or label.
- `status_cell`: the file status letter and cell (`FileStatus`, `StatusCell`, `status_letter`, `conflict_color`).
- `selection_glide`: the highlight that glides between rows (`Glide`, `Highlight`, `row_fill`, `row_fill_mark`, `row_fill_strength`, `BLURRED_SELECT`), re-exported from `selection`.
- `bind_keys(cx)`: binds the text field, menu, table selection, kit control, dialog, tooltip (`KitTip`) and diff view selection (`KitDiffView`) keys under their own key contexts; call it once at startup. The text field uses cmd on macOS and ctrl elsewhere (word movement uses alt on macOS), because gpui's `secondary-` modifier panics in `KeyBinding::new` at the pinned rev. It opens its context menu at the caret from the menu key or shift-f10.
- `motion`: `ease`, `Timing`, `Presence`, `sync`, `Tween`.
- `spinner`: `spinner(now, size, color)`, the running-work indicator.
- `dither`: the ordered-dither drawing the effects below share, `Surface`, `halftone` with `Dot`, `paint`, `Cell`, `on`, `threshold`, `ramp` (section 6, "Dither motion"). The kit depends on the `image` crate (0.25) for it.
- `dither_wave`: `Wave` with `Shape` (`CARD`, `CONTROL`) and `Profile`, `Ripple`, `Spectrum` (`tone`, `ink`, `rainbow`), `shiver`.
- `dither_meter`: `progress`, `busy`, `busy_bar`, `working_layer`.
- `dither_reveal`: `skeleton` with `Bar`, `cover`.
- `dither_controls`: `toggle` with `Switch`, `wake`, `pointer_light`.
- `skeleton`: `bar(width)`, `row(i)` and `pulse(now)`, placeholders for a list that is loading (`PULSE`, `BAR_HEIGHT`).
- `inspect`: the layout registry (`InspectExt::inspect_as`, `named`, `mark`, `entries`, `begin_frame`, `REPORT_VARIABLE`) and the layout inspector overlay (`overlay(mode, cx)`, `DevView` with `VARIABLE`, `from_env`, `next`).
- `chrome`: `title_bar`, `title_content`, `top_row`, `content_top`, `title_slots`, `sidebar_cell`, `status_bar` (`STATUS_PAD_Y`, `STATUS_GAP`), `drag_region`, `window_controls`, `app_mark`, `breadcrumb` (`BREADCRUMB_SEPARATOR`), `leading_inset`, `leading_inset_from`, `TitleBarState`, `window_edges` and the title bar metrics (`WINDOW_BUTTON_WIDTH` included).
- `columns`: `header`, `row` / `Row`, `empty_note`, column metrics (`BAR_EDGE`, `BAR_EDGE_FOCUSED` included), and the DEPRECATED dark share-bar strengths `BAR_REST`, `BAR_FOCUSED`, `BAR_MARKED`.

Removed with the light mode, now fields of `Fills`: `graph::GRAPH_FILL_ALPHA`, `scrollbar::TRACK_ALPHA`, `chrome::WINDOW_OUTLINE`, `dialog::BACKDROP` and the `stacked_paint::STACKED_*` alphas (`STACKED_OUTLINE` stays).
- `scrollbar`: the overlay scrollbar, `scrollbar` / `Scrollbar` (`.horizontal()`, `.end_cut(points)`), `scroll_area`, `scroll_area_xy`, the `ScrollSource` trait (implemented for `ListState` and `ScrollHandle`), `quietly` for scrolling the app does on its own (it suppresses the offset-change reveal for that source), and its metrics and timing constants.
- `dialog`: `panel`, `popover_panel`, `confirm_panel`, `subtitle`, `body`, `item_list`, `item_list_rows`, `item_list_rows_scrolled`, `warning`, `path_text`, `checkbox`, `checkbox_enabled`, `radio`, `radio_enabled`, `radio_group`, `on_select`, `actions`, `backdrop`, `popover_layer` (with `POPOVER_GAP`), `fade_in`.
- `tools/shot.ts`: the capture tool (step 5 below).
- `docs/`: this baseline, its images, and `testing.md` on end-to-end tests.

What is not: the column strip and its menu, the inspector panel, the dialog focus order and the drive card. They are patterns in section 6, implemented in `src/`.

Showcase: `cargo run -p ui-kit-gpui --example showcase [page]` from the Core root opens a window that presents the tokens, every kit component in its states, disabled ones included, and the column, dialog and title bar parts, with the suite palette (`suite::THEME`, installed from `examples/showcase/app_theme.rs`), on 27 pages, among them `dither` (the dither motion effects beside the meter and spinner), `filter` (the filter list and status cell), `syntax` (the code colours and their contrast over the diff fills, both modes), `commit` (the commit graph on a realistic and a large generated history), `diff` and `split`. The Colour page shows the dark and light palettes side by side, every role on its own mode's canvas, and both fill-strength sets read from `Fills::DARK` and `Fills::LIGHT`; the Contrast page computes each pair for both modes. The window uses the seamless title bar (`SHOWCASE_TITLE=classic` shows the classic `title_bar` instead) and follows the system appearance through `frame::follow`. L cycles System, Light and Dark (not on the Fields page or while a menu is open), and the Appearance radios at the foot of the sidebar do the same through `appearance_store::apply`; the showcase never writes the suite's appearance file. `SHOWCASE_MODE=light` or `dark` starts it in that mode for captures; anything else means System. `page` is the first word of a page name (`colour`, `contrast`, `buttons`, `menu`, `tree`, `column`, ...). Every page except Colour and Contrast fits the default window, so it can be captured with `tools/shot.ts` without scrolling; those two scroll since they list both modes. The window root is the focus home and opts into `tab_order`, so Tab walks the focus ring over any page; the modal confirmation uses `DialogFocus`. On the Menu page M opens the context menu from the keyboard (then Down, Right, End and so on drive it), and on the Scrollbar page Down scrolls the list so the bar shows, stopping at the end. F12 cycles the layout inspector overlay (off, structure, issues) on any page, and `UI_KIT_INSPECT` starts it in a view. Code: `ui-kit-gpui/examples/showcase/`.

Adoption:

1. Depend on the kit and on the same gpui rev as the kit's `Cargo.toml`. The app depends on the kit (and on `build-icon` for its exe icon) by git tag on `NoBS-OS/core` and sits next to a Core checkout: the shared dev tooling (`bun tools/dev.ts`, `bun tools/build-check.ts`) is imported from `../Core/tools/`, and its dev commands can build against that checkout instead of the tag while a kit change is being tried (`localKitArgs` in `tools/app-config.ts`). Each app points the tooling at itself from its own `tools/cargo-args.ts` and `tools/dev.ts`; Audio Recorder has no `tools/build-check.ts` yet. An app with its own `[workspace]` (or none) stays its own workspace root, since Core's workspace is not its parent.

   Core is fetched over SSH: both crates use the URL `ssh://git@github.com/NoBS-OS/core.git` (Cargo rejects the scp form `git@github.com:...`), on the same tag, and the app's `.cargo/config.toml` sets `net.git-fetch-with-cli = true` so Cargo fetches with the system `git` and its SSH keys. `localKitArgs` patches that same URL, so an app that spells it differently is not patched.

   ```toml
   [dependencies]
   ui-kit-gpui = { git = "ssh://git@github.com/NoBS-OS/core.git", tag = "v0.5.0" }
   gpui = { git = "https://github.com/zed-industries/zed", rev = "498af674abe1f054869a4d77b5a96ed8a3f12008" }
   gpui_platform = { git = "https://github.com/zed-industries/zed", rev = "498af674abe1f054869a4d77b5a96ed8a3f12008", features = ["font-kit"] }

   [build-dependencies]
   build-icon = { git = "ssh://git@github.com/NoBS-OS/core.git", tag = "v0.5.0" }
   ```

   ```toml
   # .cargo/config.toml
   [net]
   git-fetch-with-cli = true
   ```

2. Install the suite theme once, before the first window opens: `theme::install(cx, suite::THEME)`, or `suite::with_accent(dark, light)` for an app with its own accent hue (section 3; an app does not define any other colour). The modes are stored in a process-wide `OnceLock`, so the first `install` wins: a second call with the same theme is harmless, and a second call with a different one hits a `debug_assert!` in debug builds (it is ignored in release). Tests that open several windows may call `install` again; they must pass the same theme. Until then the appearance is Dark, so an app that skips the next step stays dark rather than following the system. Then call `appearance_store::follow_saved` to apply the suite-wide appearance and keep following it (or the capture mode, section 3), and let every window follow it with `frame::follow`. An app that saves the user's choice checks `appearance_store::capture_override()` first and does not save while it is `Some`.

   ```rust
   use ui_kit_gpui::{appearance_store, frame, suite, theme};

   theme::install(cx, suite::THEME);
   appearance_store::follow_saved(cx);
   // per window, keeping the Subscription in the root view:
   let follow = frame::follow(window, cx);
   ```

3. Build screens from `ui_kit_gpui::widgets`, `icons` and the scales, and time transitions with `ui_kit_gpui::motion` (`ease`, `Presence`, `sync`; `Tween` with `new(value, duration)`, `set(to, now)`, `value(now)`, `moving(now)`, `settles_at()`, `target()`). Give every control that a user acts on a role and label with `labelled` / `labelled_as`.

4. Wrap the elements worth inspecting with `.inspect_as("name")` (call it last, after styling and listeners), call `inspect::mark(window, cx, "name", bounds)` for regions painted inside a `canvas`, and call `inspect::begin_frame(enabled, cx)` once per frame from the root view. To show the overlay, keep a `DevView`, pass `view != DevView::Off` as `enabled`, add `inspect::overlay(view, cx)` as the root's last child and bind F12 to `next()` (section 6, "Layout inspector").

5. Check your work with the capture tool (below) and cover behaviour with end-to-end tests; Disk Cleanup's `src/e2e.rs` is the reference harness, and `testing.md` covers the seams the app needs and the patterns that hold.

   The capture tool launches the app, posts keys to its window and saves a PNG; on Windows (`tools/shot-win.ts`) the window needs no focus and is moved beyond the desktop as soon as it opens (`--visible` keeps it on screen), and on macOS (`tools/shot-mac.ts`) it locates the window with CoreGraphics, sends keys through System Events and captures with `screencapture`. Needs bun. Keys are named (`Up`, `Space`, `Delete`, `F12`, ...) or single letters and digits; `--settle <ms>` sets the wait after each key; `--inspect structure|issues|off` starts the app in that inspector view and saves the findings as text beside the PNG (the tool sets `UI_KIT_INSPECT` and `UI_KIT_INSPECT_REPORT`). The keys the tool can send do not include Page Up, Page Down or Ctrl chords.

   ```
   bun ../Core/tools/shot.ts --out shot.png --keys Down,Right,Space --each -- path/to/app.exe [args]
   bun ../Core/tools/shot.ts --out shot.png --inspect issues --size 1050x600 -- path/to/app.exe [args]
   ```

## 12. Open questions

1. **Typeface.** Bahnschrift exists only on Windows. Bundle a font file in the kit, or accept per-platform faces? A bundled font is also what a snapshot test needs to compare across operating systems; until then the gpui snapshot test (`columns_look_like_the_baseline`) only runs where gpui can render headless pixels, which is not Windows.
2. **Columns opening and closing while arrowing through a mixed list of files and folders.** The column appears and retracts on each step. Keep, shorten, or hold an empty column in place?
4. **Custom title bar cost.** Windows 11's snap-layout flyout on the maximize button depends on the custom title bar reporting it. The kit marks the button as `WindowControlArea::Max`, which gpui reports to Windows as `HTMAXBUTTON`, so the flyout should appear there; not yet checked by hand. If it does not, is the custom title bar still worth it?
5. **Screen reader support.** The annotations exist (section 10) but are untested. Worth the work of testing and completing them for these tools, and if so, at which level?
6. **Column browser in the kit.** It is the most reusable pattern but is still app code. Extract it once a second app needs it?
9. **Light syntax contrast over the diff fills.** Since 2.87 every hued light role is under 4.5 over the added and removed line fills and the word fills, and light punctuation over both word fills (section 3); dark has no miss. Lower the light fills, raise the light roles' contrast target at the cost of vividness, or accept it.

## 13. Baseline images

`docs/img/` (in the Core repository) holds the reference captures of the gpui app at 150% scaling (1972 x 1211 pixels as captured). Regenerate them after an intended visual change and review the difference. Build first with `bun tools/dev.ts release` in the app (Disk Cleanup), then run from the Disk Cleanup root, with `<repo>` the absolute Windows path of the Disk Cleanup checkout and `<core>` that of the Core checkout:

```
bun ../Core/tools/shot.ts --out ../Core/docs/img/columns.png --keys Down,Right,Down,Space,Up -- target/release/disk_cleanup.exe <core>\ui-kit-gpui
bun ../Core/tools/shot.ts --out ../Core/docs/img/welcome.png -- target/release/disk_cleanup.exe
bun ../Core/tools/shot.ts --out ../Core/docs/img/confirm.png --keys Down,Delete -- target/release/disk_cleanup.exe <repo>\src
```

The showcase pages for the commit graph, diff view, split pane, syntax colours, buttons, menu and filter list (and the light buttons and menu) are captured from the showcase (build it first with `cargo build -p ui-kit-gpui --example showcase` in the Core root), run from the Core root, in dark:

```
SHOWCASE_MODE=dark bun tools/shot.ts --out docs/img/commit.png -- target/debug/examples/showcase.exe commit
SHOWCASE_MODE=dark bun tools/shot.ts --out docs/img/diff.png -- target/debug/examples/showcase.exe diff
SHOWCASE_MODE=dark bun tools/shot.ts --out docs/img/split.png -- target/debug/examples/showcase.exe split
SHOWCASE_MODE=dark bun tools/shot.ts --out docs/img/syntax.png -- target/debug/examples/showcase.exe syntax
SHOWCASE_MODE=dark bun tools/shot.ts --out docs/img/buttons.png -- target/debug/examples/showcase.exe buttons
SHOWCASE_MODE=dark bun tools/shot.ts --out docs/img/menu.png --keys B -- target/debug/examples/showcase.exe menu
SHOWCASE_MODE=dark bun tools/shot.ts --out docs/img/filter.png -- target/debug/examples/showcase.exe filter
SHOWCASE_MODE=light bun tools/shot.ts --out docs/img/buttons-light.png -- target/debug/examples/showcase.exe buttons
SHOWCASE_MODE=light bun tools/shot.ts --out docs/img/menu-light.png --keys B -- target/debug/examples/showcase.exe menu
SHOWCASE_MODE=dark bun tools/shot.ts --out docs/img/dither.png -- target/debug/examples/showcase.exe dither
```

`dither.png` was captured on 2026-12-06; its effects are in motion, so the progress value, the busy pulse and the skeleton's shimmer differ on each capture.

They are 1882 x 1241 pixels as captured (the showcase's default window), were captured on 2026-12-03, and show generated sample data. The commit page's timings are measurements of that run and differ each time. `syntax.png` shows the top of the page; its contrast tables continue below the image (section 3 has the values).

The tool moves each window beyond the desktop while it captures; add `--visible` to watch it. The images are in dark mode; set `NOBS_APPEARANCE=light` in the environment of the command to capture the light mode. The images in Core's `docs/img/` and Audio Recorder's `docs/img/` were captured with kit `v0.4.0`, in dark. The captures show live folder contents, so sizes, names, paths, drives and dates differ between runs; compare layout, colour and type, not the data. Pass the path with backslashes, or the path bar shows mixed separators. `columns.png` was captured scanning `D:\m\TheApp\Core\ui-kit-gpui`; `welcome.png` and `confirm.png` were captured from a worktree, so the path bar shows its location.

`columns_look_like_the_baseline` in `src/e2e.rs` is the automated counterpart: a fixed-size (1000 x 600) headless render compared with `tests/snapshots/gpui-columns.png` per channel (tolerance 8, at most 200 differing pixels). gpui produces no headless pixels on Windows at the pinned rev, so the test is `#[ignore]`d there and no baseline file is checked in yet; on macOS or Linux the first run fails and writes the candidate image into the OS temp directory (`disk-cleanup-gpui-columns.new.png`) to review and copy to `tests/snapshots/gpui-columns.png`.
