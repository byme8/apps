# Stage 02: Pinned groups

status: deferred

## Goal

The user can define named groups of processes by a regular expression, and those groups stay pinned above the process tree, each showing its live matches as a tree. Groups are created, edited, reordered and deleted in the app, and saved in `settings.json` beside the executable. To observe it, press Ctrl+N and create "Rust compilers", matching process name `^(cargo|rustc)\.exe$`. Then run `cargo build` on any project. The group fills with `cargo.exe` and its `rustc.exe` children while the build runs. It shows "No matching processes." once the build finishes, and it is still there after a restart.

## Context

Task Manager is a Windows desktop app that replaces Windows Task Manager for everyday use. Its main feature is this stage. A Rust build spawns `cargo.exe`, many `rustc.exe`, build scripts and `link.exe`, which end up spread through a list of 300 processes that reorders every second. A pinned group keeps the processes the user cares about together and always on screen.

The interface is built on **ui-kit-gpui** (the "kit"), a Rust crate in the Core repository at `D:\m\TheApp\Core\ui-kit-gpui`. The app depends on it by path. The kit's document `docs/ui-ux.md` (the "baseline") records the interface's exact values. Its rules that bind this stage:

- a button says what it does and keeps that name through the flow
- counts are grammatical ("1 process", "3 processes")
- empty states say what to do next
- labels are in sentence case
- destructive actions are confirmed, and Enter never confirms them
- selection and hover use neutral colours

## Starting Point

When this stage begins, the app already does the following.

**Window and layout.** It opens a 1300 x 800 window with these regions:

- the 36-high top row: the breadcrumb "Task Manager › <view>" on the left, and the update-speed selector ("Normal ⌄") before the window buttons
- a 52-wide navigation rail on the left with one item, Processes
- a status bar at the bottom: the last event on the left; process count, CPU and memory totals on the right

**Sampling.** A sampler off the UI thread takes a full snapshot of all processes at the chosen speed:

- speeds are High 0.5 s, Normal 1 s, Low 4 s and Paused; Ctrl+P pauses or resumes, and F5 samples once
- each process carries its identity (PID plus start time, because Windows reuses PIDs), parent PID, image name such as `rustc.exe`, full executable path and command line (both empty when Windows denies them), CPU, Memory and Disk
- the snapshot replaces the previous one in a single frame, with no animation

**The process table.** It is a new kit table component:

- header 34 high, rows 26 high
- columns Name (indented 16 per tree level, with a disclosure chevron), PID, Started, CPU, Memory, Disk
- right-aligned numbers with units in a per-column slot, 24 points by default, 0 for PID and Started, 32 for Disk
- every process is shown as a parent/child tree; a process sits under its parent when the parent is running and started no later than it
- sorting by any column applies among siblings at every level, by header click or Ctrl+S; ties fall back to PID
- rows are multi-selected within one section at a time (`select` fill), with one focused row (1-point `line_strong` outline); the selection is tracked by process identity across samples
- keys: Up, Down, Home, End, PageUp, PageDown, and Right/Left to expand/collapse or move to child/parent
- collapsed rows are remembered per identity for the session

**Settings.** The update speed and the sort are saved in `settings.json` beside the executable:

- written atomically
- unknown fields are kept
- a file that does not parse is renamed aside before anything is written
- a failed write is reported in the status bar

**Kit pieces available:**

- the context menu (`menu::ContextMenu`), with an optional check mark on items
- the text field (`text_field::TextField`), which reports Enter and Escape to its owner
- the checkbox and radio (`dialog::checkbox`, `dialog::radio`)
- the confirmation dialog parts (`dialog::confirm_panel`, `subtitle`, `item_list`, `warning`, `actions`, `backdrop`, `fade_in`): a 520-wide panel with 24 padding, fading in over 1/12 s over a black backdrop at 100/255
- the buttons (`widgets::primary_button`, `button`, `quiet_button`)

## Constraints

- **Kit boundary and baseline sync.** Reusable look-and-feel goes in the kit, in the Core repository. Each kit change:
  - is additive, so Disk Cleanup and Audio build and look the same
  - updates `D:\m\TheApp\Core\docs\ui-ux.md` in the same change (an entry in section 6 marked "kit", the section 11 list, values copied from code, version and date bumped)

  The group section header is a new state of the kit table: a section row. The dialog layout is an app pattern.
- **The main tree is unchanged.** It still lists every process, including grouped ones.
- **Out of this stage:**
  - ending processes and opening file locations
  - the filter field
  - GPU and Network columns
  - the Performance view
  - default or built-in groups

## Behavioral Details

### Group definition

| Property | Values | Default |
|---|---|---|
| Name | non-empty text, unique among groups ignoring case, at most 60 characters | — |
| Match field | Process name; Executable path; Command line | Process name |
| Pattern | a regular expression | — |
| Case sensitive | on / off | off |
| Collapsed | on / off | off |

- Groups are kept in a user-defined order. The order, the definitions and the collapsed flag are saved in `settings.json`, beside the existing fields, on every change.
- A saved group whose pattern no longer compiles, for example after a hand edit, still appears. Its header shows "Invalid pattern" in `danger`, and it matches nothing until it is edited. A pattern that is missing or empty in the file counts as invalid; it never matches everything.
- On load, a group whose name breaks the Name rule also still appears and is flagged the same way, with the header text in `danger` in place of the count: "Empty name" for a missing or blank name, "Name too long" for more than 60 characters, and "Duplicate name" for a name equal, ignoring case, to an earlier group's. The first group with a name keeps it unflagged. A flagged group matches nothing until it is edited.
- Saving keeps fields the app does not know, both at the top level of the file and inside each group object.

### Matching

| Rule | Behaviour |
|---|---|
| Syntax | The Rust `regex` crate's syntax: no look-around and no backreferences. The dialog says so |
| Anchoring | The pattern matches anywhere in the field unless the user anchors it with `^` and `$` |
| Case | Ignored unless Case sensitive is on |
| Process name | tested against the image name with its extension, `rustc.exe` |
| Executable path | tested against the full path, `C:\Users\me\.rustup\toolchains\...\rustc.exe`. A process whose path is not available never matches |
| Command line | tested against the full command line. A process whose command line is not available never matches |
| Several groups | A process appears in every group it matches |
| Timing | Matches are recomputed for each new snapshot and whenever a group is created or edited |

### Pinned area

The content area becomes a list of sections in one scrolling table under the shared column header:

1. one section per group, in group order
2. then the "All processes" section, which is the full tree exactly as before

| Section header row | Content |
|---|---|
| Group | chevron, group name in strong 13, and the count in `text_dim` 11.5: "3 processes", "1 process" or "0 processes". With an invalid pattern, "Invalid pattern" in `danger` replaces the count. Numeric cells show the group's member count only; there are no summed totals |
| All processes | chevron, "All processes" strong, and the count in `text_dim` |

- A section header row is 22 high, the same as a process row (`SECTION_ROW_HEIGHT` = `ROW_HEIGHT`), with no fill and no rule of its own; only the selection marks fill it.
- Section headers are selectable rows, in the same single selection as process rows.
- **Members in a group** are shown as a tree of matches. A member sits under its nearest ancestor in the process tree that is also a member of this group. If it has none, it is a root of the group. Processes in between that do not match are skipped. For example, `cargo.exe` → `build-script-build.exe` (no match) → `rustc.exe` shows `rustc.exe` directly under `cargo.exe`.
- Member rows are ordinary table rows: same columns, same sort, same indentation and chevrons. Their collapsed state is kept per group and identity, separate from the main tree.
- **Empty group.** An expanded group with no members shows one row reading "No matching processes." in `text_dim`. A group always stays on screen; it is never hidden for being empty.
- **No groups yet.** The pinned area shows one dim line above "All processes": "No pinned groups. Press Ctrl+N to pin processes together."
- A process selected inside a group and the same process in "All processes" are different rows. Selection belongs to the row, which is its section plus the identity. When the selected member leaves its group, the selection moves to the row now at that position, as in the tree.
- A section's collapsed state is saved for groups and kept for the session for "All processes".
- A refresh keeps the view where it is: rows reordering inside a section do not scroll it, and groups above gaining or losing members do not shift it.

### Keys and mouse

| Key | On a group header | On a process row |
|---|---|---|
| Right / Left | expand / collapse the group | as in the tree |
| Ctrl+N | New group | New group |
| F2 | Edit group | — |
| Ctrl+Del | Delete group (asks first) | — |
| Alt+Up / Alt+Down | move the group up / down one place; the selection stays on it | — |
| Shift+F10 / Menu | open the row's context menu, scrolled into view and placed at the row's left edge under its name | open the row's context menu, placed the same way |

Up and Down cross section boundaries.

Right-click opens a kit context menu:

| On | Items |
|---|---|
| A process row (in any section) | Pin as group... |
| A group header | Edit group..., Move up, Move down, separator, Delete group... (Move up is disabled on the first group, Move down on the last) |
| The "All processes" header | New group... |

The title bar gains a kit quiet button "New group..." to the left of the update-speed button, with the tooltip "New group  Ctrl+N".

### Group dialog (app pattern)

The dialog is built from the kit's dialog parts: a panel 520 wide with 24 padding, over a backdrop that fades in, cancelled by Escape or a click outside. Its title is "New group" or "Edit group". The fields, help line, live result and validation error sit in the kit's scrolling dialog body (`dialog::body`): when the window is too short for them, that part shrinks and scrolls with the kit scrollbar, and the title and the buttons stay in view. Fields, top to bottom:

1. **Name**: a kit text field.
2. Directly under the Name field, in `danger`: "A group named Rust compilers already exists." when the name is taken by another group, and nothing otherwise.
3. **Match**: three kit radios in a row: Process name, Executable path, Command line.
4. **Pattern**: a kit text field, with the placeholder `e.g. ^(cargo|rustc)\.exe$`.
5. A dim 11.5 help line: "Regular expression, matched anywhere in the field. No look-around or backreferences."
6. **Live result** line directly under the help line, recomputed on every keystroke against the latest snapshot:

| State | Line |
|---|---|
| Pattern empty | "Type a pattern to see which processes it matches." in `text_dim` |
| Pattern invalid | "Invalid pattern: <first line of the regex error>" in `danger` |
| Matches | "Matches 3 processes: cargo.exe, rustc.exe, rustc.exe" in `text`, with at most five names, then "and 12 more" |
| No matches | "Matches no running processes. The group will fill when one starts." in `text_dim` |

7. **Case sensitive**: a kit checkbox.

**Buttons.** They are right-aligned: Cancel, then "Create group" or "Save group" as a kit primary button. The primary button is disabled while the name is empty or taken, or the pattern is empty or invalid.

**Focus.** The Name field has focus on open. Tab and Shift+Tab move through the fields, radios, checkbox and buttons. Enter in either text field acts as the primary button when it is enabled. Creating or saving is not destructive, so Enter may confirm it.

**Result.** Create adds the group at the end of the order, expanded, and selects its header. Save updates it in place. Both save the settings.

**Pin as group** opens New group with these fields filled in:

- Name: the image name without `.exe`, such as "rustc"
- Match: Process name
- Pattern: `^` + the image name with regex metacharacters escaped + `$`, such as `^rustc\.exe$`
- Case sensitive: off

Focus is on Name with its text selected.

### Delete group

- It opens a kit confirmation with the title "Delete the group Rust compilers?" and the subtitle "The processes keep running. Only the pinned group is removed."
- Buttons are Cancel and "Delete group" as a kit primary button in `danger`. Escape or a click outside cancels, and Enter does not confirm.
- After the delete, the selection moves to the next section header.

## Data Flow

Group definitions come from the settings file and the dialog. For each snapshot, the app evaluates every valid group against its chosen field of every process, building one member set per group. It then builds each group's tree of matches from the process tree. The table flattens the sections and rows in order, using collapsed state and the active sort, and draws them. The dialog evaluates its draft pattern against the latest snapshot on every keystroke, without changing the saved groups until Create or Save.

## Example Flows

Trigger: the user presses Ctrl+N, types the name "Rust compilers" and the pattern `^(cargo|rustc)\.exe$`.
Step 1: while typing `^(cargo|rus`, the live line shows "Invalid pattern: unclosed group", and Create group is disabled.
Step 2: once the pattern is complete with no build running, the line reads "Matches no running processes. The group will fill when one starts."
Step 3: Create adds the group above "All processes" with "0 processes" and the note "No matching processes."
Result: the group is saved in `settings.json`.

Trigger: the user runs `cargo build` with that group pinned.
Step 1: at the next sample, `cargo.exe` appears in the group with its `rustc.exe` children under it, even though build-script processes sit between them in the real tree.
Step 2: `link.exe` does not match, so it appears only in "All processes", under `cargo.exe`'s subtree.
Result: the group count reads "7 processes" and changes as compilers start and finish.

Trigger: the user right-clicks a `node.exe` row and chooses Pin as group.
Step 1: the dialog opens with Name "node" and Pattern `^node\.exe$`.
Step 2: the user switches Match to Command line and the pattern to `vite`. The live line now lists only the Vite dev server's `node.exe`.
Result: the group holds just that one of three `node.exe` processes.

Trigger: two groups, "Rust compilers" (`rustc`) and "Toolchain" (`\.rustup\\toolchains`, executable path), both match the same `rustc.exe`.
Result: that process appears in both groups and in "All processes".

Trigger: the user hand-edits `settings.json` and breaks a pattern.
Result: on start that group shows "Invalid pattern" in `danger` and matches nothing. F2 opens it with the bad pattern and the regex error shown.

## What Changes vs. Current System

| Aspect | Current | New |
|--------|---------|-----|
| Content area | one process tree | pinned group sections, then "All processes" with the same tree |
| Title bar | update-speed button | "New group..." button, then the update-speed button |
| Settings file | speed and sort | also the groups: order, name, field, pattern, case, collapsed |
| Context menu on rows | none | Pin as group; group header actions |
| Kit table | process rows | also section header rows and a note row |

## Definition of Done

- A group created in the dialog appears above "All processes", fills and empties as matching processes start and exit, and survives a restart.
- All three match fields and the case-sensitive option change membership as described. A process matching two groups appears in both.
- A group's members nest under their nearest matching ancestor.
- Invalid patterns are refused in the dialog and flagged when loaded from the file.
- Pin as group, Edit, Move up and down, and Delete with its confirmation work by key and by mouse.
- The baseline document has the table's section-header and note rows, with a bumped version.

## Decisions

| Question | Options considered | Decision | Why | Decided by |
|----------|--------------------|----------|-----|------------|
| What does a regex test? | One field per group; name only; any field | One field per group, Process name by default | Two `node.exe` differ only by command line | user |
| Overlap between groups? | First match wins; every match | Every matching group | The user's choice | user |
| Does the main tree keep grouped processes? | All processes; unmatched only | All processes | Unmatched children such as `link.exe` keep their place under `cargo.exe` | user |
| How is a group laid out inside? | Tree of matches; matches with all descendants; flat | Tree of matches, nested under the nearest matching ancestor | The user's choice; it keeps the build's shape without pulling in non-matching helpers | user |
| What does an empty group look like? | Stays with a note; hidden until a match | Stays, with "No matching processes." | Pinned means always visible | user |
| What does a group header show? | Summed totals; name and count | Name and count | The user's choice | user |
| How are groups created? | Dialog and "Pin as group" from a row; dialog only; a config file | Dialog plus Pin as group | The user's choice | user |
| Case sensitivity? | Insensitive by default; sensitive | Insensitive by default, with an opt-in | Windows names are case-insensitive | user |
| Which regex dialect? | Rust `regex`; a backtracking engine | Rust `regex` | Linear-time matching run against hundreds of processes every 0.5 s. No pattern can stall the UI | author's assumption |
| Is matching anchored? | Full match; search anywhere | Search anywhere | The usual meaning of "matches a regex"; the user anchors with `^`/`$`. Pin as group writes anchors | author's assumption |
| Keys for groups? | — | Ctrl+N, F2, Ctrl+Del, Alt+Up/Down | Common Windows conventions for new, rename and reorder. Delete group is on Ctrl+Del, because plain Del will end the group's processes (a later stage), as Del ends a selected process | author's assumption |
| May Enter confirm the group dialog? | Yes; no | Yes | The baseline forbids Enter only for destructive confirmations | author's assumption |

## Problems

- Section rows were 30 high and process rows 26, which `uniform_list` cannot lay out. Both are now 22 high (`SECTION_ROW_HEIGHT` = `ROW_HEIGHT`); the table still uses gpui's `list`; because `ListState::splice` over all items resets the scroll anchor, `sync_list` restores the logical scroll top after each relayout. Resolved.
- "Invalid pattern: <first line of the regex error>": the `regex` crate's first line is "regex parse error:", so the reason is taken from the line starting `error: ` ("unclosed group"), falling back to the first line. Resolved.
- The name limit of 60 characters has no wording in the stage; the dialog shows "A group name can be at most 60 characters." in `danger` and disables the primary button. Deviation, open for review.
- Left on a root process row of a section moves the selection to that section's header (the tree only stopped there). Right on an expanded header moves to its first member. Small extension, open for review.
- Before the first snapshot or with no groups, the first selectable row is a section header, so start-up selects the first header instead of the first process. Open for review.
- Dialog keys: Space would be swallowed in the text fields if bound at the dialog level, so Space/Enter/Left/Right for radios, checkbox and buttons live in a nested `GroupDialogControl` context on an invisible focus target. Tab order: Name, Match, Pattern, Case sensitive, Cancel, primary. In the delete confirmation, Tab moves between Cancel and Delete group and Space activates; Enter does nothing. Not driven by the capture tool (it cannot send Ctrl chords); unverified.
- Context menus, F2, Ctrl+Del, Alt+Up/Down, dialog and confirmation were not exercised interactively; only the startup frame was captured.

## Docs Queue

- Pinned groups: what they let you do, where the code lives (`src/groups.rs`, `src/model/`, `src/group_dialog*.rs`, `src/group_actions.rs`).
