# Stage 06 — Second window

status: pending

## Scope

R16 in full, R17; D9, D16. Its demo is the Goal.

## Files

- `src/ui/shell/`: what belongs to the process (store, connection, harnesses, running threads, idle clock, quitting) moves out of `Shell` into one shared entity; a window keeps its sidebar, tabs, dialogs and focus.
- `src/main.rs`, and the request between processes from stage 1: it now opens a window.
- `src/macos/`: quitting from the Dock with several windows.
- `src/store/`: tabs, active tab and width per window.
- `docs/ui-ux.md`: windows, with a new version.
- `apps/harness/CLAUDE.md`, `specs/harness/spec.md`: propose the text that follows from D9; written after approval.

## Steps

1. Split `Shell` first, with one window and no change that can be seen; the snapshots must stay the same.
2. A pane belongs to one window. Clicking a thread that is open elsewhere brings that window up and selects its tab.
3. Closing one of two windows: its working threads go on, without a tab, and are listed in the other window. Closing the last one asks as today. Quitting asks once, for all windows.
4. A closed window's tabs with unsent text keep it, as a closed tab does today.
5. A restart brings back every window that was open at quitting, with its tabs.
6. Settings and the console stay single windows.
7. A `--folder` given to the second start opens its draft in the new window.
8. Removing a thread that is open in the other window closes its tab there.

## Demo

The Goal, in the installed app with Claude Code and in `--fake` with both fake agents.

## Exit criteria

- R16: a second start gives a second window; one Harness process and one server run.
- R17: a new thread, a rename of a group and a removal in one window show in the other within a second; a thread can never be typed into from two windows.
- Closing one window during a turn stops nothing; the reply is complete in the other window.
- Quitting with working threads in both windows asks once and names all of them; afterwards no process is left.
- After a restart both windows are back.
- The Goal works from start to finish, the search of the data folder after the removal included.
