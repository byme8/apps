# Stage 03: Actions and filter

status: deferred

## Goal

The user can end a process, end a process with all its descendants, end every process in a pinned group, and open a process's file location in Explorer. Each ending is confirmed first, and the result is reported in the status bar. A filter field narrows every section to the processes whose name, PID or command line contain the typed text. To observe it:

- start `notepad.exe`, select it, press Del, then choose End task: Notepad closes, and the status bar reads "Ended notepad.exe."
- press Ctrl+F and type `rust`: only the matching rows and their ancestors remain

## Context

Task Manager is a Windows desktop app that replaces Windows Task Manager for everyday use. Its main feature is pinned groups: named regular expressions whose matching processes stay together above the process tree, such as "Rust compilers". This stage adds what the user does with what they see: stop runaway processes, often a whole group such as a stuck build, and find a process quickly.

The interface is built on **ui-kit-gpui** (the "kit"), a Rust crate in the Core repository at `D:\m\TheApp\Core\ui-kit-gpui`. The kit's document `docs/ui-ux.md` (the "baseline") records the interface's exact values. Its rules that bind this stage:

- every destructive action is confirmed
- the confirmation's title is the action as a question with the count
- risky targets are listed again in `danger` with a required acknowledgement checkbox
- the action button is named after the action, never "OK"
- Cancel comes before the action button
- Escape or a click outside cancels, and Enter does not confirm
- an action that opens a confirmation ends with an ellipsis
- danger is the colour of removal and warnings
- no "please" and no "successfully"

## Starting Point

When this stage begins, the app already does the following.

**Window.** It opens a window with:

- the kit's title bar: "Task Manager" on the left; a "New group..." button and the update-speed selector ("Normal ⌄") on the right
- a 52-wide navigation rail with one item, Processes
- a status bar: the last event on the left; process count, CPU and memory on the right

**Sampling.** A sampler takes a full snapshot of all processes at the chosen speed (High 0.5 s, Normal 1 s, Low 4 s, Paused; Ctrl+P pauses, F5 samples once). Each process carries:

- its identity: PID plus start time, because Windows reuses PIDs
- parent PID, image name, full executable path and command line (each possibly not available)
- CPU, Memory and Disk

**The table** is one scrolling kit table:

- columns Name (tree-indented, with chevrons), PID, Started, CPU, Memory, Disk
- section header rows for each pinned group, in the user's order, then an "All processes" section holding the full parent/child tree
- a **group** has a name, a match field (process name, executable path or command line), a regex pattern, a case-sensitivity flag and a collapsed flag
- a group lists every process its pattern matches, nested under the nearest matching ancestor
- a process can appear in several groups and always appears in "All processes"
- an empty group shows "No matching processes."

**Selection and keys.**

- One row is selected; it is a section header or a process row within a section.
- Keys: Up/Down cross sections; Right/Left expand or collapse; Ctrl+N new group; F2 edit group; Ctrl+Del on a group header deletes the group (confirmed); Alt+Up/Down reorder groups; Ctrl+S sort. Del does nothing yet.

**Context menus.**

- On a process row: "Pin as group...".
- On a group header: Edit group..., Move up, Move down, Delete group....

**Settings.** Settings, including groups, live in `settings.json` beside the executable.

**Kit pieces available:**

- the text field
- the context menu
- the confirmation dialog parts: a 520-wide panel with 24 padding, the subtitle, the item list on a `canvas` inset, the danger warning, the checkbox, right-aligned actions, the backdrop and the fade-in
- the primary button, which can be filled with `danger`

## Constraints

- **Kit boundary and baseline sync.** Reusable look-and-feel goes in the kit, in the Core repository. Each kit change:
  - is additive, so Disk Cleanup and Audio build and look the same
  - updates `D:\m\TheApp\Core\docs\ui-ux.md` in the same change (section 6 entry, section 11 list, values copied from code, version and date bumped)

  This stage should need no new kit component. The confirmations and the title-bar filter are app patterns built from kit parts.
- **Never end the wrong process.** Before ending anything, check that the PID still belongs to the same identity, meaning the same start time.
- **Out of this stage:**
  - "Restart as administrator" (stage 04)
  - priority, affinity and suspend
  - GPU and Network columns
  - the Performance view

## Behavioral Details

### Actions

| Action | Key | Applies to | Confirmation title |
|---|---|---|---|
| End task... | Del on a process row | the selected process, when it is the only one selected | "End rustc.exe?" |
| End process tree... | Shift+Del on a process row | the process and all its descendants in the process tree | "End cargo.exe and its 12 child processes?" |
| End task... | Del with several processes selected | every selected process | "End 5 processes?" |
| End process tree... | Shift+Del with several processes selected | every selected process and all their descendants in the process tree | "End 5 processes and their 23 child processes?" |
| End group... | Del on a group header | every current member of the group | "End 14 processes in Rust compilers?" |
| Open file location | Enter on a process row | the executable of the focused row | none |

- Delete group keeps Ctrl+Del and its menu item.
- End process tree uses the real process tree, even when started from a row inside a group. That way, for example, a group's `cargo.exe` takes its non-matching `link.exe` with it.
- End process tree on a process without children behaves like End task, with the End task title.
- With several processes selected (stage 01), Del and Shift+Del, and End task... and End process tree... in the menu of a row that is part of the selection, open one confirmation for the whole selection. It lists the processes like the single dialog and applies the same critical-process checkbox rule: any critical process in the set requires the checkbox. Selected processes hidden by the filter are included, since the filter does not deselect.
- The multi-process End process tree set is the union of the selected processes' subtrees in the real tree, without duplicates: a selected process inside another selected process's subtree counts once, as a selected process. The child count in the title is the union minus the selected processes; with one child the title ends "and their child process?"; with none it is the End task title "End 5 processes?" and the End task button.
- Ending the multi-process set goes deepest first, Task Manager's own process last, as for one tree; the status bar reports the outcome as for a tree, counting every process in the set.
- With one process selected, both actions behave exactly as for a single selection.

Context menus become:

| On | Items |
|---|---|
| A process row | End task..., End process tree..., separator, Open file location, separator, Pin as group... |
| A group header | End group..., separator, Edit group..., Move up, Move down, separator, Delete group... |

- Open file location is disabled when the executable path is not available.
- End group is disabled on a group with no members.
- Items with a key show it right-aligned in `text_dim`: End task... and End group... "Del", End process tree... "Shift+Del", Open file location "Enter", New group... "Ctrl+N", Edit group... "F2", Move up "Alt+Up", Move down "Alt+Down", Delete group... "Ctrl+Del". Pin as group... has no key.
- A right-click in the filter field or a group dialog field opens the kit text-field menu (Undo, Redo, Cut, Copy, Paste, Delete, Select all, with their keys), not a row menu.

### Confirmation dialog (app pattern from kit parts)

- **Title:** as in the table above.
- **Subtitle:** "Unsaved work in these processes is lost.", or "in this process" for a single one.
- **Item list:** the processes to end, on a `canvas` inset. Each line shows the name, with the PID right-aligned in `text_dim`, in tree order. Every process is listed; the list is at most 8 lines high and scrolls.
- **Hidden targets:** when any process in the set is not visible in the table (filtered out, or under a collapsed row or section), a line in `danger_text` under the subtitle says how many and why: "3 of these are hidden by the filter.", "3 of these are hidden in collapsed rows.", or "3 of these are hidden by the filter or in collapsed rows." ("1 of these is ..." for one).
- **Cursor row:** when the focused row is only outlined (not selected) while other rows are selected, Del acts on the selection, and a dim line under the subtitle reads "The outlined row is not selected and is not ended."
- **Critical processes.** Some processes are critical: `System`, `Registry`, `smss.exe`, `csrss.exe`, `wininit.exe`, `winlogon.exe`, `services.exe`, `lsass.exe`, and `svchost.exe` running from `C:\Windows\System32`. When the set includes any of them:
  - they are listed again under a kit warning in `danger`: "Ending these can make Windows stop working or restart:"
  - a required kit checkbox reads "I understand Windows may stop working"
  - the action button is disabled until it is ticked
- **This app.** If the set includes Task Manager itself, a dim line reads "This also closes Task Manager."
- **Buttons:** Cancel, then the action button named after the action ("End task", "End process tree", "End group"), as a kit primary button filled with `danger`, because ending a process cannot be undone.
- Escape or a click outside cancels. Enter does not confirm. Cancel has focus when the dialog opens.
- **Short window.** Everything between the title and the buttons is in the kit's scrolling dialog body (`dialog::body`). When the window is too short for it, that part shrinks and scrolls with the kit scrollbar while the title and the buttons stay in view; the 8-line item list inside it keeps its own scrolling.
- While the dialog is open, navigation keys are ignored, and samples keep arriving. The set to end is fixed when the dialog opens.

### Ending

- On confirm, each process is ended in the background. For a tree, the deepest processes go first, so a parent cannot respawn a child that is being ended. Each process is first checked against its identity:

| Per process | Outcome |
|---|---|
| Identity still running | ended with exit code 1 |
| Already exited, or the PID now belongs to another process | counted as ended, and the other process is not touched |
| Windows refuses (access denied) | counted as failed |

- When all are done, the status bar's left side reports the result:

| Result | Message |
|---|---|
| All ended, one | "Ended notepad.exe." in `text` |
| All ended, many | "Ended 14 processes." in `text` |
| Some failed | "Ended 13 of 14 processes. 1 could not be ended: access denied. It needs administrator rights." in `danger` |
| All failed | "Could not end lsass.exe: access denied." in `danger` |

- Ended processes leave the table at the next sample. The table does not remove them early or animate them.
- If the set includes Task Manager itself, it is ended last, after the others.

### Open file location

Explorer opens the executable's folder with the file selected. The status bar's left side reads "Opened the location of rustc.exe.". If Explorer cannot be started, it reads "Could not open the location: <reason>." in `danger`.

### Filter

- A kit text field sits in the title bar, 240 wide, to the left of "New group...". Its placeholder is "Filter processes", and its tooltip is "Filter by name, PID or command line  Ctrl+F". When the title bar is too narrow, "Task Manager" is cut short first, down to the breadcrumb's floor (88 on Processes, 104 on Performance), which keeps the current view's name whole; then the field shrinks to at least 140 wide. Below a window width of 880 the breadcrumb drops "Task Manager" and shows only the current view's name, "Restart as administrator" collapses to a 28 x 28 shield icon button with the same accessible label and tooltip, and the elevated "Administrator" label to a passive shield with the tooltip "Administrator", so at the 700 minimum every title-bar control stays whole.
- Ctrl+F focuses it with its text selected.
- The filter applies on every keystroke. It is a case-insensitive substring test, not a regex, against the image name, the PID as decimal text, and the command line.

| While the filter is not empty | Behaviour |
|---|---|
| A process row matches | shown |
| A process row does not match but has a matching descendant in its section | shown as an ancestor, name in `text_dim`, so the tree keeps its shape |
| Otherwise | hidden |
| Group header | always shown. The count reads "2 of 7 processes". With no visible members, the note reads "No processes match the filter." |
| "All processes" header | count reads "4 of 312 processes" |
| Status bar left | "Showing 4 of 312 processes." |

- Collapsed rows stay collapsed. A match inside a collapsed row is counted, but it stays hidden until the row is expanded.
- If the selected row is hidden by the filter, the selection moves to the first visible process row. With several rows selected, the focus moves to the first visible process row of the selection's own section (or its header), so the selection never spans two sections.
- Keys in the field:
  - Down or Enter moves focus to the table
  - Escape clears the filter and moves focus to the table
  - with the table focused, Escape clears a non-empty filter
- The filter is not saved.

### Keys

| Key | Action |
|---|---|
| Del | End task... on a process; End group... on a group header |
| Shift+Del | End process tree... |
| Enter | Open file location |
| Ctrl+F | Focus the filter |
| Escape | Close a menu, else cancel a dialog, else clear the filter |

## Data Flow

An action takes the selected row and resolves the target set from the current snapshot: one identity, an identity with its descendants, or a group's members. It fixes that list and shows it in the confirmation. On confirm, a background worker checks each identity, ends it, and returns an outcome per process. The app turns the outcomes into one status message. The filter text is an input to the flattening step: it decides which rows are visible and the "x of y" counts, without changing membership or the tree.

## Example Flows

Trigger: a build hangs, and the user selects the "Rust compilers" group header and presses Del.
Step 1: the dialog asks "End 14 processes in Rust compilers?" and lists `cargo.exe` and 13 `rustc.exe` in a list 8 lines high that scrolls to the rest.
Step 2: the user presses Enter. Nothing happens, because Cancel has focus and Enter never confirms. The user clicks End group.
Step 3: all 14 end, and the status bar reads "Ended 14 processes."
Result: at the next sample the group shows "No matching processes."

Trigger: the user selects `cargo.exe` in the group and presses Shift+Del.
Step 1: the title reads "End cargo.exe and its 16 child processes?". It counts the build scripts and `link.exe` from the real tree, not only the group's members.
Result: the whole build ends, deepest processes first.

Trigger: the user filters by `1234`.
Result: the process with PID 1234 shows, with its ancestors dimmed in "All processes". Any group containing it shows "1 of 3 processes". Other groups show "No processes match the filter."

Trigger: the user tries to end `lsass.exe` without elevation.
Step 1: the dialog lists it under the danger warning, and End task stays disabled until the checkbox is ticked.
Step 2: on confirm, Windows refuses.
Result: the status bar reads "Could not end lsass.exe: access denied." in `danger`, and nothing else happens.

Trigger: while the confirmation for PID 4410 is open, that process exits, and a new process reuses PID 4410.
Result: on confirm, the identity check sees a different start time and does not touch it. The status bar reads "Ended notepad.exe.", because the target is already gone.

## What Changes vs. Current System

| Aspect | Current | New |
|--------|---------|-----|
| Del | does nothing | End task on a process row; End group on a group header |
| Process row menu | Pin as group | End task, End process tree, Open file location, Pin as group |
| Group header menu | Edit, Move, Delete | End group added first |
| Title bar | New group, update speed | filter field, New group, update speed |
| Status bar | events, paused | also action results and the filter's "Showing x of y" |

## Definition of Done

- End task, End process tree and End group end exactly the confirmed set, and report the outcome in the status bar. Critical processes require the checkbox. A reused PID is never ended.
- Enter never confirms an ending, and Escape or a click outside cancels it.
- Open file location opens Explorer with the executable selected, and is disabled when the path is not available.
- The filter narrows the groups and the tree as described, with ancestors dimmed and the "x of y" counts right. Escape clears it.

## Decisions

| Question | Options considered | Decision | Why | Decided by |
|----------|--------------------|----------|-----|------------|
| Which actions? | End task; End tree or End group; Open file location; Priority and affinity | End task, End process tree, End group, Open file location | The user's choice | user |
| Is there a filter? | Yes; no | Yes, over name, PID and command line, in every section | The user's choice | user |
| Filter syntax? | Substring; regex | Case-insensitive substring | Groups are the regex feature; the filter is for quick finding | author's assumption |
| Does End process tree from inside a group use the group's tree or the real tree? | Group tree; real tree | Real tree | Ending `cargo.exe` without its `link.exe` and build scripts would leave orphans | author's assumption |
| Which button colour for ending? | Accent; danger | Danger | The baseline reserves the danger primary for irreversible actions, and ending a process cannot be undone | author's assumption, from the baseline |
| Keys? | — | Del end, Shift+Del end tree, Enter open location, Ctrl+Del delete group | Mirrors Disk Cleanup: Del for removal, Shift+Del for the larger variant, Enter for the file manager | author's assumption |
| Which processes are critical? | None; a fixed list; anything under `C:\Windows` | The fixed list in this stage | Those are the processes whose end crashes or restarts Windows. A whole-folder rule would warn about harmless ones such as `notepad.exe` | author's assumption |

## Problems

- **Dimmed ancestor names needed a kit change.** The kit's `tree_row` had no name colour, and adding a field to `TreeRow` would break Disk Cleanup's and Audio's struct literals. Resolved additively: the kit gained `table::tree_row_tinted(id, row, name_color, on_toggle)`, `tree_row` delegates to it, and `docs/ui-ux.md` moved to 2.13 (section 6 tree table entry and section 11 list). Left unstaged in the Disk Cleanup repository.
- **Status bar precedence.** The left side shows the last event, else "Showing x of y processes.", else the paused notice. Every filter edit clears the last event so the "Showing" line appears; an end or open-location result typed after that stays until the next filter edit.
- **Edge cases decided by the developer:** PID 0 (System Idle Process) is reported as "access denied" rather than "ended", because `OpenProcess` answers it with the same error as an exited process. `svchost.exe` whose path cannot be read counts as critical. An access-denied open re-checks identity with query-only access, so a reused PID owned by a protected process still counts as gone. A one-child tree reads "End cargo.exe and its child process?". All failed with several processes reads "Could not end 3 processes: access denied." Enter on a process without a path reports "Could not open the location: the executable path is not available." in danger.
- **Filter edges:** the filter text is trimmed. A kept row whose kept descendants are all filtered out is shown as a leaf. With the filter on, a selected row that disappears for any reason (filtered, exited, collapsed away) moves to the first visible process row.
- **Unverified in the running app:** Ctrl+F, typing in the filter, Shift+Del, Enter (Explorer), the context menus, the critical-process checkbox flow and clicking the filter inside the draggable title bar; the capture tool cannot send Ctrl chords, Shift+F10 or clicks. The filter logic was checked with a `__` probe of the model; ending and the PID-reuse guard with a `__` probe against a notepad the probe started.
- **Development note:** writing the screenshot's `target/debug/settings.json` replaced an existing dev settings file there.

## Docs Queue

- Ending processes: what End task, End process tree and End group do, the identity re-check, and where the code lives (`src/end_task.rs`, `src/end_actions.rs`, `src/end_dialog.rs`).
- The filter: what it matches and how sections show ancestors and counts (`src/model/filter.rs`, `src/filter_field.rs`).
