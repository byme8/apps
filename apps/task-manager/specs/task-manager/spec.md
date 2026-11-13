# Task Manager: a process viewer with pinned regex groups

## Problem

Windows Task Manager answers "what is running" but not "where are *my* processes". A Rust build spawns `cargo.exe`, many `rustc.exe`, build scripts and `link.exe`. They are spread through a list of 300 processes, and the list reorders every second. To watch a build you search, lose the search when you look away, and search again. There is no way to say "these processes matter to me, keep them together and always on screen".

## Solution

A new Windows desktop app, Task Manager, written in Rust with gpui (the UI framework of the Zed editor). It has two views behind a left navigation rail: **Processes** and **Performance**.

Processes shows every process as a parent/child tree with Name, PID, Started, CPU, Memory, Disk, GPU, GPU memory and Network columns, refreshed at a selectable speed. Columns can be resized, and the table scrolls horizontally when they no longer fit. Above the tree sit **pinned groups**. A pinned group is a named, user-defined regular expression tested against one chosen field of each process: its image name, full executable path or command line. The group always shows the processes that currently match, as a tree of matches, even when that means showing none. A process can belong to several groups. The full tree below the groups still lists every process, so a grouped process appears twice. Groups are kept in a settings file beside the executable. Rows can be multi-selected within one section at a time; the selection is tracked by process identity across samples, with one focused row. You can end a process, a process tree or a whole group, and open a process's file location. A filter field narrows everything on screen.

Performance shows history graphs for CPU, memory, each disk, each network adapter and each GPU, as Windows Task Manager does.

The look, layout metrics and interaction rules come from **ui-kit-gpui**, a Rust crate in the Disk Cleanup repository at `D:\m\DiskCleanup\crates\ui-kit-gpui`. Task Manager depends on it by path and uses Disk Cleanup's colour palette. Components this app needs that another app could reuse are built into the kit, not into the app: a multi-column table with tree rows and multi-select, a navigation rail, and a history graph.

| Layer | Where it lives | What it provides |
|---|---|---|
| Kit | `D:\m\DiskCleanup\crates\ui-kit-gpui` (another repository) | Theme, title bar, buttons, text field, menu, dialog parts, and the new table, rail and graph components |
| App | `D:\m\TheApp\TaskManager` | Sampling, the process tree, groups, actions, settings, the two views |

## Stages

In build order. Each stage is observable on its own once built.

| # | Stage | File | Depends on | Delivers |
|---|-------|------|------------|----------|
| 01 | Process tree | 01-process-tree.md | — | The app opens and shows a live, sortable parent/child process tree with Name, PID, Started, CPU, Memory and Disk, at a selectable update speed |
| 02 | Pinned groups | 02-pinned-groups.md | 01 | Regex groups pinned above the tree, created, edited, reordered and deleted in the app, and saved beside the executable |
| 03 | Actions and filter | 03-actions-and-filter.md | 02 | End task, end process tree, end group and open file location, each confirmed where destructive, and a filter field over the list |
| 04 | GPU and network columns | 04-gpu-and-network.md | 03 | GPU and Network columns; per-process network works when elevated, and "Restart as administrator" is offered otherwise |
| 05 | Performance view | 05-performance.md | 04 | A second view in the rail with 60-second history graphs and figures for CPU, memory, disks, network adapters and GPUs |

The riskiest assumption is that gpui can show a live tree of about 300 to 600 rows, rebuilt every 0.5 s, without stutter. Stage 01 tests it first. Per-process network through an elevated kernel trace is the least certain data source, and it is isolated in stage 04 so the rest does not wait on it.

## What Does NOT Change

- Disk Cleanup and Audio, the other apps on the kit, must look and behave exactly as before. A kit change is additive: new components and new optional parameters only, and no change to an existing value in the baseline.
- The kit's existing palette roles, scales and component values. Task Manager installs Disk Cleanup's palette unchanged.

## Out of Scope

- The other Windows Task Manager pages: App history, Startup apps, Users, Details, Services.
- Process priority and CPU affinity, suspend/resume, "Analyze wait chain", creating dumps, running a new task.
- Executable icons in rows.
- A light theme. The kit is dark only.
- Platforms other than Windows 11.
- Remembering the window size and position, and the collapsed state of process rows, between runs.
- Repository set-up (git, lint and build-check configuration). That is a separate project-configuration step.

## Decisions

| Question | Options considered | Decision | Why | Decided by |
|----------|--------------------|----------|-----|------------|
| What does the first version cover? | Processes and groups only; plus Performance; full Task Manager parity | Processes, groups, and a Performance view | The user wants graphs as well. The other pages are not part of the group feature | user |
| How are processes that match no group shown? | Flat sortable list; grouped by executable like Task Manager; parent/child tree | Parent/child tree | The user wants to see trees | user |
| Does a grouped process also stay in the main tree? | Main tree shows every process; main tree shows only unmatched ones | Every process. Groups are pinned views on top | Children that do not match, such as `link.exe` under `cargo.exe`, stay where you expect them. Removing members would break the tree's structure | user |
| Can a process be in several groups? | First matching group wins; every matching group | Every matching group | The user's choice. Group counts can overlap | user |
| Which columns? | CPU, Memory, PID; Started; Disk; Network; GPU | All of them, with Started (the process start time) after PID | The user's choice. Network and GPU are the costliest, so they come last (stage 04) | user |
| Can several rows be selected? | One row; multi-select | Multi-select as part of the kit table component; one section at a time, tracked by identity | The user's choice. Added during the build to stages 01 and 03, with no stage of its own | user |
| Which actions? | End task; End tree or End group; Open file location; Priority and affinity | End task, End process tree, End group, Open file location | The user's choice. Priority and affinity are out | user |
| Per-process network needs administrator rights. How is that handled? | Works unelevated with an offer to restart elevated; always elevate; no per-process network | Runs as a normal user. The Network column shows that it needs administrator rights, and "Restart as administrator" is offered | No UAC prompt on every start, and everything else works without elevation | user |
| How do the two views sit in the window? | Switch in the title bar; left navigation rail; one combined screen | Left navigation rail | The user's choice, as in Windows 11 Task Manager | user |
| How is the kit used? | Path dependency; a copied kit | Path dependency on `D:\m\DiskCleanup\crates\ui-kit-gpui` | The kit's documented adoption route, the one Audio uses. Kit changes land in the Disk Cleanup repository and its baseline document | user |
| Where do new reusable components go? | Into the kit; into the app | Into the kit: table with tree rows, navigation rail, history graph, a check mark on menu items | The Disk Cleanup repository's rule is that look-and-feel another app could use goes in the kit | author's assumption, following that rule |
| Which palette? | The app's own, from a new icon; Disk Cleanup's | Disk Cleanup's exact values | The user's choice: the apps look like one family | user |
| Where are settings stored? | `%APPDATA%`; beside the executable | `settings.json` beside the executable | The user's choice: portable | user |
| How fast does the list refresh? | 1 s with a pause; selectable speed | Selectable: High 0.5 s, Normal 1 s (default), Low 4 s, Paused | The user's choice, as in Task Manager's View menu | user |
| Is there a filter field? | Yes; no | Yes, over name, PID and command line, applied to the groups and the tree | The user's choice | user |
| What does a group's regex test? | One field chosen per group; name only; any field | Each group chooses one: process name, executable path or command line. The default is process name | Two `node.exe` processes differ only by command line, so one fixed field is not enough | user |
| Is matching case-sensitive? | Insensitive by default; sensitive | Insensitive by default. A group can opt into case-sensitive matching | Windows image names are case-insensitive: `RUSTC.EXE` is `rustc.exe` | user |

## Open Questions

| Question | Why it is open | What depends on it | Must be answered by |
|----------|----------------|--------------------|---------------------|
| The kit's open question 9 (text sits 1.3 points high in Bahnschrift) and question 8 (row density) also apply here | Unsettled in the kit. The kit's rule is that they are not settled silently by an app | Nothing blocks. Task Manager uses the kit as it is | during implementation; raise them rather than decide them |
