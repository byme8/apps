# Stage 04: GPU and network columns

status: deferred

## Goal

The process table gains GPU and Network columns. GPU works for every user. Per-process network needs administrator rights:

- unelevated, the Network cells show `—`, the header explains why, and the title bar offers "Restart as administrator"
- elevated, the Network column shows each process's send plus receive rate

To observe it:

- play a video: its process shows GPU use
- click "Restart as administrator" and accept the Windows prompt: a new elevated window opens with the same groups, and a download shows up in its process's Network cell

## Context

Task Manager is a Windows desktop app that replaces Windows Task Manager for everyday use. Its main feature is pinned groups: named regular expressions whose matching processes stay together above the process tree. The user asked for the same columns as Windows Task Manager, including GPU and Network. They come last among the process columns because they need Windows data sources beyond the per-process counters the earlier columns use:

- GPU utilisation per process comes from the Windows performance counters for GPU engines, which an ordinary user can read.
- Per-process network traffic comes from a kernel network event trace (ETW), which Windows only lets an administrator start.

The user decided that the app runs as a normal user and offers elevation, instead of asking for administrator rights on every start.

The interface is built on **ui-kit-gpui** (the "kit"), a Rust crate in the Core repository at `D:\m\TheApp\Core\ui-kit-gpui`. Its baseline document `docs/ui-ux.md` sets these rules:

- one hue per meaning: accent is amount, danger is warning
- every control a user acts on has a tooltip, a role and a label
- the title bar carries global actions

## Starting Point

When this stage begins, the app already does the following.

**Window.** It opens a window with:

- the top row: the breadcrumb "Task Manager › <view>", then a filter field, a "New group..." button and the update-speed selector ("Normal ⌄") before the window buttons
- a 52-wide navigation rail with one item, Processes
- a status bar: the last event or action result on the left; process count, CPU and memory on the right

**Sampling.** A sampler off the UI thread takes a full snapshot at the chosen speed (High 0.5 s, Normal 1 s, Low 4 s, Paused). Each process carries:

- its identity: PID plus start time, because Windows reuses PIDs
- parent PID, image name, executable path and command line
- CPU as a share of the whole machine, Memory as the private working set, and Disk as read plus write bytes per second

**The table** is one scrolling kit table:

- columns Name (tree-indented, with chevrons), PID (64 wide), Started (100), CPU (88), Memory (104), Disk (104)
- numbers right-aligned with units in a per-column slot, 24 points by default, 0 for PID and Started, 14 for CPU, 32 for Disk
- header cells show the label, the machine total in `text_dim` 11.5, and a sort arrow on the active column
- header click or Ctrl+S sorts siblings at every level

**Sections.** The table holds pinned group sections, then "All processes", the full parent/child tree. A group is a regex tested against one chosen field; its members are nested under the nearest matching ancestor, and its header shows the name and the member count.

**Other features.**

- End task, End process tree and End group, each confirmed in a danger dialog.
- Open file location.
- A substring filter.
- When ending fails for lack of rights, the status bar reads "... It needs administrator rights."

**Settings** live in `settings.json` beside the executable, written atomically.

## Constraints

- **Kit boundary and baseline sync.** Reusable look-and-feel goes in the kit, in the Core repository. Each kit change:
  - is additive, so Disk Cleanup and Audio build and look the same
  - updates `D:\m\TheApp\Core\docs\ui-ux.md` in the same change (section 6 entry, section 11 list, values copied from code, version and date bumped)

  A new glyph, such as a shield, is added to the kit's glyph list.
- **No UAC prompt unless the user clicks.** The executable's manifest requests the invoker's level; it never requires administrator rights.
- **A missing data source never breaks the table.** If GPU counters or the network trace are unavailable, only that column shows `—`.
- **Out of this stage:** the Performance view. Per-process GPU memory was added later as the GPU memory column below; its Performance-view charts are in stage 05.

## Behavioral Details

### Columns

The new columns are appended after Disk, and all join the Ctrl+S sort cycle: Name, PID, Started, CPU, Memory, Disk, GPU, GPU memory, Network.

| Column | Width | Value | Header total |
|---|---|---|---|
| GPU | 88 | per process: the utilisation of its busiest GPU engine, as "%" with one decimal, unit slot 14 as CPU | the busiest engine across the machine, "GPU 23.0 %" |
| GPU memory | 116 | per process: dedicated GPU memory summed over every adapter, formatted like Memory (MB with one decimal below 1 GB, GB with two from 1 GB); 0 shows "0 MB" in `text_dim` | the sum over processes whose statistics could be read, "812 MB" or "1.42 GB" |
| Network | 104 | per process: bytes sent plus received per second since the previous sample, as Kbps below 1 Mbps and Mbps from 1 Mbps, with one decimal | machine total send plus receive |

- **GPU per process.** For each GPU and each engine type (3D, Copy, Video Decode, Video Encode, Compute and so on), add up the process's utilisation across that engine type's instances. The process's GPU value is the largest of those sums. This is how Windows Task Manager computes it, so the numbers agree.
- **GPU memory per process.** The source is the D3DKMT process segment statistics: committed bytes in the non-aperture segments of each adapter, per adapter LUID, with the process opened with `PROCESS_QUERY_INFORMATION`. The column adds a process's dedicated bytes over all adapters. A process that cannot be opened, or whose statistics every adapter refuses, is unknown, not 0. It is a level, not a rate, and sorts largest first on the first click. The sort is saved in settings like the others.
- **Rates.** GPU and Network are rates over the interval between samples. In a process's first sample they show 0.
- **Network units.** Network is in bits per second, as Windows Task Manager shows it, unlike Disk, which is in bytes.

### Availability

| Data source state | Cells | Header |
|---|---|---|
| GPU counters available | values | total |
| GPU counters missing, for example with no WDDM 2.0 driver or inside some virtual machines | `—` in `text_dim` | "GPU" with the tooltip "GPU counters are not available on this machine." |
| GPU process memory statistics missing | `—` in `text_dim` | "GPU memory" with the tooltip "GPU process memory statistics are not available on this machine." |
| Process not readable (protected processes such as Secure System, Registry, Memory Compression and csrss, or any process unelevated) | `—` | total excludes it; the column tooltip and the GPU detail pane note read "N processes not readable", with "Restart as administrator to read more." added only when unelevated |
| Network trace running (elevated) | values | total |
| Not elevated | `—` in `text_dim` | "Network" with the tooltip "Per-process network needs administrator rights. Use Restart as administrator." |
| Elevated, but the trace could not start | `—` | the tooltip "The network trace could not start: <reason>.". The status bar shows the same once, in `danger` |

When a whole column has no data (its total is missing: GPU counters missing, GPU memory statistics missing, or Network not measured), its cells and total use a unit slot of 0, so `—` sits on the column's right edge. In a column where only some processes are unreadable, `—` keeps the column's unit slot and sits on the numbers' edge.

Groups and the filter work on these columns like any other. Sorting by an unavailable column keeps the previous order.

### Elevation

- When the app is not elevated, the title bar shows a kit quiet button "Restart as administrator", with a shield glyph, to the left of the filter field. Its tooltip is "Restart as administrator to see per-process network". Below a window width of 880 (`TITLE_COMPACT_WIDTH`) it collapses to a kit icon button with the shield alone, keeping its accessible label and tooltip; the elevated "Administrator" label collapses the same way to a passive shield in `text_dim` with the tooltip "Administrator".
- Clicking it starts the same executable through the Windows elevation prompt (UAC):

| Outcome | Result |
|---|---|
| Accepted | The new elevated instance starts and opens its window. Then the current instance closes. Both read the same `settings.json`, so groups, speed and sort carry over |
| Declined | Nothing changes. The status bar reads "Still running without administrator rights." |
| Start fails | The status bar reads "Could not restart as administrator: <reason>." in `danger` |

- **Settings handover.** The old instance writes any pending settings before starting the new one.
- **Elevated instance.** The button is replaced by a dim 11.5 label "Administrator". Ending a process that needed rights now works.
- **Status bar hint.** The status bar's "It needs administrator rights." hint after a failed end gains " Use Restart as administrator." when not elevated.

### Network trace

- While elevated, the app runs one kernel network trace session for its lifetime. It is started with the app and stopped when the app closes.
- The session has a fixed name. If a session with that name is left over from an earlier instance that crashed, it is stopped and replaced at start.
- Events are attributed by PID and summed per sampling interval. Traffic of a process that exited during the interval is dropped.

## Data Flow

The sampler gains three inputs, all read at each tick:

- the GPU engine counters, keyed by PID and engine
- the graphics kernel's process segment statistics (dedicated and shared), keyed by PID and adapter LUID, read in the same place as the engine counters
- the network trace's byte totals per PID since the last tick, collected on its own thread

It turns both into per-process rates on the same snapshot as CPU, Memory and Disk, together with the availability state of each source. The table draws them like the other numeric columns. The elevation button starts the new instance and, on success, closes the current window.

## Example Flows

Trigger: the user starts the app normally, and a video plays in a browser.
Step 1: the browser's GPU process shows "12.0 %" in GPU, and the GPU header total reads "GPU 15.0 %".
Step 2: every Network cell shows `—`. The header tooltip explains why, and the title bar shows "Restart as administrator".

Trigger: the user clicks "Restart as administrator" and accepts the prompt.
Step 1: an elevated window opens with the same groups and sort, and the first window closes.
Step 2: the title bar shows "Administrator". A running download shows "48.2 Mbps" on its process.
Result: sorting by Network puts the download's process first among its siblings.

Trigger: the user declines the prompt.
Result: the first window stays, and the status bar reads "Still running without administrator rights."

Trigger: the app runs in a virtual machine without GPU counters.
Result: the GPU column shows `—` everywhere with the explaining tooltip, and nothing else changes.

## What Changes vs. Current System

| Aspect | Current | New |
|--------|---------|-----|
| Columns | Name, PID, Started, CPU, Memory, Disk | also GPU, GPU memory and Network |
| Ctrl+S cycle | six columns | nine columns |
| Title bar | filter, New group, update speed | "Restart as administrator" or "Administrator" first |
| Elevation | none | optional restart through UAC; a network trace while elevated |
| Access-denied hint | "It needs administrator rights." | adds " Use Restart as administrator." when not elevated |

## Definition of Done

- GPU values appear for a process playing video, and agree with Windows Task Manager's GPU column for that process to within a few percent.
- Unelevated: Network shows `—` with the tooltip, and "Restart as administrator" is shown. Accepting the prompt opens an elevated instance with the same settings and closes the old one. Declining leaves it running with the status message.
- Elevated: a download shows its rate in Network. Closing the app stops the trace, and the next elevated start succeeds without a leftover-session error.
- Missing GPU counters or a failed trace show `—` in that column only.

## Decisions

| Question | Options considered | Decision | Why | Decided by |
|----------|--------------------|----------|-----|------------|
| Columns? | — | GPU and Network included | The user asked for every Task Manager column | user |
| Per-process network needs admin. How is that handled? | Works unelevated and offers a restart; always elevate; drop the column | Works unelevated, with `—`, an explanation, and "Restart as administrator" | No prompt on every start; everything else works unelevated | user |
| How is GPU per process computed? | Sum over all engines; the busiest engine | The busiest engine type, summed over its instances | It matches Windows Task Manager, so the two agree | author's assumption |
| Which unit for Network? | Bytes per second; bits per second | Bits per second | Windows Task Manager and network speeds use bits | author's assumption |
| A per-process GPU memory column? | No column; dedicated; dedicated plus shared | Yes: "GPU memory", dedicated, right after GPU, in the Ctrl+S cycle and saved like other sorts | Dedicated memory is what runs out on the card; shared is shown per adapter in the Performance view | user |
| What happens to the old window after elevation? | Keep both; close the old one | Close it once the new one has started | Two instances would both write `settings.json` | author's assumption |

## Problems

- The session that built this stage was not elevated and nobody could accept a UAC prompt. The elevated paths — the network trace and its values, the "Administrator" label, the restart handover (accept, decline, start failure), the trace stop on exit and the stale-session replacement — were checked only by build, lint and reading the code. They are unverified.
- `shell.rs` sat at the 256-line limit; the status bar moved unchanged to `src/status_bar.rs` so the stage's fields fit.
- If the app quits while the network trace is still starting, the stop finds no session and the trace thread starts one afterwards; it is left running until the next elevated start replaces it. Not fixed: the window is seconds wide and the next start recovers.
- The header tooltip is attached by the app (`header_cell` already returns a `Stateful<Div>`), so the kit's `HeaderCell` did not change.

## Docs Queue

- Task Manager: where GPU and network data come from (PDH GPU Engine counters; D3DKMT process segment statistics for GPU memory; a private ETW session with Microsoft-Windows-Kernel-Network while elevated) and where the code lives (`src/sample/gpu.rs`, `src/sample/gpu_memory.rs`, `src/sample/net.rs`).
- Task Manager: elevation (Restart as administrator, settings handover) and where it lives (`src/elevation.rs`, `src/admin.rs`).
