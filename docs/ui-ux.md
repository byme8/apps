# UI/UX baseline

Version 2.66, 2026-12-03. Reference implementations: Disk Cleanup (`../DiskCleanup`), Audio Recorder (`../AudioRecorder`), Task Manager (`../TaskManager`), Start (`../Start`) and Git (`../Git`), which depend on the kit by git tag on `NoBS-OS/core`, all built on the kit `ui-kit-gpui` in this repository with gpui (zed rev `498af674`).

This document records what the interface is today, with exact values, so a change can be compared against it and a second project can start from the same rules. Every number here is taken from the code. Section 12 lists what is undecided; that is where discussion should start.

![Column view](img/columns.png)

## 1. Principles

1. **Size is drawn, not just written.** A quantity that matters gets a mark whose length is the quantity. In Disk Cleanup each row carries a fill as wide as its share of the parent, so a sorted column reads as a bar chart.
2. **One hue per meaning.** The accent means "amount". Danger means "queued for, or warning about, removal". Success means "space got back". Nothing else is coloured, except chart series (principle 8); selection and hover are neutrals.
3. **Colour changes when meaning changes.** Marking an item turns the accent line under its own bar from accent to danger, and the bar behind it from violet to plum. The accent is never diluted: it is drawn at full strength or not at all. No separate badge is added to say the same thing twice.
4. **Keyboard first, mouse complete.** Every action has a key and every action is reachable by mouse. The keys are shown on the buttons they trigger and in a legend.
5. **Chrome earns its row.** The title bar carries the location and the global actions. There is no separate toolbar.
6. **Motion answers an action.** Something moves only because the person did something, and the movement shows what changed. Nothing animates on its own.
7. **Destructive actions are reversible by default** and always confirmed. The irreversible variant is opt-in and visibly different.
8. **Categorical colour only tells chart series apart.** A chart with several series of the same kind (one band per application in a stacked chart) colours them from the kit's categorical palette of the active mode (`theme::series()`, with its neutral `other` for a remainder band). Those hues carry no meaning beyond "a different series", are never used outside charts, and avoid `danger` and `success`. A highlight never relies on hue alone: it also changes brightness and outline.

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
| Window | 1300 x 800 default, 700 x 400 minimum | Client-decorated; the app draws the title bar and a 1 px outline with the kit's `chrome` |
| Title bar | 42 high | Content inset 14 left (`chrome::TITLE_INSET`; 78 on macOS for the traffic lights) and 14 before the window buttons; three window buttons of 46 each on the right |
| Column | 304 wide | Header 34, rows 26; columns scroll horizontally as a group |
| Inspector | 340 default, 290 minimum, resizable | A floating card: `panel`, 1 px `line` edge, radius 10 (`radius::CARD`), 8 clear on its left, right and bottom (`INSPECTOR_GAP`); 18 padding; scrolls as one panel; key legend sits at the bottom when there is room |
| Status bar | one text row, 14 x 5 padding, 18 spacing | Left: last event. Right: freed space, totals, error count |
| Centred screens (welcome, scanning) | content column 560 wide, left-aligned text | Starts 14% (welcome) or 22% (scanning) down the canvas |

All sizes are logical points.

Start is a popup, not a window with chrome: the launcher is 680 x 440 (`src/theme.rs`), centred, with no title bar, and the Settings window is 760 x 640 (minimum 560 x 400) with a seamless top row. Section 6 has both (pattern (Start)).

## 3. Colour

The kit takes a `Palette` of these twenty-one roles for each of two modes, dark and light (`Theme { dark, light, .. }`, section 11). Every kit component reads the active mode's palette, fill strengths and series colours, so a mode switch repaints everything. Decided (formerly an open question): every NoBS app uses one suite palette pair, kept in the kit as `suite::DARK` and `suite::LIGHT` (`ui-kit-gpui/src/suite.rs`) and installed as `suite::THEME`; an app no longer defines its own colours. The values below are taken from Firefox Nova's design tokens and are the suite's. `suite::glow()` is a 96 degree gradient at 0.5 alpha, from 0.3984 to 1.0, `#3E315F` to `#701C07` in dark and `#EADDFF` to `#FFDBC5` in light; `suite::glow_field()`, the fill of a field on it, is black 0.2 in dark and white 0.4 in light. An app with no light palette yet installs `Theme::dark_only`, which uses the dark mode for both, so it is fully dark (palette, fills, series colours, menu shadow, window frame) whatever the appearance. Until an app sets an appearance it is Dark, not System: an app that only installs a theme stays dark and `appearance()` reports `Dark`. Decided (formerly an open question): fill strengths and series colours are tuned per mode, and the choice of System, Light or Dark is one suite-wide setting that every app follows (`appearance_store`, section 11); System tracks Windows' app mode live.

Disk Cleanup, Task Manager, Start and Audio Recorder all install `suite::THEME`, apply and follow the suite-wide appearance with `appearance_store::follow_saved`, and let each window follow it with `frame::follow`. In Audio Recorder `accent` draws waveforms and the selection, `danger` the record button and recording state, `success` the playhead and level meter.

| Kit token | Dark | Light | Role |
|---|---|---|---|
| `canvas` | `#131215` | `#F7F6FB` | Content area |
| `panel` | `#171519` | `#EFEDF2` | Title bar, inspector, status bar, dialogs, row hover |
| `raised` | `#252428` | `#FFFFFF` | Meter track, keycaps, selected row in an unfocused column |
| `raised_hover` | `#312F33` | `#E3E2E7` | Hovered window button, pressed number field |
| `line` | `#3F3E42` | `#D6D5DA` | Separators, panel edges, keycaps |
| `line_strong` | `#949297` | `#817F84` | Focused-row outline, path separators, window outline, the share bar's fill |
| `select` | `#B6AAD9` at 0.25 | `#75669F` at 0.25 | Selected row |
| `text` | `#E7E1F8` | `#3E315F` | Body text |
| `text_dim` | `#9687C0` | `#584A7D` | Secondary text, labels, units |
| `text_strong` | `#F2F0F8` | `#180E30` | Headings, focused row text, big values, button labels, keyboard focus ring |
| `accent` | `#B89CFF` | `#764EDD` | Amount: share bars, meters, the primary action, button and focused-field edges |
| `danger` | `#FF8998` | `#C52D4F` | Marked items, removal totals, permanent delete, errors, close-button hover |
| `danger_text` | `#FFB6BF` | `#B12947` | Text of a marked row, risky-path list |
| `success` | `#90E3C6` | `#008865` | Freed space |
| `icon` / `icon_dim` | `#E7E1F8` / `#9687C0` | `#75669F` / `#9687C0` | Folder glyph / file outline |
| `on_fill` | `#252428` | `#FFFFFF` | Ink on `accent` and `danger` fills (primary buttons, the close button's hover glyph) |
| `control` | `#252428` | `#FFFFFF` | Text and number fields |
| `control_hover` / `control_active` | `#75669F` / `#9687C0` | `#D2C8EC` / `#B6AAD9` | Hovered / pressed default, quiet and icon buttons |
| `control_line` | `#949297` | `#817F84` | Edge of a resting field |

Fill strengths come from `theme::fills()`, the active mode's `Fills` (`Fills::DARK`, `Fills::LIGHT` in `src/theme_mode.rs`): the hue multiplied by alpha over what is behind it. The column share bar is the exception: it is painted solid in both modes, `canvas` blended toward `line_strong` (toward `danger` when marked) by the strength below (`src/columns.rs`), so the bar is a neutral violet and the accent is kept for the line along its bottom.

| Use (`Fills` field) | Hue | Dark | Light |
|---|---|---|---|
| Share bar, resting (`column_bar_rest`) | `canvas` toward `line_strong` | 0.19 (`#2C2A2E`) | 0.14 (`#E6E5EA`) |
| Share bar, focused row (`column_bar_focused`) | `canvas` toward `line_strong` | 0.36 (`#414044`) | 0.30 (`#D4D2D7`) |
| Share bar, marked (`column_bar_marked`) | `canvas` toward `danger` | 0.23 (`#492D33`) | 0.18 (`#EED2DC`) |
| History graph fill (`graph_fill`) | `accent` | 0.20 | 0.28 |
| Stacked band (`stacked_fill`) | series colour | 0.55 | 0.65 |
| Stacked band, highlighted (`stacked_highlight`) | series colour | 0.85 | 0.92 |
| Stacked band, dimmed fill / edge (`stacked_dim`, `stacked_dim_edge`) | series colour | 0.16 / 0.35 | 0.20 / 0.42 |
| Scrollbar track, expanded (`scrollbar_track`) | `panel` | 0.85 | 0.92 |
| Window outline (`window_outline`) | `line_strong` | 0.6 | 0.55 |
| Dialog backdrop (`dialog_backdrop`) | black | 100/255 | 0.20, set by eye |

Disk Cleanup's drive fill is the share bar's blend, `canvas` toward `line_strong`: at rest its own strength (`drive_rest()` in its `src/theme.rs`), 0.30 in dark and 0.20 in light, set by eye; focused, the kit's `column_bar_focused`. Audio Recorder's selection fill (`accent`) is its own too (`theme::selection_alpha()`): 0.18 in dark, 0.28 in light.

An app started through `appearance_store::follow_saved` with `NOBS_APPEARANCE=light`, `dark` or `system` (any case, surrounding whitespace ignored) starts in that mode and neither reads, watches nor saves the suite's appearance file, for captures; any other value is ignored. Start also runs a separate instance with no hotkey while `NOBS_APPEARANCE` is set, and never saves the choice.

Measured contrast (WCAG relative luminance), dark / light:

| Pair | Dark | Light | Verdict |
|---|---|---|---|
| `text` on `canvas` / `panel` / `raised` / `select` | 14.69 / 14.27 / 12.13 / 8.96 | 10.79 / 9.98 / 11.61 / 7.86 | Passes AA and AAA |
| `text_dim` on `canvas` / `panel` | 5.80 / 5.63 | 7.26 / 6.71 | Passes AA |
| `text_dim` on `raised` (keycap text) | 4.79 | 7.80 | Passes AA |
| `on_fill` on `accent` (primary button) | 6.78 | 5.38 | Passes AA |
| `on_fill` on `danger` (permanent-delete button) | 6.82 | 5.44 | Passes AA |
| `on_fill` on pressed `accent` / pressed `danger` | 4.54 / 4.54 | 8.13 / 8.25 | Passes AA: the press moves the fill by up to `widgets::PRIMARY_PRESS_DARKEN` (0.25), toward the ink when the ink is the darker of the two and toward black otherwise, and less where that would fall under 4.5:1 (`widgets::pressed_fill`). Dark darkens toward the `on_fill` ink, both by 0.24; light darkens both by 0.25 toward black under white ink |
| `danger` on `panel` | 8.02 | 4.68 | Passes AA |
| `danger_text` on `canvas` | 11.28 | 5.96 | Passes AA |
| `success` on `panel` | 12.08 | 3.84 | Light fails AA for text; passes 3:1 for graphics |
| `accent` on `canvas` | 8.21 | 5.00 | Passes AA |
| `accent` line on the share bar above it, resting / focused | 6.24 / 4.52 | 4.31 / 3.59 | Passes 3:1 for graphics |
| `accent` line on the row surface below it: `canvas` / `raised` / `select` | 8.21 / 6.78 / 5.01 | 5.00 / 5.38 / 3.64 | Passes 3:1 for graphics |
| `danger` line on the marked bar / `canvas` / `select` | 5.41 / 8.25 / 5.03 | 3.85 / 5.06 / 3.68 | Passes 3:1 for graphics |
| `text` on the resting bar; `text_strong` on the focused bar; `danger_text` on the marked bar | 11.17; 9.09; 7.40 | 9.29; 12.25; 4.54 | Passes AA |
| `line_strong` on `canvas` (focused-row outline) | 6.06 | 3.68 | Passes the 3:1 non-text minimum |
| `line_strong` on `raised` | 5.01 | 3.96 | Passes the 3:1 non-text minimum |
| `text_dim` on `panel` / `raised` / `raised_hover` (checkbox and radio edge) | 5.63 / 4.79 / 4.12 | 6.71 / 7.80 / 6.06 | Passes 3:1 for a control boundary |
| `control_line` on `control` / `canvas` (resting field edge) | 5.01 / 6.06 | 3.96 / 3.68 | Passes 3:1 for a control boundary |
| `accent` on `canvas` / `panel` (default button edge) | 8.21 / 7.98 | 5.00 / 4.63 | Passes 3:1 for a control boundary |
| `text_strong` on `control_hover` / `control_active` (button label) | 4.47 / 2.85 | 11.55 / 8.51 | Dark fails AA on both |
| `text_strong` keyboard focus ring on `canvas` / `panel` / `raised` / `select` | 16.53 / 16.06 / 13.66 / 10.08 | 17.07 / 15.79 / 18.35 / 12.42 | Passes 3:1 (WCAG 1.4.11) on every surface a control sits on |
| `text_strong` ring against `accent` / `danger` fills | 2.01 / 2.00 | 3.41 / 3.38 | Not adjacent: the ring sits 2 points outside the control, so on both its sides it meets the surface (the 2-point gap is painted `canvas`, 1.03 from `panel` in dark, 1.08 in light), never the fill. No single colour can reach 3:1 against both `canvas` and `accent` in dark, which is why the ring is offset rather than drawn on the control's edge |
| `icon` / `icon_dim` on `canvas` | 14.69 / 5.80 | 4.70 / 2.99 | Light `icon_dim` fails 3:1; the rest pass |
| `icon_dim` on `panel` (the ruled meter's ticks) | 5.63 | 2.77 | Light fails 3:1 |
| `line` on `canvas` / `panel` | 1.76 / 1.71 | 1.36 / 1.26 | Decorative separator and keycap edge only; never the sole carrier of information |

Categorical palette (kit: `theme::series()`, the active mode's `SeriesColors` with `color(i)` and `other`; `SeriesColors::DARK` and `SeriesColors::LIGHT` in `src/theme_mode.rs`), a separate kit item beside `Palette`, used only to tell chart series apart (principle 8). Apps do not supply it. `categorical::SERIES`, `categorical::OTHER` and `categorical::series(i)` remain as DEPRECATED aliases of the dark set.

Dark set: contrast is WCAG relative luminance on the suite's dark `canvas` `#131119`; every value passes the 3:1 minimum for graphics. The hues sit away from `danger` (pink), `success` (green) and `accent` (orange): no hue is closer to them than ΔE 0.117 in OKLab. No two entries, `OTHER` included, are closer than ΔE 0.129 in OKLab under normal vision. The "CVD min ΔE" column is the smallest OKLab distance from that entry to any other entry (`OTHER` included) after simulating protanopia and deuteranopia (Machado et al. 2009, severity 1.0, applied to linear sRGB); the smallest value in the column, 0.128, is the palette's worst pair under either simulation. The earlier palette had a worst CVD pair of 0.002 (yellow and lime under protanopia) and violet and orchid at 0.018.

| Index | Value | Hue | On `canvas` | CVD min ΔE |
|---|---|---|---|---|
| 0 | `#7564F9` | indigo | 4.4 | 0.135 |
| 1 | `#B3F72F` | chartreuse | 14.5 | 0.129 |
| 2 | `#61A6F6` | blue | 7.4 | 0.134 |
| 3 | `#46DFFF` | cyan | 11.8 | 0.130 |
| 4 | `#CE5A36` | brick | 4.6 | 0.136 |
| 5 | `#73FBBE` | mint | 14.5 | 0.130 |
| 6 | `#D4A0A0` | dusty rose | 8.3 | 0.128 |
| 7 | `#C6B705` | mustard | 9.1 | 0.129 |
| `OTHER` | `#857F96` | neutral, for a remainder band such as "Other" | 4.9 | 0.128 |

Light set: darker, more saturated hues for the light `canvas` `#FBFAFD`. Index i is not the same hue as in the dark set, so an app must not assume a series keeps its hue across modes. Every value passes 3:1 for graphics on `canvas` and `panel`. Under normal vision no two entries, `other` included, are closer than ΔE 0.137 in OKLab, and no entry is closer than 0.122 to the light `accent`, `danger` or `success`; the hues are at least 18° apart in OKLab. The worst pair under the protanopia and deuteranopia simulation above is 0.133 (measured when the set was designed; the per-entry CVD column is not recorded for this set).

| Index | Value | Hue | On `canvas` / `panel` |
|---|---|---|---|
| 0 | `#074BFF` | blue | 5.84 / 5.37 |
| 1 | `#888E00` | olive | 3.30 / 3.05 |
| 2 | `#7F4573` | plum | 6.73 / 6.19 |
| 3 | `#138EDB` | azure | 3.30 / 3.05 |
| 4 | `#661E1D` | maroon | 11.42 / 10.51 |
| 5 | `#4003B9` | indigo | 10.45 / 9.62 |
| 6 | `#551A68` | purple | 11.65 / 10.72 |
| 7 | `#765700` | ochre | 6.44 / 5.93 |
| `other` | `#7D8486` | neutral grey | 3.66 / 3.37 |

### Syntax colours and diff fills

![Syntax colours](img/syntax.png)

Code is coloured by role, a separate kit item beside `Palette` like the series colours: `SyntaxRole` (sixteen roles, `SyntaxRole::ALL`), `SyntaxColors` (`DARK`, `LIGHT`; every role but plain has a colour) held in each mode as `Mode.syntax`, and `theme::syntax(role)` / `theme::syntax_colors()` for the active mode (`ui-kit-gpui/src/syntax.rs`). Plain text is the palette's `text`. Apps do not supply them; a highlighter maps its captures to roles and passes spans to the diff view. Each role has a minimum contrast (`SyntaxRole::min_contrast`): 3 for comment, 4.5 for every other.

| Role | Dark | Light | Role | Dark | Light |
|---|---|---|---|---|---|
| keyword | `#C4A5FF` | `#6A3CCF` | variable | `#E7E1F8` | `#3E315F` |
| type | `#7DD3E8` | `#00687F` | parameter | `#F0C9E6` | `#8A2F78` |
| function | `#8FB4FF` | `#2A55C4` | property | `#A6C6F2` | `#2C5A8C` |
| string | `#A9DC8C` | `#3A7215` | operator | `#C9BFE6` | `#53476F` |
| number | `#FFB07A` | `#9E4600` | punctuation | `#A89DC6` | `#5F5578` |
| constant | `#FF9EC7` | `#AB2668` | attribute | `#E8C77A` | `#815800` |
| comment | `#8A80A6` | `#6F6788` | tag | `#FF8FA8` | `#B0244A` |
| plain | `text` | `text` | escape | `#F5D28A` | `#8C4F00` |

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
| plain (`text`) | 14.69 / 14.27 / 11.11 / 11.93 / 8.62 / 9.86 | 10.79 / 9.98 / 9.51 / 9.30 / 8.57 / 8.22 |
| keyword | 9.04 / 8.79 / 6.84 / 7.35 / 5.31 / 6.07 | 6.18 / 5.72 / 5.45 / 5.33 / 4.91 / 4.71 |
| type | 10.98 / 10.67 / 8.31 / 8.92 / 6.45 / 7.37 | 5.94 / 5.50 / 5.24 / 5.12 / 4.72 / 4.52 |
| function | 9.01 / 8.76 / 6.82 / 7.32 / 5.29 / 6.05 | 6.11 / 5.65 / 5.39 / 5.27 / 4.85 / 4.65 |
| string | 11.82 / 11.49 / 8.95 / 9.61 / 6.94 / 7.94 | 5.43 / 5.02 / 4.78 / 4.68 / 4.31 ! / 4.13 ! |
| number | 10.44 / 10.14 / 7.90 / 8.48 / 6.13 / 7.01 | 5.87 / 5.43 / 5.17 / 5.05 / 4.66 / 4.47 ! |
| constant | 9.75 / 9.47 / 7.38 / 7.92 / 5.72 / 6.54 | 6.09 / 5.63 / 5.36 / 5.24 / 4.83 / 4.63 |
| comment (min 3) | 5.08 / 4.94 / 3.85 / 4.13 / 2.98 ! / 3.41 | 4.92 / 4.55 / 4.33 / 4.24 / 3.90 / 3.74 |
| variable | 14.69 / 14.27 / 11.11 / 11.93 / 8.62 / 9.86 | 10.79 / 9.98 / 9.51 / 9.30 / 8.57 / 8.22 |
| parameter | 12.62 / 12.27 / 9.55 / 10.26 / 7.41 / 8.47 | 7.08 / 6.55 / 6.24 / 6.10 / 5.62 / 5.39 |
| property | 10.65 / 10.35 / 8.06 / 8.65 / 6.25 / 7.15 | 6.62 / 6.13 / 5.84 / 5.71 / 5.26 / 5.04 |
| operator | 10.74 / 10.43 / 8.12 / 8.72 / 6.30 / 7.21 | 7.82 / 7.23 / 6.89 / 6.74 / 6.20 / 5.95 |
| punctuation | 7.38 / 7.17 / 5.59 / 6.00 / 4.33 ! / 4.95 | 6.39 / 5.91 / 5.63 / 5.50 / 5.07 / 4.86 |
| attribute | 11.45 / 11.13 / 8.66 / 9.30 / 6.72 / 7.69 | 5.87 / 5.43 / 5.17 / 5.05 / 4.66 / 4.47 ! |
| tag | 8.66 / 8.42 / 6.56 / 7.04 / 5.09 / 5.82 | 6.11 / 5.65 / 5.38 / 5.26 / 4.85 / 4.65 |
| escape | 12.86 / 12.50 / 9.73 / 10.45 / 7.55 / 8.63 | 6.04 / 5.59 / 5.32 / 5.20 / 4.79 / 4.60 |

Misses: over a changed word, dark comment on the added word (2.98 against 3) and dark punctuation on the added word (4.33); light string on both words (4.31, 4.13), and light number and light attribute on the removed word (4.47 each). Every role passes over `canvas`, `panel` and the line fills in both modes. The word fill was lowered after an earlier measurement and the colours were not changed to match; section 12 lists this as open.

Commit-graph lane colours are the categorical palette above (`commit_graph::lane_color`): lane colour index i is `theme::series().color(i)`, wrapping after eight, so a long history reuses the set; lanes at or beyond the lane cap draw `series().other`. A selected commit's ring is `text_strong`; the head's ring uses the lane's own colour. Index i is a different hue in each mode, as in the series tables.

## 4. Typography

One family in two real weights. Disk Cleanup uses Bahnschrift, the DIN face shipped with Windows, as a variable font: weight 400 for body, 600 for emphasis. The family is the first name of `Theme::body_preference` that the text system knows (Disk Cleanup passes Bahnschrift, then Segoe UI); if none is found the last name is used anyway.

Icons come from Phosphor (regular weight, MIT), bundled in the kit as `assets/Phosphor.ttf` (license in `assets/Phosphor-LICENSE.txt`). The kit registers it in `theme::install` and sets it as the font of a glyph element (`icons::glyph`), centred exactly on its box with no shift.

Text is centred in its line box and is not lowered either. Decided by the user: icons and text are both centred exactly, and the kit has no baseline shift; the basis is a capture measurement at 150% scale taken during the UI-kit audit, which found text already centred. Fixed line heights are `text::LINE_BODY` (18, the text field's line) and `text::LINE_SMALL` (16, small text such as the key legend and table header labels).

| Role | Size | Weight | Colour |
|---|---|---|---|
| Screen title (welcome) | 28 | strong | `text_strong` |
| Inspector item name, dialog title | 20 | strong | `text_strong` |
| Section title ("Marked for removal") | 16 | strong | `text_strong` |
| Column header, current path segment | 13.5 | strong | `text_strong` |
| Body, buttons, row names | 13.5 | regular | `text` |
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
| Item spacing | 8 horizontal, 6 vertical |
| Button padding | 10 x 5; minimum control height 28 |
| Full-width inspector button | 32 high |
| Row inset | 6 horizontal, 1 vertical inside the 26 row |
| Inset padding (`space::INSET_PAD`, `INSET_PAD_Y`): the dialog's item list | 12 horizontal and around it, 8 vertical |
| Menu margin / gap before a menu shortcut (`space::MENU_MARGIN`, `MENU_SHORTCUT_GAP`) | 6 / 24 |
| Window margin (`space::WINDOW_MARGIN`) | 20; defined, not used by the kit or the apps today |
| Radius: keycaps, check badge (`radius::MARK`) | 4 |
| Radius: rows, menu rows, bars, graph frames, checkbox box, tooltips (`radius::ROW`, `TIP`) | 8 |
| Radius: text and number fields, insets (`radius::FIELD`, `INSET`) | 12 |
| Radius: cards, menus (`radius::CARD`, `MENU`) | 16 |
| Radius: buttons, rail items, dialogs (`radius::BUTTON`, `DIALOG`) | 24 |
| Radius: meters (`radius::METER`), half the meter's height | 2 |
| Dialog padding | 24; width 520 |
| Meter height | 4 |
| Strokes (`theme::stroke`) | 1 hairline (rules, edges, separators, dividers); 1.2 icon (file outline, chevrons, window-button glyphs); 1.6 mark (ticks); 2 bold (enter arrow) |
| Disabled (`theme::DISABLED_ALPHA`) | 0.5 opacity on every disabled control and menu row |

Shadows (`ui-kit-gpui/src/elevation.rs`) are two layers of black, y offset / blur: level 2 is 0.25 / 0.75 and 2 / 6 (cards, tooltips), level 3 is 0.375 / 1.5 and 3 / 12 (menus), level 4 is 0.5 / 2 and 4 / 16 (dialogs). The two layers' alphas are 0.02 and 0.04 in light, 0.06 and 0.12 in dark. Buttons and resting fields cast none; a focused text field has a 3-point inset glow of `accent` at 0.24.

## 6. Components

"Kit" means the component is in `ui-kit-gpui` (Core), which Disk Cleanup, Task Manager, Start, Audio Recorder and Git use. "Pattern" means it is built in the app from kit parts and is described here so it can be rebuilt consistently; Disk Cleanup's patterns live in `src/`, and those marked "pattern, Audio Recorder" live in Audio Recorder's `src/`.

The kit entries and sections 3 to 5 describe the kit in this repository from version 2.55 on: the measure mark, keycaps, outlined default buttons, unboxed icon buttons, the darker dark surfaces, the three-step radius scale and the 16-point section title. Tag `v0.4.0` carries them; all four apps build on `v0.4.1`, which adds the icon button's hover edge.

### Title bar (kit: `chrome::title_bar`, `title_content`, `top_row`, `drag_region`, `window_controls`, `app_mark`, `breadcrumb`, `leading_inset`, `window_edges`, `TitleBarState`)

Two layouts share the same parts.

- Classic: one full-width `panel` bar. App content on the left, app actions right-aligned, then minimize, maximize/restore, close. The app fills `title_content()` (the inset row) and passes it to `title_bar`, which adds the window buttons. No suite app uses it now; the showcase shows it with `SHOWCASE_TITLE=classic`. Unchanged by the seamless layout.
- Seamless: the sidebar runs to the window's top edge and each column owns its own top row (`top_row`, 42 high, a drag region). The sidebar's row holds `app_mark` (the app glyph at 17 in `accent`, the name strong in `text_strong`), indented by `leading_inset()` (14, or 78 on macOS for the traffic lights) or the sidebar's text inset if larger. The content's row holds a `breadcrumb` (segments separated by `›`, earlier ones in `text_dim`, the last strong in `text_strong`), the page's actions, then `window_controls(window, surface)`, which draws the three window buttons over the surface they sit on (the content's `canvas`). The showcase uses this layout (`examples/showcase/window_frame.rs`).
- The app keeps one `TitleBarState` for the drag on macOS and Linux. Every top row, or any element wrapped in `drag_region`, drags the window and double-click toggles maximize (on Windows through gpui's `WindowControlArea::Drag`, `Min`, `Max`, `Close`). Widgets placed in it take clicks first.
- Window buttons (46 wide, `WINDOW_BUTTON_WIDTH`): glyph in `text_dim`; hover fills `raised_hover` with a `text_strong` glyph; close hover fills `danger` with an `on_fill` glyph. Each has a tooltip.
- Edges: a 1 px outline in `line_strong` at `fills().window_outline` (0.6 dark, 0.55 light) is drawn when not maximized. On Windows the OS frame (border and caption colour) is kept in the chosen mode by `frame` (section 11). On Windows the OS hit test provides the resize borders; on Linux and FreeBSD a 5-point grip on every side and corner starts a resize and shows the matching cursor. Disabled while maximized.
- Every suite app uses the seamless layout. The top rows have no fill of their own and sit on `canvas`, except Task Manager's rail row, and each passes `canvas` to `window_controls`:
  - Task Manager (`src/views.rs`): the rail column's top row is 52 wide (`RAIL_WIDTH`) on `panel` with a 1 px `line` on its right, and holds only the app glyph (`glyph::CHART_LINE` at 17, `text::ICON`, in `accent`), centred. The content's row holds, from 14 in (`TITLE_INSET`), the breadcrumb "Task Manager › Processes" or "Task Manager › Performance", then, 8 apart (`space::ITEM_X`) and inset 14 on both sides, "Restart as administrator", the filter field and "New group" (Processes only) and the update speed, then the window buttons.
  - Disk Cleanup (`src/chrome.rs`), which has no sidebar: one row holding `app_mark` (`glyph::TRASH`, "Disk Cleanup") at `leading_inset()`, then, 24 later (`PATH_GAP`), the clickable path and its actions (Rescan, Scan another…) 8 apart, 14 before the window buttons. **Quick Fixes** is available in the title bar on every scanner screen. The path and scan actions appear when a tree is loaded.
  - Audio Recorder and Start: section 6, "Title bar and tools row" and "Settings page".

### Path (pattern)

Segments separated by `\` in `line_strong`. The folder that is the first column is strong; the selected item is `text`; other ancestors are `text_dim`. Clicking a segment goes there. When the bar is too narrow the path is cut short; the actions never move.

### Column and row (kit: `columns::header`, `row` with `Row`, `focus_outline`, `FocusOutline`, `empty_note`; the column strip, scrolling, sorting and row menu are a pattern in `src/columns.rs`)

The kit draws one header and one row from plain values (name, size text, share, flags, highlight offset); the caller adds listeners and test selectors. Column width and header and row heights live in `columns`; the share-bar strengths come from `theme::fills()` (section 3), and `columns::BAR_REST`, `BAR_FOCUSED`, `BAR_MARKED` remain as DEPRECATED aliases of the dark values. The bar is the measure mark: a solid neutral fill, `canvas` blended toward `line_strong` at that strength, with a line in full `accent` along its bottom, as long as the bar, 2 high (`columns::BAR_EDGE`) and 3 on the focused row (`BAR_EDGE_FOCUSED`); it is the bar's bottom border, so it follows the bar's corner. The line sits under the icon and the name and never crosses them, however short the bar. Marking blends the fill toward the marked fill (`canvas` toward `danger`) and the line toward `danger`. Bar strengths in the table are dark / light.

- Header: folder name (strong, truncated) left, total size right in `text_dim`, 1 px `line` under it; its right padding is the row inset plus the chevron slot, so the total lines up with the row sizes below. 10 left of the size, the sort order in small (11.5) `text_dim`: "Size ↓", "Name" or "Modified ↓". Hover fills the header with `raised`, pressed `select`; it shows a pointing hand and the kit tooltip "Sorted by size, largest first. Click to sort by name, A to Z."; click cycles the order.
- Row anatomy, left to right: share bar behind everything, icon (centre at 15), name from 30 (truncated), size number, unit slot, chevron for folders. The chevron slot is reserved on file rows too, so sizes stay aligned.
- Each folder keeps its own sort order, chosen by a header click or Ctrl+S on the focused column, and cycling Size (largest first, the default) -> Name (A to Z, case-insensitive) -> Modified (newest first, unknown dates last) -> Size. Keys, the selection and scrolling follow the displayed order; share bars stay proportional to size in every order. Only visible rows are laid out.
- Accessibility annotations (row in `columns::row`, header label in `src/columns.rs`): the header carries role button and the label "<folder>, sorted by <order>", with the order worded as in the tooltip ("size, largest first"). A row carries role list box option and the item's name; it is selected when it is its column's selected row and toggled on when it is marked. Section 10 says what is actually exposed.

| State | Background | Bar | Text | Extra |
|---|---|---|---|---|
| Resting | none | violet 0.19 / 0.14, `accent` line 2 | `text` | |
| Hover | `panel` | violet 0.19 / 0.14, `accent` line 2 | `text` | Tooltip: name, size, share |
| Selected, column not focused | `raised` | violet 0.19 / 0.14, `accent` line 2 | `text` | Marks the path through earlier columns |
| Selected, column focused | `select` + 1 px `line_strong` outline | violet 0.62 / 0.30, `accent` line 3 | `text_strong` | Exactly one row on screen has this state |
| Marked | as above | plum 0.23 / 0.18, `danger` line | `danger_text` | Icon replaced by a filled check badge |
| Unreadable | as above | as above | name, then 6 after it the Phosphor warning glyph (U+E4E0) at 13.5 in `danger_text` | Inspector explains |
| Empty folder | | | "This folder is empty." / "This folder could not be read." in `text_dim` | |

### Value with unit (kit: `widgets::ValueUnit`, `widgets::big_value`)

`ValueUnit` is a right-aligned number and a left-aligned unit in a fixed slot (`layout::UNIT_SLOT`, 24, including a gap before the unit, `unit_gap`, which is 5 (`widgets::UNIT_GAP`) unless the caller sets it; a 0 slot has no gap). Task Manager's figure grid sets `unit_gap` to `big_value_gap` at its figure size, so fixed and live figures have the same gap. `big_value` lays out a large number with a smaller unit on a shared baseline, separated by `big_value_gap(number_size)`, 0.16 of the number size; because gpui has no text baselines in layout, the unit is offset by the body font's metrics measured in `theme::install`.

### Meter (kit: `widgets::meter`)

A 4-high track in `raised` with a fill from the left. Minimum visible fill is 2 points (`widgets::METER_MIN_FILL`) so a non-zero value never looks empty. Used with a label row above it: what the share is of (dim, left) and the percentage (right). Also used as a progress bar: the status bar's delete progress is a 160 x 4 `meter` in `success`.

`widgets::ruled_meter` is a `meter` with a scale under it: 2 below the track (`widgets::RULE_GAP`), a 4-high row (`RULE_HEIGHT`) of eleven 1-point ticks in `icon_dim`, one every tenth from 0 to 100%, so a share can be read against the scale. Use it where the meter is the main reading of a panel; a progress bar stays a plain `meter`. No suite app uses it yet; the showcase shows it.

### Keycap (kit: `widgets::keycap`, `keycaps`)

A key drawn as a key: small text (11.5 on a 16 line) in `text_dim`, 5 horizontal padding (`widgets::KEYCAP_PAD_X`), a `raised` fill, radius 4 (`radius::MARK`). `keycaps("Shift+Del")` splits a shortcut at each `+` into keycaps 3 apart (`KEYCAP_GAP`); a shortcut with an empty part (a `+` key itself) stays one keycap. The shortcut button uses it; the key legend and menu shortcut hints are still plain text.

### Buttons (kit: `widgets::primary_button`, `button`, `shortcut_button`, `quiet_button`, `quiet_glyph_button`)

| Variant | Look | Use |
|---|---|---|
| Primary | Filled with `accent`, strong `on_fill` text | The one reversible main action in a view ("Move 3 items to Recycle Bin...") |
| Primary, destructive | Filled with `danger`, strong `on_fill` text | Only the irreversible action, only inside its confirmation |
| Default | No fill, 1 px `accent` edge, `text_strong` | Everything else |
| Quiet | No frame, `text_dim`, control height (`space::CONTROL_HEIGHT`, 28) with the label centred; hover fills `control_hover` with `text_strong`, pressed `control_active` | Secondary links ("Open", "Show in Explorer", "Rescan") |
| Quiet with glyph | Quiet, with a leading Phosphor glyph at 13.5 (`text::BODY`) and a 6-point gap (`widgets::QUIET_GLYPH_GAP`); the glyph takes the text colour, so it follows the hover and press | A secondary global action that needs a marker (Task Manager's "Restart as administrator" with `glyph::SHIELD`) |
| With shortcut | Default, full width, the key right-aligned as keycaps (`widgets::keycaps`), at least 8 (`space::ITEM_X`) after the label | Actions that have a key |

Labels never wrap: a label wider than its button is cut with an ellipsis (primary, default, quiet and shortcut buttons; the shortcut key is never cut). States of the default and shortcut buttons: hover fills `control_hover`; pressed `control_active`; disabled is at 0.5 opacity (`theme::DISABLED_ALPHA`). On hover, primary and destructive buttons move their fill and edge 0.10 toward `canvas` (`widgets::PRIMARY_HOVER_FADE`); pressed, the fill darkens (toward the `on_fill` ink when that is darker, toward black otherwise) as far as its label keeps 4.5:1 (`widgets::pressed_fill`, section 3). An action that opens a confirmation ends with an ellipsis.

Focus and keys: every enabled button, icon button included, is a Tab stop; a disabled one is skipped. Reached with the keyboard it shows the focus ring: a 2-point `text_strong` ring 2 points outside the button, its corners following the button's radius, with the gap left clear so whatever is behind the button shows through and nothing is filled under it. It is an absolutely placed child of the control (`src/focus.rs`) and takes no layout space; the control does not clip its own content, so its own clipping cannot cut the ring, while a scrolling or clipping ancestor still does. Hover never uses this colour or width on an edge. Space or Enter presses it. A click acts without leaving focus on the button: a focused text or number field gives up focus (and commits) to the nearest focus home (the dialog, or the app's root when the app marks it), and focus that was already on the button's dialog or the app's root stays there. A button can shrink in a tight row when the caller lets it; the ring does not stop it.

### Icon button (kit: `widgets::icon_button`, the `glyph` module)

A 36 x 28 button (`widgets::ICON_BUTTON_WIDTH` by `space::CONTROL_HEIGHT`), the height of every other control, painted by the kit with one Phosphor glyph at 17 (`text::ICON`) centred in it. It is unboxed at rest, so a toolbar reads as a row of glyphs rather than tiles: no fill and no edge, glyph in `text`; hover fills `control_hover` with `text_strong`, the quiet button's hover; pressed `control_active`; disabled 0.5 opacity; radius 24 (`radius::BUTTON`). The glyph takes the button's text colour unless a colour is passed (Audio Recorder passes `danger` for record, `danger_text` for a muted track, `accent` for solo and snapping, `success` for the track that is playing alone). It has no label, so the caller always attaches a tooltip naming the action and its key, and the label through `labelled` (the button already carries role button). `glyph` holds the codepoints in use; add one there when a new icon is needed. Disk Cleanup uses no icon buttons.

### Spinner (kit: `spinner::spinner`)

Shows that work of unknown length is running. A 2-point arc on a circle of the given size less 1 point on each side, rotating once a second while its sweep breathes up to 240 degrees, in the colour the caller passes; the caller supplies the seconds clock and keeps requesting frames while it shows. Start's status slot uses it at 14 in `text_dim`; Disk Cleanup's scan still draws its own copy (14, `text`) until it moves to a kit release that has it.

### Divider (kit: `widgets::divider`)

A 1 x 18 (`widgets::DIVIDER_HEIGHT`) vertical rule in `line` that separates groups of icon buttons in a toolbar row. The row's gap provides the space around it.

### Tooltip (kit: `widgets::tip`, `Tip`, `tip_surface`)

One look for every tooltip in the kit: `tip(text)` (used by buttons, icon buttons, rail items, column headers and rows, table cells and window buttons) and the graph hover boxes all draw `tip_surface()`: `panel` fill, 1 px `line` edge, radius 8 (`radius::TIP`), the level 2 shadow, 8 by 4 padding (`space::ITEM_X`, `widgets::TIP_PAD_Y`), body text in `text`, on one line.

### Radio (kit: `dialog::radio`, `radio_enabled`, `radio_group`, `on_select`)

The checkbox's row with a round mark: a 14-point `raised` circle with a 1 px `text_dim` edge, holding a 6-point `text_strong` dot when chosen, label in `text`; hovering the row fills the mark `raised_hover` and brightens the label, and pressing it fills the mark `select`. `radio_enabled(.., false)` draws it disabled: 0.5 opacity, no hover or press, not a Tab stop, and clicks do not reach it. Role radio button, toggled state follows the dot. The caller keeps which option is chosen and handles the choice with `on_select`, which a click, Space and the arrow keys all reach.

`radio_group` wraps the radios of one choice (role radio group, with the caller's label). Each radio is a Tab stop with the button's focus ring around it. Up / Left and Down / Right move to the previous and next radio of the same group and select it, as Windows and WAI-ARIA do, wrapping at the group's ends. Space selects the focused radio; Enter does not, so it still reaches the dialog's default button. A radio keeps its own focus while it is selected, so a choice never moves focus out of a dialog; a dialog's initial focus therefore never sits on whichever radio is chosen.

### Text field (kit: `text_field::TextField`, `text_field::bind_keys`)

A single-line field, `space::CONTROL_HEIGHT` high and as wide as its parent: `control` fill, radius 12 (`radius::FIELD`), 8 horizontal padding, body text in `text` on an 18 line (`text::LINE_BODY`), placeholder in `text_dim`, and a 1 px `control_line` edge at rest. While focused it has a 1 px `accent` edge, the inset glow (section 5) and a 1-point caret in `text_strong`; the selection is filled with `select`. Typing and IME composition (the composing text is underlined), Left / Right / Home / End with Shift to select, Ctrl+Left / Ctrl+Right (Alt on macOS) to move the caret by word and Ctrl+Shift+Left / Ctrl+Shift+Right (Alt+Shift) to extend the selection by word, Backspace, Delete, Ctrl+Backspace / Ctrl+Delete (Alt on macOS) to delete to the previous / next word start (a selection is deleted instead), select all, copy, cut and paste (line breaks become spaces), click and drag to select. Double-click selects the word, or the whitespace or punctuation run, under the pointer, and dragging after it extends the selection by words; triple-click selects all. Undo is Ctrl+Z (Cmd+Z), redo is Ctrl+Y or Ctrl+Shift+Z (Cmd+Y or Cmd+Shift+Z), each step restoring text, caret and selection and reporting Changed. Consecutive typing is one step that ends at whitespace following a non-space character or after a short pause; a run of Backspace presses, or of Delete presses, that continues where the last one left the caret is likewise one step; any caret move or selection change, including a click, breaks the current run even if the caret lands where it was, and switching between typing and deleting starts a new step. A paste, cut, word delete, deleting a selection or IME commit is a step of its own, and Undo and Redo do nothing during IME composition. History is bounded (see `src/text_field_history.rs`) and is cleared when the owner calls `set_text`. An app-level Cmd+Y on macOS does not fire while a field is focused. A right-click focuses the field, keeps its selection and opens a kit context menu (Shift+F10 or the Menu key opens the same menu under the caret) (`src/text_field_menu.rs`): Undo, Redo, Cut, Copy, Paste, Delete and Select all with their shortcuts, each disabled when it would do nothing (no history step, no selection, no clipboard text, everything already selected); the right-click does not reach the app underneath. Word movement follows the Windows edit control: characters are word (letters, digits, `_`), whitespace or other punctuation, and a word is a run of one class excluding whitespace. Next word skips the rest of the current run and the whitespace after it and stops at the next run or the end; previous word skips whitespace backwards, then the run before it, and stops at its start or the start of the text. Words are measured in grapheme clusters, each classified by its first character, so word movement never stops inside a cluster. macOS uses the same word rule as Windows (start of next word). Word movement starts from the caret end of the selection and collapses it. Text wider than the field scrolls to keep the caret in view. Enter and Escape are reported to the owner, which decides what they mean. Role text input with the caller's label, value and placeholder.

Bare (`TextField::bare()`): the same field with no fill, edge, shadow, radius or horizontal padding, for a surface that frames the field itself; Start's search bar uses it.

Disabled (`TextField::disabled(true)` or `set_disabled`): 0.5 opacity, no hover, no I-beam, mouse presses do nothing, not a Tab stop, no editing keys or typed input, `focus()` does nothing, and a field that holds focus when it is disabled hands it to the nearest focus home (or blurs when there is none).

Focus and keys: the field is a Tab stop. While focused, from the keyboard or a click, it shows the `accent` edge and inset glow described above; they do not wait for keyboard input, because the field is where typing goes. Tab and Shift+Tab are not bound inside the field; they reach the dialog or app around it. A click on a kit control blurs the field when a focus home handles it.

### Number field (kit: `number_field::NumberField`)

At rest it shows the caller's formatting of the value in a control-sized box (`control`, radius 12 (`radius::FIELD`), 8 horizontal padding, `text`, 1 px `control_line` edge) with a horizontal-resize cursor; hover fills `control_hover` with `text_strong`; pressed fills `raised_hover`; during a drag it fills `control_hover` with an `accent` edge. Disabled (`NumberField::disabled(true, cx)` or `set_disabled`, both of which disable its text field too): 0.5 opacity, no hover, no scrubbing or editing, not a Tab stop; disabling it mid-scrub ends the edit, and disabling it mid-edit ends the edit without committing the typed text. Dragging sideways more than 3 points (`DRAG_THRESHOLD`) scrubs the value at the caller's units per point, clamped to its range. A click without a drag turns it into a text field holding the formatted value, all selected; Enter or leaving the field parses it and commits, Escape or unparsable text keeps the old value. A scrub or an edit is bracketed by edit-started and edit-ended events, so an app can make it one undo step. Role spin button with the value and range.

Focus and keys: at rest the field is a Tab stop and shows the kit focus ring, at `radius::FIELD`, when focused from the keyboard. Enter starts editing with the value selected; typing a digit, minus or point starts editing with that character in place of the value. Leaving the edit returns focus to the field at rest when the edit began there, and otherwise to where focus was before. Pressing the field with the mouse does not focus it at rest: focus moves to the nearest focus home, so another field being edited blurs and commits first. While the field is editing, a mouse press anywhere outside it commits the edit at once, before the pressed control acts, so a quick click on Play uses the new value; a keyboard focus change commits on blur. An edit commits once.

### Context menu (kit: `menu::ContextMenu`, `menu::MenuItem`)

A menu opened at the pointer by a right-click, or at the caret or row by Shift+F10 or the Menu key, kept inside the window with a 6 margin (`space::MENU_MARGIN`). Panel: `panel` fill, 1 px `line` edge, radius 16 (`radius::MENU`), padding 6, the level 3 shadow in both modes, at least 180 wide (`MENU_MIN_WIDTH`), rows 2 apart, and at most the window's height less the margin on both sides; a longer menu scrolls inside the panel (wheel, and the keyboard highlight is scrolled into view). Rows are control height with 8 horizontal padding and radius 8, label in `text`, cut with an ellipsis past 320 (`menu::LABEL_MAX_WIDTH`); the highlighted row, and the row whose submenu is open, fill `raised_hover` with `text_strong`, and a pressed row fills `select`. Submenus are drawn above their parent panel. Hover and the keyboard share one highlight, and moving the pointer over a row takes it over. A disabled row is at 0.5 opacity and does nothing. A separator is a 1-point `line` rule. A row with a submenu ends in a `text_dim` chevron; hovering or clicking it opens the submenu beside the row, its first row level with it, while the highlight stays on the row, so Right still enters it; hovering another row closes it. Shortcut hint (optional, `MenuItem::shortcut(keys)`): the item's keys in `text_dim`, right-aligned, at least 24 after the label (`space::MENU_SHORTCUT_GAP`); the keys are never cut. Choosing an item closes the menu and then runs the item. A left or middle click outside closes it without acting; the menu hides on the press and closes on the release, and neither reaches the app, so a closing click never triggers an app's mouse-up handler. A right-click outside also closes it and still reaches the app underneath, so the app's own right-click opens a new menu in one gesture. Pointer hover and the scroll wheel are not blocked: the app under an open menu still shows hover and scrolls. Keys: Up and Down move the highlight, wrapping and skipping separators and disabled rows; Home and End go to the first and last enabled row; Enter and Space choose it, and on a submenu row open the submenu with its first row highlighted, as Right does; Left or Escape in a submenu closes only that level and returns to the parent row, and Escape in the top level closes the menu; Tab and Shift+Tab close the whole menu, any open submenu included; a typed character jumps to the next row whose label starts with it. A menu opened while the last input was the keyboard (Shift+F10, the Menu key) highlights its first enabled row; a menu opened by the pointer highlights nothing until a key is pressed. The menu takes keyboard focus while open and hands it back when it closes. Roles menu and menu item; a submenu row reports whether it is expanded.

Check mark (optional, `MenuItem::checked(on)`): when any item of a panel has a check state, every row of that panel reserves a 16-point slot (`icons::ICON_BOX`) 6 left of its label (`CHECK_GAP`), so labels stay aligned; when on, the slot holds a painted tick (`icons::check`, 1.6-point `stroke::MARK`) in `text_strong`, and the row reports toggled on. A panel with no check states keeps its labels at the row's padding. Task Manager marks the current update speed this way.

### Tree table (kit: `table::header_row`, `header_cell` with `HeaderCell`, `tree_row` / `tree_row_tinted` / `tree_row_marked` with `TreeRow` and `RowMark`, `Cell`, `Disclosure`, `section_row` with `SectionRow`, `note_row`)

A header and rows with several columns: one indented, disclosable name column that takes the rest of the width (at least 240, `NAME_MIN_WIDTH`) and right-aligned numeric columns at the caller's widths. Sizes follow the column component: header 34 and rows 26 (`columns::HEADER_HEIGHT`, `ROW_HEIGHT`), rows inset 6 horizontally and 1 vertically, radius 3. Every cell has 8 horizontal padding (`CELL_PAD_X`). The caller lays rows out with gpui's `uniform_list` when every row is a tree row, or with gpui's `list` when section rows (30 high) are mixed in, so only rows in view are built, and attaches the click and sort listeners.

- Header: `panel`, 1 px `line` under it, cells as wide as the row cells below. Each cell holds its label in strong 13.5 on a 16 line and, under it, the column total in `text_dim` 11.5 on a 14 line; numeric totals keep their unit in the column's unit slot, so it sits above the units of the rows. The active sort column shows ↓ or ↑ in regular `text_dim` 4 after the label. Hover fills the cell with `raised`, pressed `select`; role button with the caller's label.
- Row anatomy, left to right: name cell indented 16 per level (`INDENT`), a 16-point chevron (pointing right when collapsed, down when expanded, `line_strong`, `text_strong` on the selected row; empty on leaf rows so names at one depth line up) centred in a 24-wide press target (`CHEVRON_HIT_WIDTH`) that overhangs 4 on each side, so the layout stays that of the 16-point slot; then the name truncated with an ellipsis; then each numeric cell: a `ValueUnit` (number, then the unit in the unit slot) and nothing behind it; cells show a value only, with no bars.
- Unit slot: 24 points by default (`layout::UNIT_SLOT`, the 5-point gap before the unit included); a column sets its own width with `unit_slot` on both `HeaderCell` and `Cell`, so header and row edges line up. A 0 slot drops the gap, so a unitless column's numbers end at the cell's padding, under the label. Task Manager uses 0 for PID and Started and 32 for Disk, which fits "MB/s".
- A `Cell` may carry its own `tooltip`; it shows while the pointer is over that cell. Task Manager uses it on the Started column.
- Column resize (kit, `resize_grip`, `ResizeStart`, `dragged_width`, `min_width`, `fit_width` in `src/table_resize.rs`): each fixed column has a 10-wide grip (`RESIZE_ZONE`) centred on the divider at its left edge, with the column-resize cursor, drawn over the header row and laid out from the left like the cells. The numeric columns sit right of the flexible name column, so the divider left of a column is the one that moves with the pointer: dragging it left widens that column by the pointer's travel since the press (the grip reports the press position when the drag starts; the caller keeps it with the start width) and the name column gives up the space, never going below its minimum; the caller bounds the width between the column's minimum and its own maximum. When the columns no longer fit, the caller scrolls the header and rows sideways together rather than narrowing them. Once the name column is at its minimum, widening a column grows the table past the view, so the caller shifts the horizontal scroll offset by the change in table width during the drag to keep the dragged divider under the pointer; its maximum is a generous fixed width, not what is left of the view. A column never gets narrower than its header label with the sort arrow plus its unit slot. Double-clicking the grip fits the column to the widest number among the rows the caller passes (the visible ones) and the header total. The caller keeps the widths, listens for the drag with `on_drag_move::<ColumnResize>` on the header row, and is told when a drag ends, so it saves once.
- Type-ahead (kit, `table::TypeAhead`): characters typed within about a second of each other form a prefix, and the cursor moves to the next row whose name starts with it, case-insensitive, wrapping; the first character searches from the row after the cursor, a longer prefix from the cursor itself, and repeating one letter cycles through the rows starting with it. The caller decides which rows are candidates and when keys are live.
- `tree_row_tinted` is `tree_row` with the caller's colour for the name on a resting or hovered row (`tree_row` passes `text`); the selected row keeps `text_strong`. Task Manager passes `text_dim` for a row kept only as the ancestor of a filter match.
- `tree_row_marked` is `tree_row_tinted` with the row's state given as a `RowMark` (Plain, Selected, Focused, Cursor) instead of `TreeRow::selected`, for tables with a multi-selection (see Table selection below). `tree_row` and `tree_row_tinted` draw `selected` as Focused and anything else as Plain, as before.
- Pressing the chevron toggles the row and does not select it. Role tree item, with the name as label, the selected state and, on rows with children, the expanded state.
- Section row (kit, `section_row` with `SectionRow`): heads a group of rows in the same table, such as Task Manager's pinned groups and "All processes". 30 high (`SECTION_ROW_HEIGHT`), `panel` fill with a 1 px `line` under it, inset like a tree row. Left to right: 8 padding, the 16-point chevron slot (`line_strong`, `text_strong` when selected), the name in strong 13.5 `text_strong` directly after the slot, so it starts where a depth-0 tree row's name starts, then 8 gap (`SECTION_COUNT_GAP`, the only gap in the row) and the count in 11.5 `text_dim`, or in the caller's `count_color` (Task Manager passes `danger` for "Invalid pattern", "Duplicate name", "Name too long" and "Empty name"). It has no numeric cells. It is selectable in the same single selection as tree rows; the chevron toggles it without selecting. Role tree item labelled "name, count", with the selected and expanded states.
- Note row (kit, `note_row(message, depth)`): one 26-high line of `text_dim` text at a depth's name position (the chevron slot reserved), used for an empty section ("No matching processes.") or a hint; it is not selectable and has no hover.

| State | Background | Text |
|---|---|---|
| Resting | none | `text`; numbers in the caller's colour, units `text_dim` |
| Hover | `panel` | as resting; tooltip from the caller |
| Selected (focused row) | `select` + 1 px `line_strong` outline | `text_strong`, numbers and units included |
| Selected, not focused (`RowMark::Selected`) | `select`, no outline | `text_strong`, numbers and units included |
| Focused, not selected (`RowMark::Cursor`) | none (hover `panel`) + 1 px `line_strong` outline | as resting |
| Section row, resting | `panel` | name `text_strong`, count `text_dim` |
| Section row, hover | `raised` | as resting |
| Section row, selected | `select` + 1 px `line_strong` outline | name `text_strong`, count `text_strong` unless the caller set its colour |
| Section row, focused but not selected (`section_row_marked` with `RowMark::Cursor`) | `panel` (hover `raised`) + 1 px `line_strong` outline | as resting |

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

### Navigation rail (kit: `rail::rail`, `rail_item`)

A 52-wide (`RAIL_WIDTH`) column under the title bar (in the seamless layout, under its column's own top row), full height, `panel` fill with a 1 px `line` on its right edge. Items are 43 x 41 (`RAIL_ITEM_WIDTH`, `RAIL_ITEM_HEIGHT`), radius 6, centred across the rail, the first 4 from the top (`RAIL_TOP`), 4 apart (`RAIL_ITEM_GAP`), each holding one Phosphor glyph at 17 (`text::ICON`). Resting glyph `text_dim`; hover fills `raised_hover` with a `text_strong` glyph; the current view fills `select` with a `text_strong` glyph. The rail never uses accent. Each item has a tooltip naming the view and its key ("Processes  Ctrl+1"); the rail has role tab list and each item role tab, with the view's name as label and the current view selected.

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

### Scrollbar (kit: `scrollbar::scrollbar`, `Scrollbar`, `ScrollSource`)

A Windows 11 style overlay scrollbar, used by Task Manager for every scroll area. It takes no layout room: the caller wraps the scrolling element in a container that covers exactly that element and adds `scrollbar(id, source)` as the container's last child, so it is drawn over the content's edge. The source is anything that implements `ScrollSource`; the kit implements it for gpui's `ListState` (a `list`) and `ScrollHandle` (a `div` with `overflow_y_scroll` and `track_scroll`). Vertical by default, along the right edge; `.horizontal()` puts it along the bottom edge.

Sizes and timings are constants in `ui-kit-gpui/src/scrollbar.rs`, the track's opacity is `fills().scrollbar_track` (section 3); painting, hit testing and timers are in `src/scrollbar_paint.rs`.

- Strip: a narrow band along the edge, the full length of the area; the thumb runs inside it, inset a little from each end. The pointer target is a wider hit strip along the same edge (`HIT_WIDTH`, 14, against the 8-wide drawn strip `TRACK_WIDTH`), so the bar is easier to grab than it looks.
- Thumb length is the visible share of the content times the run, with a minimum length; its position is the scroll offset over the maximum offset. A `ListState` reports only the rows it has measured or been given a height hint for, so the caller should give unmeasured rows hints (Task Manager's `src/list_sync.rs` does).
- Resting: a thin thumb in `text_dim`, centred in the strip, fully rounded, with no track. `text_dim` was chosen over `line_strong` because it reads better (5.8 on `canvas`, 5.4 on `panel`, against 3.8 for `line_strong` on `canvas`) and because `line_strong` already means the focus outline.
- Expanded, while the pointer is over the strip or the thumb is dragged: a wider thumb over a translucent `panel` track filling the strip. The thumb brightens to `text` on hover and `text_strong` while dragged. Hover is instant.
- Reveal: the bar appears on a wheel scroll over the area, on a thumb drag or track click, on a scroll offset change that came with no change in content length (keyboard scrolling), and on any pointer movement inside the area. Content growing or shrinking never reveals it, though the thumb moves to the new position. Scrolling the app does on its own, wrapped in `quietly(&source, ...)`, does not reveal it either: the bar over that source stays hidden when it next sees exactly the offset that scroll left.
- Hide: it holds for the hold time after the last reveal, then fades out (section 7). Only hovering the strip itself or an active drag keeps it fully visible; resting the pointer elsewhere in the area, or leaving the window, lets it fade. One hide timer per scrollbar is re-armed rather than restarted. Hidden entirely, with no hit area, when the content fits.
- Mouse: dragging the thumb scrolls with the thumb under the pointer, and a move with no button pressed ends a drag whose release was lost. Clicking the track pages by one viewport toward the click; holding it repeats after a delay at a steady rate until the thumb reaches the pointer, and releasing stops it. The wheel scrolls the content and passes through the strip. While the bar is visible the strip blocks clicks and hover from the content under it and shows the arrow cursor; while hidden, hovering the strip reveals the bar but clicks reach the row beneath. The thumb follows keyboard scrolling because it reads the offset every frame.
- Accessibility: role scroll bar with orientation, value the scroll offset in points, minimum 0, maximum the maximum offset, on a node covering the strip; absent when the content fits.
- `dialog::item_list_rows_scrolled` is `item_list_rows` with a caller-owned `ScrollHandle` and the scrollbar over exactly the scrolling rows, not the inset's padding.

### Key legend (kit: `widgets::key_legend`)

Two-column grid, key in `text`, meaning in `text_dim`, both small on a 16 line (`text::LINE_SMALL`), rows 3 apart and columns 14 apart (`widgets::LEGEND_ROW_GAP`, `LEGEND_COLUMN_GAP`). It lists only keys that are not already printed on a button.

### Confirmation dialog (kit: `dialog::confirm_panel`, `subtitle`, `item_list`, `item_list_rows`, `item_list_rows_scrolled`, `warning`, `checkbox`, `checkbox_enabled`, `actions`, `backdrop`, `panel`, `fade_in`; focus order and actions are a pattern in `src/dialogs.rs`)

![Confirmation](img/confirm.png)

- Checkbox: a 14-point `raised` box (radius 3, `radius::MARK`) with a 1 px `text_dim` edge and a `text_strong` tick (`icons::paint_tick`, 1.6 stroke), label in `text`; hovering the row fills the box `raised_hover` and brightens the label, pressing it fills the box `select`. `checkbox_enabled(.., false)` draws it disabled like a disabled radio. Role check box, toggled state follows the tick. The row is a Tab stop with the button's focus ring around it; Space toggles it, Enter does not (it reaches the dialog's default button), and a click toggles it without leaving focus on it.
- The modal fades in over 1/12 s (`dialog::FADE`) over a black backdrop at `fills().dialog_backdrop` (100/255 dark, 0.20 light).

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

### Diff view (kit: `diff_view::DiffView`, `PreparedDiff`, `prepare`, `DiffMode`, `Side`, `StyleSpan`, `DiffFills`, `MONO_PREFERENCE`)

![Diff view](img/diff.png)

Two texts compared line by line, side by side or unified, with word changes inside changed lines, folded unchanged stretches, text search, a change overview strip and syntax colours supplied by the caller. `DiffView` is an entity; the caller gives it the two texts (`set_texts`, `set_lines`) and sets the mode, context and search on it. Code: `src/diff_view*.rs`; the showcase page `diff` shows it on sample files. The line diff uses the `similar` crate (Myers, a two-second budget, `LINE_DIFF_BUDGET`; past it the diff is coarser, never absent).

- Off-thread use: computing the diff is the slow part, so `prepare(old, new)` (or `PreparedDiff::from_lines`) is plain data a background task can build, and `set_prepared` hands it to the view on the UI thread. `set_texts` is the two combined. Git loads a large file this way and shows a spinner meanwhile.
- Rows: 18 high (`DIFF_ROW_HEIGHT`, `text::LINE_BODY`) in the monospace family (section 4) at 12.5. Per half: a right-aligned line-number gutter in `text_dim` (as many digits as the longest text, at least 3, plus 8 padding each side), a 16-wide marker slot with "-" in `danger` or "+" in `success`, then the text with 4 of padding; tabs are 4 columns. Side by side puts removed lines left and added lines right, with a 1-point `line` divider and a filler row (`line` at 0.28 dark, 0.35 light) opposite a line the other side lacks; unified shows both gutters before one marker and text column, removed lines first. A changed line is filled with its hue at the line strength and the changed words in it at the stronger word strength (section 3), so the change is carried by fill and by the marker, not hue alone. Words are only compared for lines of at most 4,000 characters (`MAX_WORD_DIFF_CHARS`) and within a short time budget; a longer line, or a pair that shares under 30% (`MIN_SHARED`, a rewrite), shows line fill only.
- Folds: unchanged stretches of at least 4 rows (`MIN_FOLD`) beyond the context lines (3 by default, `DEFAULT_CONTEXT`, `set_context`) collapse into a row reading "Show N unchanged lines" ("Show 1 unchanged line"): `panel` at 0.6 with a 1-point `line` above and below, `text_dim`, 8 left padding; hover fills `raised` and brightens the text to `text_strong`. A click expands that fold only. `set_collapse(false)` shows everything. Changing mode or context re-folds.
- Search: `set_query` marks every case-insensitive (ASCII) match with an `accent` fill at 0.30 dark, 0.24 light, and the current one at 0.70, 0.55; `next_match` and `prev_match` step and wrap, open a fold that hides the match and scroll the row to the centre and, if it is off screen, the text sideways. `match_count` and `current_match` give the "3 of 12" the caller prints.
- Changes: `next_change` and `prev_change` jump to the next block of changed rows, centred; `counts` gives lines added and removed; `change_count` the blocks.
- Overview strip: 12 wide (`OVERVIEW_WIDTH`) on the right with a 1-point `line` edge. One mark per change block at its share of the height, at least 2 high, `danger` for removals, `success` for additions and half and half for both; search matches are 2-high `accent` marks in the middle third. A click scrolls the diff to that fraction of its length.
- Scrolling: the kit overlay scrollbars, vertical and horizontal. The wheel scrolls vertically; a horizontal wheel or Shift+wheel scrolls sideways (section 8). Only the columns in view (the viewport width in characters plus 2) are shaped for each row, and the horizontal range comes from the widest line, so a file with very long lines stays fast.
- Colour: `set_spans(side, spans)` takes one list of `StyleSpan` (byte range, colour) per line; the app maps syntax roles to colours with `theme::syntax` (section 3). Plain text is `text` on the `canvas` fill.

### Split pane (kit: `split::split`, `SplitState`, `SplitSize`)

![Split pane](img/split.png)

Two panes with a draggable divider, along either axis. The app keeps one `SplitState` per divider (`SplitState::ratio(axis, ratio, min_first, min_second)` or `fixed(axis, first_px, ..)`; it is cheap to clone and shared, so it survives the view being rebuilt) and calls `split(id, &state, first, second)` each frame. `size()` and `set_size` let the app save and restore the position. Code: `src/split.rs`; the showcase page `split` shows nested splits.

- Divider: a 1-point `line` rule (`stroke::HAIRLINE`) with a 9-point grab zone centred on it (`HIT_ZONE`), so it is easy to hit but takes no more room. Hover turns the rule `line_strong`; while dragging it is `accent`. The cursor is the column-resize cursor on a horizontal split and the row-resize cursor on a vertical one.
- Drag: the first pane follows the pointer, clamped so that neither pane goes under its minimum; no drag ghost is shown. A ratio split stores the ratio (so it follows the window as it resizes), a fixed split stores points for the first pane and the second pane takes the rest. Double-click resets to the size the state was created with.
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

Left: the result of the last action in `text_dim`. Right, with 18 spacing, left to right: freed space in `success`, totals in `text_dim`, error count in `danger` (opens the error list). While a first scan is running the bar stays empty because the centre of the screen already shows progress.

While a deletion runs, the left side shows a 160 x 4 `meter` in `success` and, 12 to its right, "Deleted 3.2 GB of 12.4 GB · 3 of 7 items" in `text`. The fraction is deleted bytes over the total size of the items at the moment the deletion started (item count when that total is zero); an item that fails adds nothing, so the bar can end short of full. Progress moves once per item: a single large folder goes from 0 to full when it finishes. The freed space on the right is hidden meanwhile. When the deletion ends and the bar has settled, the progress fades out, then the last action and freed space fade in (section 7).

### Title bar and tools row (pattern, Audio Recorder)

![Audio Recorder tracks](../../AudioRecorder/docs/img/editor.png)

Audio Recorder has two panes under the title bar: the track view and, on the right, a fixed 300-wide panel (18 padding, a 1-point `line` on its left edge) for the selected track. Actions are split by what they act on. The root view is `src/view.rs`; the panes sit between the title bar and a status bar (`panel`, a 1-point `line` above it, 14 x 5 padding, the last status message left and "3 tracks, 0:14.50" right, both dim).

- Title bar, the project (`src/ui_bar.rs`): a seamless kit `top_row` with no fill of its own, on `canvas`, with no line under it. From `leading_inset()`: `app_mark` (`glyph::MICROPHONE`, "Audio Recorder"), then, 12 further on (`PROJECT_GAP`), the project name as a one-segment `breadcrumb` (strong `text_strong`) with a dim 11.5 "unsaved" 8 after it, then, 12 further on, icon buttons 8 apart in groups divided by kit `divider`s (2 extra on each side): new, open, save | import, export the mix | undo, redo (each disabled when there is nothing to undo or redo). The button groups and the microphone part occlude the drag region, so clicks reach them. Right-aligned, 14 from each side (`TITLE_INSET`), before `window_controls(window, canvas)`: a kit `button` holding the microphone glyph (`icons::glyph` at 13.5) and, 8 after it, the name of the microphone that would record (truncated, 80 to 240 wide; `text`, or `text_dim` "No microphone"); it opens the Microphones dialog. While recording the name is the microphone in use in `danger_text`, and a 90-wide level `meter` (`success`, `danger` above 0.98) sits to its left, in bar space that was empty, so nothing else moves.
- Tools row, the timeline (`src/ui_tools.rs`): 40 high, `panel`, a 1-point `line` under it, as wide as the track view. It stays in place while recording. Its first 180 points sit over the lane headers and hold the transport, inset 10: play/stop, record/stop (glyph in `danger`), and the time in strong 13.5 in a fixed 64 slot (`text_strong`: the playhead, else the cursor; `danger_text`: the elapsed recording time). From the waveform's left edge: split into a new track, cut the selection (scissors, the same glyph a Cut has in the modification list), keep only the selection | snapping (magnet; `accent` when on, `text_dim` when off). Right-aligned, inset 10: zoom out, zoom in, fit (zoom steps by 1.5). Range actions are disabled without a selection; while recording everything but record is disabled.

Every icon button has a tooltip naming the action and its key (`tip`) and the action as its label (`labelled`). Shortcuts are gpui actions bound under the `Audio` key context in `src/keys.rs`; while a dialog is open or a text field, number field or menu holds focus they propagate instead, so the key reaches the field.

### Microphones dialog (pattern, Audio Recorder)

A dialog with 460 of content width opened from the microphone button in the title bar, built in `src/ui_dialogs.rs` like Audio Recorder's other dialogs (Rename track, New group, Export with one kit `radio` per format, Discard unsaved changes): a kit `confirm_panel` widened to the content plus `DIALOG_PAD` on each side, the body 8 under the title, kit `actions` with Cancel and a `primary_button` in `accent`, over a `backdrop` that fades in with `fade_in` and cancels on click; Escape cancels too. Rename and New group hold a kit `TextField`, made when the dialog opens, focused with its text selected; Enter confirms. One dim line explains the order, then one row per known microphone in priority order: a kit `checkbox` (no visible label; labelled "Use name", tooltip "Use this microphone"), "1. name" (truncated, 330 wide) over a dim 11.5 state ("recording", "connected", "not connected"), then caret-up and caret-down icon buttons. Name colour: `danger_text` while it is the one recording, `text` when connected and enabled, `text_dim` otherwise. Microphones seen once stay in the list when unplugged, so the order survives. A Close button ends it.

### Track view (pattern, Audio Recorder)

The track view is `src/ui_wave.rs` (lanes and their painting), `src/ui_nav.rs` (ruler, scrollbar, wheel, snapping) and `src/ui_gesture.rs` (pointer drags, tracked through window mouse listeners while a press lasts); menus are kit `ContextMenu`s built in `src/ui_side.rs`. Each lane's body and wave are painted on a gpui `canvas`, one 1-point quad per pixel column. The view measures its own bounds each frame, and fitting divides the project length plus 5% by the measured width.

- A 22-high ruler over the lanes, under the tools row (6-high ticks `line_strong`, labels dim 11.5 at 3 right of the tick, step chosen so ticks are at least 90 apart; a label that would be cut off by the right edge is not drawn). Time runs left to right for the whole project; all lanes share it. The ruler is a grab handle: dragging it pans, clicking it places the cursor.
- A 14-high horizontal scrollbar under the lanes, aligned with the ruler: `panel` track, thumb `raised_hover` (`line_strong` when hovered or dragged), radius 4, at least 24 wide, sized to the visible share of the project plus 10%. Dragging the thumb pans; clicking the track centres the thumb there.
- Snapping: moving a track snaps its start or end, and a selection snaps its edges, to 0:00, the cursor, other tracks' starts and ends, and every cut, within 8 points. A 1-point `accent` guide line spans the ruler and lanes at the snap point while it holds. Alt bypasses snapping.
- Lanes are listed by group, groups in project order. Each group starts with a 26-high row (`panel`, a 1-point `line` under it): the group name strong 13.5 at inset 10, then the track count ("3 tracks") dim 11.5. Right-click offers "New group...". Up and Down move the selection in this order. There is no separate track list.
- One lane per track, 96 high with a 2-point gap. On the left a 180-wide header (`panel`, `select` when the track is selected), its content centred vertically and inset 10: the name strong 13.5 (truncated) with the length right-aligned in 11.5 (`text_dim`, `text` on the selected lane), and under it play only this track (turning into a stop glyph in `success` while that track plays alone; starts at the cursor when it is inside the track, else at the track's start; clicking a lane while it plays keeps playing that track alone from there), mute (speaker; muted glyph in `danger_text`) and solo (headphones; `accent` when on) icon buttons. Right-click opens the track menu; double-click renames.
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

Start's `src/theme.rs` keeps only its layout values and installs `suite::THEME`; `src/appearance.rs` applies the suite appearance and keeps the watch running, and the popup and the Settings window each keep a `frame::follow`. The popup is `src/launcher.rs` (frame), `src/launcher_frame.rs` (search bar, footer, highlight, motion) and `src/launcher_results.rs` (list, ranking, scrolling). It is a 680 x 440 pop-up window with no title bar, `canvas` fill, body 13.5, and the kit's `window_edges` outline. It hides on Escape, on losing activation and after a launch. Its content fades in and rises each time it is shown, and the selection highlight glides (section 7). Top to bottom:

- Search bar: 56 high on `suite::glow()` with a 1-point `line` under it and 8 side padding, holding a 36-high pill (radius 24, 1-point `line` edge, `suite::glow_field()` fill) whose parts line up with the rows': a magnifying glass glyph (16, `icon_dim`) centred in a 20 x 20 slot, then, 10 later, a bare kit `TextField` (placeholder "Search apps and commands", label "Search") that fills the width. It holds focus whenever the popup is shown and no dialog is open.
- Result list: fills the rest, 6 vertical padding (`launcher_frame::LIST_PAD_Y`), scrolls with the kit overlay `scrollbar`. At most 60 matches, plus the built-in entries "Path" (folder glyph), "Environment variables" (list glyph), "Start Settings" (all three tag "Start", gear glyph for Settings) and "Create command..." (tag "Command", plus glyph); the first two open the environment variables window. The selected row is scrolled into view without showing the scrollbar (`quietly`). An empty query lists "Create command..." with the ranked items.
- Footer: 36 high, `panel` fill, 1-point `line` above, 18 left and right padding (`result_row::CONTENT_X`), small text 11.5. Left, truncated: "N results" / "1 result" / "No matches." / "Indexing apps..." in `text_dim`, or a failure note in `danger_text`. Right, `text_dim`: a kit `keycap` "Enter" 6 before "Open", then, 14 later, a `keycap` "Esc" 6 before "Close".

### Result row (pattern, Start)

`src/result_row.rs`. A row is 36 high with 6 x 1 outer inset (`space::ROW_INSET_X`, `ROW_INSET_Y`) around an inner box: 12 side padding, 10 between parts, radius 8 (`radius::ROW`), no border. Left to right:

- Icon slot: 20 x 20 (`icons::SIZE_PX`), content centred. A Windows shell icon or a brand image fills it; a glyph (16) stands in when there is none (plus, gear, app window), in `icon_dim`, `icon` when selected.
- Name: fills the width, truncated, `text`, `text_strong` when selected.
- Status slot, only on a status line (a user command whose kind is Status), 10 from the name and at most 240 wide, right-aligned: the kit spinner (14, `text_dim`) while its command runs, then the result in small 11.5, truncated, in the name's colour, or an error in `danger_text`; the result or error fades in (section 7). A status line runs when its row appears in the results, once per showing of the popup; Enter on its row runs it again and keeps the popup open. Hiding the popup stops every run still going.
- Kind tag on the right, small 11.5, 16 from the name: "App", "URL", "Command", "Status" or "Start", `text_dim`, `text` when selected. NoBS apps have an empty tag.
- NoBS mark in place of the tag, for the suite's own apps: a 15 x 15 brand image 16 from the name. An app whose executable is not built yet also gets "build" (small 11.5, `text_dim`) 6 to the left of the mark.

| State | Row |
|---|---|
| Resting | no fill |
| Hover | `panel` fill |
| Selected | no fill of its own; the list draws one `select` bar (radius 8, the inner box's size) behind the rows at the selected row |

The bar glides when the selection moves by one row and jumps otherwise: on a wrap, Home, End, a click or a new result list (section 7). Selection is the only highlight; hover never moves it. Click runs the row. Right-click on a user-made command opens the row menu (`src/launcher_menu.rs`), a kit `ContextMenu` with "Edit..." and "Delete" at the pointer; apps and built-in entries have none.

### Command dialog (pattern, Start)

`src/command_dialog_view.rs`, used by the launcher and the Settings page through the same host trait. A kit `confirm_panel` titled "Create command" or "Edit command", 460 of content width plus `DIALOG_PAD` (24) on each side, over a `backdrop` that fades in (`fade_in`) and cancels on click. Body 16 under the title, fields 12 apart. Each field has a dim 11.5 caption 4 above it: "Name" (kit `TextField`), "Kind" (a kit `radio_group`, choices 16 apart), then the target field captioned for the kind with a dim 11.5 hint 6 below it. The kinds are URL, Program, Shell and Status; Status adds a "Display" field under the command line, the text the row shows, with `{path}` placeholders filled from the command's JSON output and its own hint. An error shows below the fields in `danger_text`. Actions: Cancel and a `primary_button` in `accent`, "Create" or "Save". Name has focus on open; Enter accepts and Escape cancels through the kit `DialogFocus`.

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

### Git window layout (pattern, Git)

App code is `Git/src/ui/` (`layout.rs` frame, `shell.rs` state and split sizes). NoBS Git is a read-only branch viewer and comparer. The body is three kit split panes (`split::split`), each with its own `SplitState`. Left, the branch tree on `panel`, a fixed 340 (minimum 200; the right side keeps at least 420). Right, a view row over the centre. In the Log view the centre is the log over a bottom split of the commit details and the file diff (vertical, 0.58 to the log, minimums 140 and 160; the bottom is horizontal, 0.38 to the details, minimums 260 each). In the Compare view the centre is the compare view (below). With no repository open the body is a 520-wide note "No repository open" (heading 20, `text_strong`), an error in `danger_text` if opening failed, and a "Choose folder..." `button`.

- View row: `panel` fill, 1-point `line` under it, 8 padding and 8 between parts. When two branches are chosen it starts with the Log / Compare toggle: two kit `quiet_button`s 2 apart, the current one filled `select` with `text_strong` text, labelled "Log" and "Compare a ↔ b" (short ref names). In the Log view a kit `TextField` filter (320 wide, shrinking to 160) follows. At the right: the scope label in `text_dim` ("All branches", "Branch name") and a "Refresh" `quiet_button` (tooltip "Reload branches and history (F5)").
- Status bar: the kit's status bar pattern (14 x 5 padding, 18 apart).

### Branch tree (pattern, Git)

`branches.rs` (tree model), `branches_view.rs`. The top has a filter field (kit `TextField`) and, only while exactly two branches are selected, an outlined "Compare" `button` beside it. Below, kit tree rows (`table::tree_row_marked`) in three sections, Local, Remote and Tags (empty ones left out), with an "All branches" row first while no filter is typed; folders come from the `/` in branch names and open and close with the disclosure triangle. A filter keeps the rows whose name contains the text, case-insensitive, and every folder on the way open. Row text is `text`; the current branch is `accent`; sections and "All branches" are `text_strong`.

- Tracking info: a 72-wide cell at the right of a branch that has an upstream, reading "↑2 ↓1" (ahead, behind), nothing when level, and "gone" in `text_dim` when the upstream no longer exists. The row's tooltip spells it out ("Tracks origin/x: 2 ahead, 1 behind"; "Current branch").
- Mouse and keys: a click opens that branch's history in the Log view; Ctrl-click toggles and Shift-click extends the selection over branches (the kit `selection::Selection`); double-click on a folder opens or closes it; right-click opens a kit `ContextMenu` of branch actions at the pointer (Shift+F10 or the Menu key, at the mouse position). Keys are in section 8.

### Log row (pattern, Git)

`log_view.rs`. A kit `header_row` (Subject, Author 160, Date 130, Hash 84; strong, `text_strong`, 8 cell padding) over 26-high rows (`columns::ROW_HEIGHT`, 6 x 1 outer inset, radius 8 inner box). Left to right: the commit graph (kit `commit_graph_row`, 8 left padding, hidden while a filter is on), the subject with ref pills before it (8 padding, 4 between), then author and date in `text_dim` and the short hash in the monospace face at 12.5. Selected: `select` fill and every cell `text_strong`; hover `panel`; the 1-point `line_strong` outline appears only while the log pane has keyboard focus. The filter marks its matches in the subject, author and hash with an `accent` fill at 0.38.

- Ref pill: a small 11.5 `text_strong` label, 6 side padding, radius 4 (`radius::MARK`), filled with its hue at `fills().graph_fill` (0.20 dark, 0.28 light): `accent` for the checked-out branch (HEAD), `success` for a local branch, `line_strong` for a remote branch, `text_dim` for a tag or other ref. The name is always printed, so hue is never the only signal.
- Empty: "No commits on this branch yet." or, with a filter, "No commits match the filter."

### Commit details pane (pattern, Git)

`details_view.rs`. Left of the diff, below the log. A message block (12 padding, 8 between lines, at most 240 high, scrolls with the kit scrollbar): the subject strong in `text_strong`, the body in `text`, then small 11.5 label and value lines in `text`, labels `text_dim`: Commit (full hash), Author (name, email, date), Committer only when it differs, and Parent or Parents (short hashes). Under a 1-point `line`, "Changed files · N" strong in `text_strong`, then 26-high file rows (selected `select`, hover `panel`, focus outline as in the log): a status letter in an 18-wide cell in monospace 12.5, coloured `success` for added, `danger_text` for deleted, `accent` for renamed or copied and `text_dim` otherwise; the file name in `text`, its folder in `text_dim` truncated, and for a rename "from old path" in `text_dim`. Empty, loading and failure notes are kit `empty_note`s ("Select a commit to see its message and changed files."; a failure in `danger_text`). Selecting a file shows its diff in the diff pane to the right.

### Compare view (pattern, Git)

`compare/mod.rs` (frame), `header.rs`, `commits.rs`, `commit_rows.rs`, `files.rs`, `tree.rs`. Opened from "Compare" in the branch tree, on `canvas`; with no pair chosen it says "Pick two branches to compare." Top to bottom the compare header, then a vertical split (0.34 to the top, minimums 120 and 200) of the commit lists over a horizontal split (380 fixed, minimums 220 and 360) of the file tree and the file diff.

- Header: `panel` fill, 1-point `line` under it, 12 x 6 padding, 8 between. The title "a ↔ b" in section type 16, strong, `text_strong`; the fork point in `text_dim` ("forked at 1a2b3c4", or "no common ancestor"); the kit spinner (14, `text_dim`) while it loads. At the right the mode toggle, two buttons, the current mode an outlined `button` and the other a `quiet_button`: "Changes on b since it forked" (`a...b`) and "b versus a now" (`a..b`), each with a tooltip saying what is compared. With no common ancestor the first is disabled and its tooltip says why.
- Commit lists: a bar holds a kit `TextField` that finds commits whose changes add or remove the text, and a `quiet_button` switching "Exact text" and "Regular expression"; while a query is active one list "Commits that change “text” (N)" replaces the two lists "Only in a (N)" and "Only in b (N)" (side by side, 0.5, minimums 200). Each has a 30-high strong heading with a 1-point `line` under it and kit scrollbar. A row is 26 high (hash 7 characters in the monospace face, 64 wide, `text_dim`; subject; author 140 wide in `text_dim`), selected `select`, hover `panel`. A commit with an equivalent on the other side (same change, cherry-picked) shows "=" before its hash at 0.5 opacity with a tooltip saying so. Past the list limit the heading reads "(first N shown)". An empty side says "b contains every commit of a.".
- Clicking a commit replaces the file tree with that commit's files (the details pane's file rows, 36-wide status cell) and shows the chosen file's diff; Left returns to the list.
- File tree, grouped by conflict: two kit `section_row`s, "Would conflict" with its count in `danger` and "Changed files", each opened and closed with its disclosure; folders (`tree_row_tinted`, `text`) nest by path; a file row has a 36-wide status cell with the status letter ("A", "M", "D", "R"), the row tinted by status: `success` for added, `text_dim` for deleted, `text` otherwise, and `danger_text` for a conflicting file, whose letter is prefixed with "!" ("!M"), so a conflict is marked by text and by section as well as colour. Tooltips name the status ("modified, would conflict").
- Conflict bar: above the diff while a conflicting file is selected (and no commit is being inspected): 1-point `line` under it, `danger` at 0.12 over the surface, 12 x 6 padding. "Would conflict (kind)" strong in `danger_text`, the git message truncated in `text` (full text in a tooltip), then, when git gave the three stages, "Base → a" and "Base → b" buttons that pick which side's change the diff shows (the chosen one an outlined `button`, the other a `quiet_button`). The diff header's caption then reads "base → a" or "base → b".

### File diff header (pattern, Git)

`compare/diff_header.rs`, over a kit diff view. Height `CONTROL_HEIGHT` + 2 x `ITEM_Y`, `panel` fill, 1-point `line` under it, 12 side padding, 8 between. The title, "old → new" for a rename, in `text_strong` medium weight, truncated, with a `text_dim` caption after it (the base side, "would conflict"). Then the counts, "+N" in `success` and "−N" in `danger_text`; a kit `TextField` find field (180 wide, shrinking to 72, placeholder and label "Find in diff") with its result beside it in small `text_dim` ("3 of 12", "12 found", "No matches"); two `icon_button`s, caret up "Previous change" and caret down "Next change", with tooltips; and a `quiet_button` switching "Unified" and "Side by side". A file over 5 MB (`MAX_BYTES`) is not diffed and the pane says "This file is larger than 5 MB, so its changes are not shown."; a loading file shows the kit spinner (14, `text_dim`). Syntax colours come from the app's highlighter (`Git/src/syntax`) as `theme::syntax` roles.

### Layout inspector (kit: `inspect` registry; overlay in `src/devtools.rs` as a pattern)

A development overlay, drawn above everything. It is not the app's right-hand inspector panel. F12 cycles off, structure, issues. The kit offers only the registry: `InspectExt::inspect_as("name")` (or `inspect::named`) wraps an element and records its bounds, clip, depth and parent during prepaint; `inspect::mark(window, cx, "name", bounds)` records a region painted by hand; `inspect::entries(cx)` returns the frame's list. `src/devtools.rs` draws the views from that list.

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
| Status result (Start) | A status line's command finishes | Its result or error fades in where the spinner was | 200 ms |
| Dialog | Open, close | Modal fades in (`dialog::FADE`) | 1/12 s |
| Scrollbar hides | 1 s (`scrollbar::HOLD`) after the last reveal; hovering the strip or dragging the thumb holds it; leaving the scroll area does nothing by itself | Thumb (and track, if expanded) fades out; appearing, widening and narrowing are instant | 150 ms (`scrollbar::FADE`) |

A history graph has no motion: a new sample is data, so the graph steps left by one sample without a tween.

Rules: nothing loops except the kit spinner, and only while work it stands for is running; hover is instant; an animation never delays input (keys are handled on the frame they arrive).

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

Git (key context `NoBSGit`, `Git/src/ui/keys.rs`; the filter fields keep their own keys while focused):

| Key | Action |
|---|---|
| Up / Down | Previous / next row in the focused pane: branch, commit, changed file, or in the Compare view the file tree or commit list |
| Home / End | First / last row |
| PageUp / PageDown | One page up / down |
| Right | Branch tree and file tree: open a folder or section, else move to its first child; commit list: show that commit's files |
| Left | Close a folder or section, else move to its parent; in a commit's files, back to the commit list |
| Enter | Branch tree: show that branch's history; file tree: open or close a folder, or show a file's diff; log: move focus to the changed files; commit list: show its files |
| Shift+F10, Menu | Open the context menu of the focused branch |
| Ctrl+F | Focus and select the filter of the branch tree, or of the log |
| Escape | Clear the branch filter when it has text and the tree has focus; else leave the Compare view for the log; else clear the log filter; else reduce a multiple branch selection to the focused branch |
| Down | In a filter field: move focus to its list |
| F6 / Shift+F6, Tab / Shift+Tab | Next / previous pane: branches, log (or the compare view), changed files (Log view only) |
| F5 | Reload branches and history, anywhere in the window |

Mouse: a click selects and focuses the pane; Ctrl-click and Shift-click on branches build a selection (two branches enable "Compare"); right-click on a branch opens its menu; a click on a folder's triangle opens or closes it, and so does a double-click on its row; the wheel scrolls the list under the pointer.

Diff view (kit; it binds no keys, the app steps it with `next_change`, `prev_change`, `next_match` and `prev_match`): the wheel scrolls vertically; Shift+wheel, or a horizontal wheel, scrolls sideways (the text only, the gutters stay); the scrollbars drag as everywhere; clicking a "Show N unchanged lines" row expands that fold; clicking the overview strip jumps to that place. Split pane (kit): dragging the divider (a 9-point zone around the 1-point rule) resizes the panes up to their minimums; double-clicking it restores the default size.

Kit controls, in every app built on the kit:

| Key | Where | Action |
|---|---|---|
| Tab / Shift+Tab | A focused kit control or field, a kit dialog, or an app root that opts in with `tab_order` | Next / previous Tab stop; inside a kit dialog the cycle stays in the dialog |
| Space / Enter | A focused button or rail item | Press it |
| Space | A focused checkbox or radio | Toggle the checkbox, select the radio |
| Up / Left, Down / Right | A focused radio | Move to the previous / next radio of its group and select it |
| Up / Down | A focused rail item | Move focus to the previous / next item |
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
- Tab order and the focus ring are met for kit controls inside kit dialogs. App main windows own their keys: a kit control there is a Tab stop and shows the ring, but Tab only moves between stops where the app opts in (`tab_order` is available for its root). There is no Tab order through rows.
- Motion ignores the operating system's reduce-motion setting.
- A disabled primary button's label at 0.5 opacity over `panel` measures 3.05 / 2.25 (`accent` / `danger`) in dark and 2.09 / 2.52 in light. WCAG exempts disabled controls, but in light it reads noticeably weaker.
- Rows are 26 points high, below the 44-point touch guideline; the design assumes mouse and keyboard.

## 11. Using it in another project

There is one kit, `ui-kit-gpui` (gpui), in the Core repository (`D:\m\TheApp\Core`), used by Disk Cleanup, Audio Recorder, Task Manager, Start and Git; it is the member of Core's workspace, and every app depends on it by git tag on `NoBS-OS/core` with the same gpui and gpui_platform rev. This settles the former open question "one kit or two": Audio Recorder was ported from the egui kit to gpui on 2026-11-13 and the egui kit was retired, so the shared values (sections 3 to 5) live in this one crate and cannot drift between kits.

What is in the kit:

- `theme`: `Palette` (the seventeen roles of section 3, `PartialEq`), `Theme { dark, light, body_preference }` and `Theme::dark_only(palette, body_preference)`, `Mode` (`Mode::dark(palette)` / `Mode::light(palette)`: a palette with that mode's `Fills`, `SeriesColors` and `kind`), `Fills` (`DARK`, `LIGHT`), `SeriesColors` (`DARK`, `LIGHT`, `color(i)`, `other`), `ModeKind` (`Dark`, `Light`), `Appearance` (`System`, `Light`, `Dark`), `install(cx, theme)`, `set_appearance(appearance, cx)` (refreshes every window when the mode changes), `follow_system(window, cx)` (a subscription that tracks the OS setting while the appearance is `System`), `appearance()` (`Dark` until `set_appearance` is called, although `Appearance::default()` is `System`), `mode()` (the active `Mode`'s `kind`, so `Dark` for both modes of `dark_only`), `palette()`, `fills()`, `series()` (all of the active mode), `hex`; the scales `text::*` (sizes and the `LINE_BODY` / `LINE_SMALL` line heights), `space::*`, `radius::*`, `stroke::*`, `layout::UNIT_SLOT`, `REGULAR` / `STRONG` weights, `DISABLED_ALPHA`; `fonts(cx)` (the chosen body family and the Phosphor family), `tint`, `lerp`, `split_size`, `size_color`, and the measured body font metrics (`body_metrics`, `baseline_from_top`).
- `suite`: the suite palette pair every NoBS app installs (section 3), `DARK` and `LIGHT` (`Palette`s), `BODY_PREFERENCE` (`.SystemUIFont` on macOS; Bahnschrift, then Segoe UI elsewhere) and `THEME` (the `Theme` built from them).
- `widgets`: `meter`, `ruled_meter` (`RULE_HEIGHT`, `RULE_GAP`), `keycap` and `keycaps` (`KEYCAP_PAD_X`, `KEYCAP_GAP`), `ValueUnit`, `UNIT_GAP`, `big_value`, `big_value_gap`, `primary_button`, `button`, `shortcut_button`, `quiet_button`, `quiet_glyph_button`, `icon_button`, `divider`, `tip` (tooltip view `Tip`) and `tip_surface` (the tooltip look), `labelled` / `labelled_as` (role and label), `key_legend`, `METER_MIN_FILL`, `TIP_PAD_Y`, `LEGEND_ROW_GAP`, `LEGEND_COLUMN_GAP`, `pressed_fill` (the fill a pressed button takes from its resting fill and text colour).
- `glyph`: the Phosphor codepoints in use, as `char`s for `icon_button`, `quiet_glyph_button` and `icons::glyph` (`SHIELD` U+E40A and `CHART_LINE` U+E154 added for Task Manager).
- `graph`: the history graph, `history_graph`, `mini_graph`, `HistoryGraph`, `Series`, `Scale`, `nice_top`, and its metrics.
- `stacked`: the stacked-area graph, `stacked_graph`, `StackedGraph`, `Band`, `StackedProbe`.
- `categorical`: DEPRECATED aliases of the dark series colours (`series`, `SERIES`, `OTHER`); read `theme::series()`.
- `appearance_store`: the suite-wide Light / Dark / System choice, one word (`system`, `light`, `dark`) in `%APPDATA%\NoBS\appearance.txt` on Windows, `~/Library/Application Support/NoBS/appearance.txt` on macOS, or `$XDG_CONFIG_HOME/NoBS/appearance.txt` (`~/.config/NoBS/appearance.txt`) on other Unix (`default_path`): `load` (a missing file is `System`, an unreadable one an error), `save` (written through a temporary file unique to the process and the call, renamed into place and removed on failure), `parse`, `word`, `apply` (sets the appearance; when that switches the active palette set, every window repaints and its frame is re-synced), `apply_saved` (load and apply; an unreadable file keeps the current appearance), `watch` (a task that checks the file about once a second and applies a change; a tick whose read fails is skipped and retried; the caller keeps or detaches the task), `follow_saved` (the startup call every app makes: in capture mode applies the forced mode and leaves the file alone, otherwise `apply_saved` and a `watch` detached for the app's lifetime; with no `default_path` it leaves the appearance Dark), `capture_override` (the mode `NOBS_APPEARANCE` forces, if any, so an app knows not to save a choice), `parse_override`.
- `frame`: keeps the Windows window frame (border, caption colour) in the chosen mode; `follow(window, cx)` replaces `theme::follow_system` for a window, `apply`, `sync_all`. It works around gpui setting the frame from the system setting (`workarounds.md`); on other systems it does nothing.
- `path_fit`: `path_text` and `fit`, which shorten a path to a width by measuring text.
- `text_field_word`: the word boundaries the text field uses (`word_at`, `next_word_start`, `previous_word_start`).
- `icons`: `glyph` (Phosphor, centred on its box), painted `folder`, `file`, `check_badge`, `chevron`, `chevron_down`, `check`, `enter_arrow`, and `paint_tick` (the tick the check badge and checkbox share).
- `text_field`: `TextField` (an entity; `TextFieldEvent` Changed, Submit, Cancel) and its key bindings.
- `number_field`: `NumberField` (an entity; `NumberFieldEvent` Changed, EditStarted, EditEnded).
- `menu`: `ContextMenu` (an entity that emits gpui's `DismissEvent`) built from `MenuItem`s (with the optional check mark `MenuItem::checked`), and its key binding.
- `selection`: the table multi-selection, `Selection<K>`, `Gesture`, `RowMark`, its actions and key bindings.
- `table`: the tree table, `header_row`, `header_cell` / `HeaderCell`, `tree_row` / `tree_row_tinted` / `tree_row_marked` / `TreeRow`, `RowMark`, `Cell`, `Disclosure`, `section_row` / `section_row_marked` / `SectionRow`, `note_row`, `TypeAhead` (type-to-find over rows), the column resize API (`resize_grip`, `ColumnResize`, `ResizeStart`, `dragged_width`, `min_width`, `fit_width`), and its metrics (`SECTION_ROW_HEIGHT`, `SECTION_COUNT_GAP` and `RESIZE_ZONE` included).
- `rail`: the navigation rail, `rail`, `rail_item`, and its metrics.
- `focus`: keyboard focus for kit controls; `focus_home` marks the app's root as where a click on a kit control sends focus (without it, focus stays where it was), `app_owned` hands a control's focus to a handle the app owns when the app runs that control's keys itself, `tab_order` lets Tab move between stops in an app root, `radio_group` and `on_select` for radios, `ring` for the keyboard focus outline.
- `dialog_focus`: `DialogFocus` (section 6, "Dialog focus").
- `syntax`: `SyntaxRole` (`ALL`, `name`, `min_contrast`), `SyntaxColors` (`DARK`, `LIGHT`, `color`) and `syntax(role)`, the code colours of section 3; each mode carries its set as `Mode.syntax` and `theme::syntax_colors()` returns the active one.
- `commit_graph`: `CommitGraph<K>` (lane layout from ids and parents, `with_lane_cap`, `MAX_LANES`), `GraphRow`, `Segment`, `Span`, `commit_graph_row` / `CommitGraphRow` and `lane_color` (section 6, "Commit graph").
- `diff_view`: `DiffView` (an entity), `PreparedDiff` and `prepare` (for building the diff off the UI thread), `DiffMode`, `Side`, `StyleSpan`, `DiffFills`, `DIFF_ROW_HEIGHT`, `OVERVIEW_WIDTH` and `MONO_PREFERENCE` (section 6, "Diff view"). Depends on the `similar` crate (version 2) for the line and word diffs.
- `split`: `split`, `SplitState`, `SplitSize` (section 6, "Split pane").
- `bind_keys(cx)`: binds the text field, menu, table selection, kit control and dialog keys under their own key contexts; call it once at startup. The text field uses cmd on macOS and ctrl elsewhere (word movement uses alt on macOS), because gpui's `secondary-` modifier panics in `KeyBinding::new` at the pinned rev. It opens its context menu at the caret from the menu key or shift-f10.
- `motion`: `ease`, `Timing`, `Presence`, `sync`, `Tween`.
- `spinner`: `spinner(now, size, color)`, the running-work indicator.
- `inspect`: the layout registry (`InspectExt::inspect_as`, `named`, `mark`, `entries`, `begin_frame`, `REPORT_VARIABLE`).
- `chrome`: `title_bar`, `title_content`, `top_row`, `drag_region`, `window_controls`, `app_mark`, `breadcrumb` (`BREADCRUMB_SEPARATOR`), `leading_inset`, `TitleBarState`, `window_edges` and the title bar metrics (`WINDOW_BUTTON_WIDTH` included).
- `columns`: `header`, `row` / `Row`, `focus_outline`, `FocusOutline`, `empty_note`, column metrics (`BAR_EDGE`, `BAR_EDGE_FOCUSED` included), and the DEPRECATED dark share-bar strengths `BAR_REST`, `BAR_FOCUSED`, `BAR_MARKED`.

Removed with the light mode, now fields of `Fills`: `graph::GRAPH_FILL_ALPHA`, `scrollbar::TRACK_ALPHA`, `chrome::WINDOW_OUTLINE`, `dialog::BACKDROP` and the `stacked_paint::STACKED_*` alphas (`STACKED_OUTLINE` stays).
- `scrollbar`: the overlay scrollbar, `scrollbar` / `Scrollbar` (`.horizontal()`), the `ScrollSource` trait (implemented for `ListState` and `ScrollHandle`), `quietly` for scrolling the app does on its own (it suppresses the offset-change reveal for that source), and its metrics and timing constants.
- `dialog`: `panel`, `confirm_panel`, `subtitle`, `item_list`, `item_list_rows`, `item_list_rows_scrolled`, `warning`, `path_text`, `checkbox`, `checkbox_enabled`, `radio`, `radio_enabled`, `radio_group`, `on_select`, `actions`, `backdrop`, `fade_in`.
- `tools/shot.ts`: the capture tool (step 5 below).
- `docs/`: this baseline, its images, and `testing.md` on end-to-end tests.

What is not: the layout inspector overlay (`src/devtools.rs`), the column strip and its menu, the inspector panel, the dialog focus order and the drive card. They are patterns in section 6, implemented in `src/`.

Showcase: `cargo run -p ui-kit-gpui --example showcase [page]` from the Core root opens a window that presents the tokens, every kit component in its states, disabled ones included, and the column, dialog and title bar parts, with the suite palette (`suite::THEME`, installed from `examples/showcase/app_theme.rs`), on 25 pages, among them `syntax` (the code colours and their contrast over the diff fills, both modes), `commit` (the commit graph on a realistic and a large generated history), `diff` and `split`. The Colour page shows the dark and light palettes side by side, every role on its own mode's canvas, and both fill-strength sets read from `Fills::DARK` and `Fills::LIGHT`; the Contrast page computes each pair for both modes. The window uses the seamless title bar (`SHOWCASE_TITLE=classic` shows the classic `title_bar` instead) and follows the system appearance through `frame::follow`. L cycles System, Light and Dark (not on the Fields page or while a menu is open), and the Appearance radios at the foot of the sidebar do the same through `appearance_store::apply`; the showcase never writes the suite's appearance file. `SHOWCASE_MODE=light` or `dark` starts it in that mode for captures; anything else means System. `page` is the first word of a page name (`colour`, `contrast`, `buttons`, `menu`, `tree`, `column`, ...). Every page except Colour and Contrast fits the default window, so it can be captured with `tools/shot.ts` without scrolling; those two scroll since they list both modes. The window root is the focus home and opts into `tab_order`, so Tab walks the focus ring over any page; the modal confirmation uses `DialogFocus`. On the Menu page M opens the context menu from the keyboard (then Down, Right, End and so on drive it), and on the Scrollbar page Down scrolls the list so the bar shows, stopping at the end. Code: `ui-kit-gpui/examples/showcase/`.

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

2. Install the suite theme once, before the first window opens: `theme::install(cx, suite::THEME)` (section 3; an app does not define its own palette). The modes are stored in a process-wide `OnceLock`, so the first `install` wins: a second call with the same theme is harmless, and a second call with a different one hits a `debug_assert!` in debug builds (it is ignored in release). Tests that open several windows may call `install` again; they must pass the same theme. Until then the appearance is Dark, so an app that skips the next step stays dark rather than following the system. Then call `appearance_store::follow_saved` to apply the suite-wide appearance and keep following it (or the capture mode, section 3), and let every window follow it with `frame::follow`. An app that saves the user's choice checks `appearance_store::capture_override()` first and does not save while it is `Some`.

   ```rust
   use ui_kit_gpui::{appearance_store, frame, suite, theme};

   theme::install(cx, suite::THEME);
   appearance_store::follow_saved(cx);
   // per window, keeping the Subscription in the root view:
   let follow = frame::follow(window, cx);
   ```

3. Build screens from `ui_kit_gpui::widgets`, `icons` and the scales, and time transitions with `ui_kit_gpui::motion` (`ease`, `Presence`, `sync`; `Tween` with `new(value, duration)`, `set(to, now)`, `value(now)`, `moving(now)`, `settles_at()`, `target()`). Give every control that a user acts on a role and label with `labelled` / `labelled_as`.

4. Wrap the elements worth inspecting with `.inspect_as("name")` (call it last, after styling and listeners), call `inspect::mark(window, cx, "name", bounds)` for regions painted inside a `canvas`, and call `inspect::begin_frame(enabled, cx)` once per frame from the root view. The app draws the overlay from `inspect::entries`; Disk Cleanup's is `src/devtools.rs`.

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
7. **Density.** 26-point rows and 13.5 body text suit a file list. Does the next app need a roomier preset?
8. **Conflict colour.** Conflicting files use the danger colour (Git compare: the "Would conflict" count, the file rows, the conflict bar), while principle 2 reserves danger for removal or a warning about it. A conflict is a warning, not a removal; decide whether that reading stands, or give it a colour of its own.
9. **Syntax contrast over changed words.** Four roles fall under their minimum over the word fill (section 3): dark comment and punctuation over the added word, light string over both words, light number and attribute over the removed word. Lower the word fill, nudge the colours, or accept it for these roles.

## 13. Baseline images

`docs/img/` (in the Core repository) holds the reference captures of the gpui app at 150% scaling (1972 x 1211 pixels as captured). Regenerate them after an intended visual change and review the difference. Build first with `bun tools/dev.ts release` in the app (Disk Cleanup), then run from the Disk Cleanup root, with `<repo>` the absolute Windows path of the Disk Cleanup checkout and `<core>` that of the Core checkout:

```
bun ../Core/tools/shot.ts --out ../Core/docs/img/columns.png --keys Down,Right,Down,Space,Up -- target/release/disk_cleanup.exe <core>\ui-kit-gpui
bun ../Core/tools/shot.ts --out ../Core/docs/img/welcome.png -- target/release/disk_cleanup.exe
bun ../Core/tools/shot.ts --out ../Core/docs/img/confirm.png --keys Down,Delete -- target/release/disk_cleanup.exe <repo>\src
```

The four showcase pages for the commit graph, diff view, split pane and syntax colours are captured from the showcase (build it first with `cargo build -p ui-kit-gpui --example showcase` in the Core root), run from the Core root, in dark:

```
SHOWCASE_MODE=dark bun tools/shot.ts --out docs/img/commit.png -- target/debug/examples/showcase.exe commit
SHOWCASE_MODE=dark bun tools/shot.ts --out docs/img/diff.png -- target/debug/examples/showcase.exe diff
SHOWCASE_MODE=dark bun tools/shot.ts --out docs/img/split.png -- target/debug/examples/showcase.exe split
SHOWCASE_MODE=dark bun tools/shot.ts --out docs/img/syntax.png -- target/debug/examples/showcase.exe syntax
```

They are 1882 x 1241 pixels as captured (the showcase's default window), were captured on 2026-12-03, and show generated sample data. The commit page's timings are measurements of that run and differ each time. `syntax.png` shows the top of the page; its contrast tables continue below the image (section 3 has the values).

The tool moves each window beyond the desktop while it captures; add `--visible` to watch it. The images are in dark mode; set `NOBS_APPEARANCE=light` in the environment of the command to capture the light mode. The images in Core's `docs/img/` and Audio Recorder's `docs/img/` were captured with kit `v0.4.0`, in dark. The captures show live folder contents, so sizes, names, paths, drives and dates differ between runs; compare layout, colour and type, not the data. Pass the path with backslashes, or the path bar shows mixed separators. `columns.png` was captured scanning `D:\m\TheApp\Core\ui-kit-gpui`; `welcome.png` and `confirm.png` were captured from a worktree, so the path bar shows its location.

`columns_look_like_the_baseline` in `src/e2e.rs` is the automated counterpart: a fixed-size (1000 x 600) headless render compared with `tests/snapshots/gpui-columns.png` per channel (tolerance 8, at most 200 differing pixels). gpui produces no headless pixels on Windows at the pinned rev, so the test is `#[ignore]`d there and no baseline file is checked in yet; on macOS or Linux the first run fails and writes the candidate image into the OS temp directory (`disk-cleanup-gpui-columns.new.png`) to review and copy to `tests/snapshots/gpui-columns.png`.
