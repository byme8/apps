# Stage 05: Performance view

status: implemented and building; build-check passes except the startup snapshot on time (not accepted, see Problems); awaiting review

## Goal

The navigation rail gains a second item, Performance. It shows a list of devices on the left: CPU, memory, each disk, each network adapter and each GPU. Each device has a current value and a small graph. On the right, the selected device gets a large 60-second history graph and its figures. To observe it, press Ctrl+2. CPU is selected and its graph moves with each sample. Start a large build and the graph climbs. Press Down to see Memory, and Ctrl+1 to return to Processes.

## Context

Task Manager is a Windows desktop app that replaces Windows Task Manager for everyday use. Its main feature is pinned groups of processes in the Processes view. The user also wants Windows Task Manager's Performance page: utilisation history for CPU, memory, disk, network and GPU.

The interface is built on **ui-kit-gpui** (the "kit"), a Rust crate in the Core repository at `D:\m\TheApp\Core\ui-kit-gpui`. Its baseline document `docs/ui-ux.md` sets these rules:

- a quantity is drawn as a mark as long as the quantity
- accent means amount
- selection and hover are neutral
- a number and its unit are separate marks
- something moves only because the person acted, and nothing animates on its own; new samples are data, so they step without tweening

## Starting Point

When this stage begins, the app already does the following.

**Window.** It opens a 1300 x 800 window with:

- the top row: the breadcrumb "Task Manager › <view>", then "Restart as administrator" (or an "Administrator" label when elevated), a filter field, a "New group..." button and the update-speed selector ("Normal ⌄")
- a 52-wide navigation rail on the left, a new kit component: `panel` fill, 1-point `line` on its right edge, 44 x 40 items with a 17-point glyph; resting `text_dim`, hover `raised_hover`, current `select` fill with a `text_strong` glyph; each item has a tooltip with its key and role tab. Its one item is Processes (Ctrl+1)
- a status bar: the last event on the left; process count, CPU and memory totals on the right

**Sampling.** A sampler off the UI thread takes a snapshot at the chosen speed: High 0.5 s, Normal 1 s (default), Low 4 s, Paused. Ctrl+P pauses or resumes, and F5 samples once. The snapshot holds:

- every process with its start time, CPU, Memory, Disk, GPU and Network
- machine totals: CPU share, memory in use and total, disk throughput, the busiest GPU engine, and network send plus receive

**Processes view.** It shows pinned regex groups above an "All processes" parent/child tree, in a kit table.

**Settings** live in `settings.json` beside the executable, written atomically, with unknown fields kept.

## Constraints

- **Kit boundary and baseline sync.** The history graph is reusable, so it is a new kit component. The device list and its layout are an app pattern. Each kit change:
  - is additive, so Disk Cleanup and Audio build and look the same
  - updates `D:\m\TheApp\Core\docs\ui-ux.md` in the same change (section 6 entry, section 11 list, values copied from code, version and date bumped)
- **No elevation is needed for anything in this view.** Machine-wide network totals per adapter are readable by an ordinary user.
- **The Processes view does not change.** Its groups, filter and actions behave as before. The filter field and "New group..." are hidden while Performance is shown, because they act on processes. The status bar's right side shows only the process count on Processes, where the table header carries the totals, and "312 processes", "CPU 12 %", "Memory 14.2 of 31.9 GB" (18 apart, `text_dim`) on Performance.
- **Out of this stage:** App history, Startup apps, Users, Details, Services; copying figures; per-process figures in this view.

## Behavioral Details

### Navigation

- The rail gains Performance, with a chart glyph, under Processes. Its tooltip reads "Performance  Ctrl+2".
- Ctrl+1 and Ctrl+2 switch views, and so does a click.
- The new view fades in over 240 ms, as Disk Cleanup's screen changes do.
- Each view keeps its own selection and scroll while the other is shown.
- The current view is saved in settings and restored at start.

### History

- One history point per device is recorded at every sample, from the moment the app starts, whichever view is shown.
- A graph spans the last 60 seconds of wall-clock time. Points older than that are dropped, except the newest one before the window's start, which is kept so the line and fill reach the graph's left edge (clipped there) once 60 s of history exist. That point is kept only while it is less than 1.5 sample intervals of the current speed before the window's start (none while paused), so after a pause the graph starts empty on the left instead of drawing a flat line across the gap. Hover, tooltips and the auto scale use only points inside the window. At Low speed a graph holds 15 points; at High, 120.
- While paused, no points are added, and the graphs stand still.
- A new point appears at the right edge, and the graph steps left by one sample. There is no tween.

### Device list (app pattern)

The list is 260 wide on `panel`, with a 1-point `line` on its right edge; when the window is narrower than 900 it is 180 wide and its entries leave out the mini graph. Entries are in this order:

| Entry | Shown when | Second line, `text_dim` 11.5 |
|---|---|---|
| CPU | always | "12 % · 3.8 GHz" |
| Memory | always | "14.2 of 31.9 GB (45 %)" |
| Disk N (C: D:) | one per physical disk, numbered as Windows numbers them, with its volume letters | "3 %", the active time |
| Adapter name, such as "Ethernet" or "Wi-Fi" | one per adapter that is up | Windows Task Manager's short form: "S: 714 R: 4.1 Mbps", whole numbers from 100 up and one decimal below 100, each value scaled to Kbps, Mbps or Gbps on its own (never bps; an idle value reads "0"); when the two units differ each value carries its unit, "S: 714 Kbps R: 4.1 Mbps" |
| GPU N | one per GPU | "7 %", the busiest engine |

- Each entry is 64 high with 10 x 8 padding; in the narrow list, without the mini graph, it is 48 high with 10 x 4 padding, which still holds the two text lines (about 21 + 19). The device name is in strong 13.5. The second line sits beside a 72 x 36 mini graph of the same history, drawn by the kit graph without labels or grid.
- Selected entry: `select` fill with a 1-point `line_strong` outline. Hover: `raised_hover` fill.
- Up and Down move the selection, and a click selects. CPU is selected by default.
- When a device disappears, such as an unplugged USB disk or an adapter going down, its entry is removed at the next sample. A removed selection moves to CPU. A new device is added in its place in the order.

### Detail pane

- The pane has 14 padding (the kit's `space::EDGE`). At the top, one header row centred vertically: the device name in strong 20 with, under it, the model in `text_dim` 11.5, such as "AMD Ryzen 9 7950X" or "Samsung SSD 990 PRO 2TB"; both truncate with an ellipsis when the row is too narrow, so a long adapter name never pushes the header controls out. The name of an adapter or GPU comes from Windows.
- The detail pane scrolls back to the top when another device is selected.
- Below it is the large kit history graph, filling the width, at least 144 high; a disk's second graph of read and write rates is at least 120 high. When the window's viewport is less than 520 high these minimums drop to 104 (graphs, per-application chart included) and 96 (rates), so at 700 x 400 the live figures are not hidden under the status bar. CPU, Memory and GPU have no device-wide graph: their only chart is the per-application chart, which takes its place and grows to fill the pane.
- The figures are two grids. Live figures (strong 15 in `text_strong`) are in the first, under the chart; fixed device facts (regular 13.5 in `text`) are in the second, last in the pane. Each keeps the order of the table below. Both draw a value with the kit's `value_pair`: the unit in `text_dim` 11.5 sits on the number's baseline and is left out when the figure has none; text facts (adapter name, driver version, volumes) are one truncated line spanning two columns, with the full text in a tooltip. Labels are `text_dim` 11.5, truncated with an ellipsis. Each grid has as many columns as fit at least 120 wide with a 10 gap, from 1 to 4, measured from the pane's width.
- Pane order: header; the chart group (the chart, or the logical-processor grid, or a disk's two graphs; then the per-application legend and the not-readable note); the live figures; the fixed figures. Parts of the chart group are 6 apart; the header, the chart group and the two figure grids are 16 apart. The live figures follow the legend, so expanding legend rows moves them down.
- **CPU** has a toggle at the right end of the header row: the kit segmented control "Overall" / "Logical". It switches between the per-application chart and a grid of small graphs, one per logical processor, at least 120 x 60 each, in as many columns as fit. The choice is saved.

| Device | Graph y-axis | Live figures | Fixed figures |
|---|---|---|---|
| CPU | per-application chart, fixed 0–100% | Utilisation, Speed, Processes, Threads, Handles, Up time | Base speed, Sockets, Cores, Logical processors |
| Memory | per-application chart, auto-scaled | In use, Available, Committed (used of limit), Cached, Paged pool, Non-paged pool | Total, Speed, Slots used |
| Disk | 0–100% active time, plus a second graph of read and write rates under it, auto-scaled | Active time, Read speed, Write speed | Capacity, Volumes |
| Network adapter | auto-scaled, send and receive as two lines | Send, Receive | Adapter name, Connection type, IPv4 address, IPv6 address |
| GPU | per-application dedicated memory chart, auto-scaled | Utilisation, Dedicated GPU memory (used of total), Shared GPU memory (used of total) | Driver version, Physical location |

- A figure that cannot be read on this machine shows `—`. The row stays, so the grid does not shift.

### GPU memory (GPU detail pane)

Under the header; utilisation and dedicated and shared memory remain in the live figures grid:

- **Per-application chart.** The kit stacked-area graph, captioned in its top label row, left, in `text_dim` 11.5 and truncated: "Dedicated memory by application · 1.4 GB used by processes", with the scale's top value at the right. It is the kit stacked-area graph of dedicated GPU memory per application over 60 s, at least 144 high and growing to fill the pane, auto-scaled (1024 base, 64 MB floor).
  - An application is an executable name: all processes with that name on this adapter sum into one band. A process using several adapters counts on each adapter's chart with that adapter's share.
  - The top 8 applications by current dedicated memory get bands, coloured from the kit's categorical palette; the rest sum into "Other" in the categorical neutral, stacked last. A freed band (a member's application exited or dropped below rank 10, or fewer than 8 members exist) is taken at once by the top-ranked application that is in the top 8 without a band. When all 8 bands are taken, an application in the top 8 without a band evicts the lowest-ranked member, and its colour slot goes to the newcomer, only when it has been in the top 8 for 3 consecutive samples, or its dedicated memory is at least 25% above the lowest member's; a sample outside the top 8 resets its count. Two applications trading ranks 8 and 9 within 25% of each other therefore never change a band's owner. A member stays a member until it drops below rank 10 or is evicted, and each member keeps its colour slot for as long as it remains a member, so bands do not recolour when ranks 9 and 10 flap. Band order is kept while the set of members is unchanged; when the set changes, bands are re-ordered by current dedicated memory. An application that leaves the bands takes its whole past into "Other": the history is stored per application and classified against the current members, so the chart shows it under "Other" for the entire 60 s window. This is accepted.
  - Processes with no dedicated memory are left out.
- **Legend list** directly under the chart, one row per band, 22 high: a chevron, a 10 x 10 swatch of the band colour, the app name, the process count ("12 processes"; "Other" shows "5 apps"), dedicated memory, and its share of the used total. Memory and share are drawn as number and unit, the number right-aligned and the unit in a fixed slot (24 for sizes, 14 for "%"), as in the Processes table, so mixed units line up.
  - A header row above the rows, with the same cell widths, in `text_dim` 11.5 medium weight with a 1-point `line` under it, not interactive: empty over the chevron and swatch, then "Application", "Processes", the measure ("Memory" on GPU and Memory, "CPU" on CPU) and "Share". A header that does not fit its cell is cut with an ellipsis.
  - The legend spans the chart's width. Its rows' text lines up with the chart's left edge; their 6-point inset and hover fill sit in the margin outside the chart.
  - Clicking a row selects it (`select` fill, half strength while Performance is not focused, with the chevron and name in `text_strong` and the count, memory and share in `text`) and expands or collapses it. Right and Left expand and collapse the selected row while Performance has focus; Up and Down still move between devices.
  - An app row expands to its processes: "PID 1234", "shared 12 MB", dedicated memory. "Other" expands to the apps it contains, each with its count, memory and share. A child row's name starts at the same x as its parent's name.
- **Hover.**
  - Hovering the chart highlights the band under the pointer: that band's fill is brighter (alpha 0.85) and edged by a 2-point `text_strong` outline, the others dim (fill 0.16, edge 0.35), so the highlight does not rely on colour alone. Its legend row gets the `raised_hover` background, its name turns `text_strong` and its count, memory and share turn `text`.
  - The tooltip reads "chrome.exe · 12 processes · 1.4 GB · 23 s ago". "Other" highlights as one band, and its tooltip lists its top 3 apps: "Other · 5 apps · 300 MB · a.exe, b.exe, c.exe · 23 s ago". Above all bands it reads "Total 2.1 GB · 23 s ago".
  - Hovering a legend row highlights its band in the chart the same way.
  - The vertical hover rule and the age readout stay, as in the history graph.
- **Statistics missing.** If the graphics kernel reports no adapter memory statistics, the chart and legend are replaced by the note "Per-application GPU memory is not available: the graphics kernel did not report memory statistics for this adapter." The sampler keeps the last good per-process list and the not-readable count until 3 consecutive reads fail, so one failed tick does not flash the note or the column's `—`.
- **Not-readable note.** Under the chart a `text_dim` 11.5 line "N processes not readable" counts processes the graphics kernel cannot be asked about, which includes protected ones (Secure System, Registry, Memory Compression, csrss) even when elevated. When not elevated it continues "Restart as administrator to read more." The GPU memory column's tooltip carries the same text.

### Memory by application (Memory detail pane)

Under the header, a stacked-area chart captioned "By application · 18.2 GB used by processes" in its top label row, showing of **private working set** per application over 60 s. It is the GPU per-application chart with the metric swapped, from the same code: the same grouping by executable name, top 8 bands with stable colour slots, eviction debounce and "Other", the same palette, auto scale (1024 base, 64 MB floor) with its top label, legend (app → processes as "PID 1234" and private working set; "Other" → apps), hover both ways, and tooltip ("chrome.exe · 12 processes · 1.4 GB · 23 s ago"). Processes whose memory cannot be read are left out and counted in an "N processes not readable" note under the chart, as for GPU. The legend's selection, expansion and Right/Left keys work as on the GPU pane.

### CPU by application (CPU detail pane)

Under the header and the logical-processor toggle, the same per-application chart captioned "By application · 14.5 % used by processes", with each process's CPU share as the metric. The scale is fixed at 0–100 % with the top label "100 %"; values, legend and tooltip read in percent with one decimal ("chrome.exe · 12 processes · 6.2 % · 23 s ago"). Processes at 0 % are left out, and processes with no CPU reading are counted in the not-readable note. The total is the sum over processes, so it can differ from the overall CPU figure: kernel time is not charged to a process, and the two are sampled differently.

### Application menu (CPU, Memory and GPU panes)

Right-clicking a band in the per-application chart, or an app row of its legend, opens a context menu for that application: "End task...", "End process tree...", then after a separator "Open file location" (of the application's largest process; disabled with no path) and, after another separator, "Pin as group...". The end items act on every process of the application through the usual end confirmation, which lists them; a single process gets the single-process title. "Other" has no menu.

### Stacked-area graph (new kit component, `stacked::stacked_graph`)

- The history graph's frame, grid, labels, hover rule and tooltip box, reused. Bands share one time axis and are stacked bottom-up in the order given; each is filled in its colour at alpha 0.55 with a 1-point edge in its colour.
- The caller passes a highlighted band (from its legend) and a describe function for the tooltip text; the kit appends the age. The kit returns the band and sample under the pointer, so the caller can highlight its legend row.
- Role image, labelled by the caller.

### History graph (new kit component)

- A plot on `canvas` with a 1-point `line` frame and radius 4. Its grid has 10 vertical and 4 horizontal 1-point `line` rules.
- The series is drawn as a 1-point `accent` line over an accent fill at alpha 0.20 down to zero.
- A second series, as in the disk rates or network receive, is drawn as a 1-point `text` line with no fill, with a legend under the graph in `text_dim` 11.5 ("Read" and "Write", or "Send" and "Receive"), so colour is not the only key.
- Labels in `text_dim` 11.5: "60 seconds" at the bottom left, "0" at the bottom right, and the scale's top at the top right.
- **Scale.** A fixed 0–100% scale, or an auto scale whose top is the largest value in the window, rounded up to the next 1, 2 or 5 step of its unit, at least 1 Kbps or 1 KB/s.
- **Hover.** A 1-point `line_strong` vertical rule appears at the hovered point, with a tooltip of its value or values and its age, "12.3 % · 14 s ago".
- The graph has role image and a label of the device and its current value, for example "CPU, 12 percent".

### Keys

| Key | Action |
|---|---|
| Ctrl+1 / Ctrl+2 | Processes / Performance |
| Up / Down | Previous / next device |
| Right / Left | Expand / collapse the selected row of the application legend on the CPU, GPU and Memory panes; on other panes they do nothing |
| Ctrl+P, F5 | as in Processes: pause or resume, update now |

The Processes-only keys (Del, Enter, Ctrl+F, Ctrl+N and the rest) do nothing in Performance.

## Data Flow

The sampler adds machine-level readings to each snapshot:

- per logical processor CPU, CPU speed, and process, thread and handle counts
- memory composition
- per physical disk active time and read and write rates
- per adapter send and receive
- per GPU engine utilisation and adapter memory
- per process and adapter dedicated and shared GPU memory, from the graphics kernel's per-process segment statistics, as Windows Task Manager reads them: `D3DKMTQueryStatistics` with `D3DKMT_QUERYSTATISTICS_PROCESS_SEGMENT`, per adapter LUID and process handle. A process's committed bytes in the adapter's non-aperture segments are its dedicated memory, in aperture segments its shared memory. Processes that cannot be opened unelevated (dwm.exe, services, other users) are unknown: they are left out of the chart and show no value in the column, rather than 0. Read on the sampler thread with the GPU engine counters. The app groups them per adapter by executable name into a 60-second per-application history.
- each process's private working set, already in the process list, which the app groups by executable name into a 60-second per-application history for the Memory pane; a process with no reading counts as not readable.

The app appends each reading to a 60-second history per device. Fixed figures are read once at start: CPU model and topology, memory total, speed and slots, disk capacity, adapter addresses, GPU driver and location. Adapter addresses are refreshed when an adapter changes state. The device list and detail pane draw from the histories and the latest snapshot, and the kit graph draws a history it is handed.

## Example Flows

Trigger: the user presses Ctrl+2 after the app has run for two minutes at Normal speed.
Step 1: Performance fades in with CPU selected. Its graph is already full with 60 points, because history is recorded in every view.
Step 2: each second a point appears at the right, and the graph steps left.
Result: Up time and Processes update each sample.

Trigger: the user clicks "Logical" in the CPU header's toggle.
Result: 32 small graphs fill the area in rows, one per logical processor. The choice is saved.

Trigger: the user selects Ethernet during a download.
Step 1: the graph scales its top to 50 Mbps, because 48 Mbps is the highest value in the window.
Step 2: the download ends. Once the high values have left the 60-second window, the scale drops to the new peak.

Trigger: a USB disk shown as "Disk 2 (E:)" is unplugged while selected.
Result: at the next sample its entry is gone, and CPU is selected.

Trigger: the user pauses with Ctrl+P on Performance.
Result: graphs stop moving, and the status bar reads "Paused. Press Ctrl+P to resume."

## What Changes vs. Current System

| Aspect | Current | New |
|--------|---------|-----|
| Rail | Processes | Processes, Performance |
| Snapshot | processes and a few machine totals | also per-core CPU, memory composition, per-disk, per-adapter, per-GPU readings |
| History | none | 60 seconds per device, from start |
| Title bar in Performance | — | the filter and "New group..." are hidden |
| Kit | — | history graph component |
| Settings | speed, sort, groups | also the current view and the CPU graph mode |

## Definition of Done

- Ctrl+2 and the rail item open Performance. Every device present on the machine is listed, with live values that agree with Windows Task Manager's Performance page to within a few percent.
- Graphs hold 60 seconds at every speed, stand still while paused, and are already filled on first opening.
- The CPU logical-processor grid, auto scales, hover tooltips and device add or remove behave as described.
- The baseline document has the history graph entry, with a bumped version.

## Decisions

| Question | Options considered | Decision | Why | Decided by |
|----------|--------------------|----------|-----|------------|
| Is a Performance view included? | Not now; yes | Yes: CPU, memory, disk, network and GPU | The user's choice | user |
| How is it reached? | Title-bar switch; left rail; one screen | The rail's second item | The user chose side navigation | user |
| When is history recorded? | Only while the view is open; from app start | From app start | The graph is useful at the moment the user opens it | author's assumption |
| Graph window? | Fixed 60 points; 60 seconds of wall-clock time | 60 seconds | As Windows Task Manager does; the point count varies with speed | author's assumption |
| Tween new points? | Smooth scroll; step | Step | The baseline says nothing animates on its own | author's assumption, from the baseline |
| Is the history graph in the kit? | Kit; app | Kit | Another app on the kit, such as Audio's level history, could use it | author's assumption, from the kit boundary rule |
| Which GPU memory is graphed? | Dedicated only; dedicated plus shared | Dedicated plus shared: dedicated filled on a scale fixed at the card's dedicated total, shared as a line | The user's choice | user |
| How is memory per application shown? | Current bar list; stacked area over time | A stacked area over 60 s, top 8 plus "Other" | The user's choice | user |
| What is an application? | Each process; executable name | Executable name, expandable to its processes; "Other" expands to its apps | The user's choice | user |
| Hover highlighting? | None; band and legend row | Hovering the chart highlights the band and its legend row, hovering a row highlights the band | The user's choice | user |
| Chart series colours? | Accent tints; a categorical palette | A kit categorical palette of 8 hues plus a neutral, for telling series apart only | A stacked chart needs distinct series; recorded as a baseline rule | user |
| Scale of the per-application chart? | Fixed at the dedicated total; auto | Auto, 64 MB floor | Small per-application totals would be flat on a multi-GB fixed scale; the memory graph above already shows the total against the card | author's assumption |
| How does the legend take keys? | Focusable rows; a selected row driven by the view's focus | A selected row; Right and Left act on it | Up and Down already move between devices, and the view has one focus | author's assumption |
| Are process actions shown in Performance? | Keep the filter and New group visible; hide them | Hide them | They act on the Processes view | author's assumption |
| RAM distribution per application | None; same as the GPU per-app chart | RAM distribution per application → same as the GPU per-app chart (per executable, top 8 + Other, legend, hover) | The user's choice | user |
| Charts on the CPU, Memory and GPU panes | Device-wide graph plus per-application chart; per-application chart only | Per-application chart only, filling the pane; CPU gains one, the logical-processor grid stays behind the toggle; GPU utilisation and memory stay as figures | The user's choice | user |
| Actions from the chart | None; a context menu on the band | Right-click a band or legend row: End task, End process tree, Open file location, Pin as group, for the whole application | The user's choice | user |
| GPU memory per process source | PDH GPU Process Memory counter; D3DKMT process segment statistics | D3DKMT process segment statistics, as Windows Task Manager | The PDH GPU Process Memory counter over-reported (1.6 TiB on a 16 GB card) | user |

## Problems

- GPU Process Memory over-reports for some processes. On the RTX 5080 dev machine, `\GPU Process Memory(*)\Dedicated Usage` read 1,782,481,563,648 bytes (1.6 TiB) for NVIDIA Overlay.exe and 21.1 GB for dwm.exe on a 16 GB card, while `\GPU Adapter Memory` reported 6.0 GB dedicated used. The per-process sum came to 1.7 TB. Microsoft's counter documentation does not describe this behaviour. Resolved: per-process memory now comes from D3DKMT process segment statistics and the cap is gone. Over 3 samples on the same machine the adapter reported 5.9 GB dedicated used and the known processes summed to 4.4 GB; NVIDIA Overlay.exe read 103 MB over 2 processes.
- D3DKMT process queries need a `PROCESS_QUERY_INFORMATION` handle. With `PROCESS_QUERY_LIMITED_INFORMATION` every process query returned `STATUS_INVALID_PARAMETER` (0xC000000D), while the same processes opened with `PROCESS_QUERY_INFORMATION` read their segments. A process that has no device on an adapter also returns `STATUS_INVALID_PARAMETER`, which is read as 0 for that adapter. Unelevated, about 154 of 321 processes cannot be opened, dwm.exe among them; they are unknown and left out, so the per-application chart under-counts against the adapter total. Microsoft documents the D3DKMT statistics structures as reserved for system use, with no member descriptions; aperture versus non-aperture follows the segment's `Aperture` field.
- The GPU memory column's header total was always empty, and its "not available" tooltip always shown, because the per-application chart took the snapshot's GPU memory list before the model read it. Resolved: the chart now gets a copy.
- Device entry layout: a 64-high entry with 10 x 8 padding cannot hold the name line above a 36-high mini graph. The name and second line are therefore stacked on the left, with the mini graph to their right, beside both lines.
- The grid reading "10 vertical and 4 horizontal rules" was taken as 10 columns and 4 rows (9 and 3 inner rules).
- CPU utilisation uses `% Processor Utility`, as Windows Task Manager does, so it can differ from the status bar's CPU total, which still uses `GetSystemTimes`.
- Adapter addresses are re-read only when the set of up adapters changes. An address change on an adapter that stays up is not picked up until then.
- Kit `dialog.rs` rows now have `flex_none`. Before this change, a Disk Cleanup item list longer than its cap would have squeezed its rows; with a short list nothing changes.
- Startup snapshot fails on time and was not accepted: snapshot 409.3 ms; build-check medians 429.7 ms (pass, before formatting) and 549.5 ms (fail); three standalone medians 544.9, 525.1, 448.6 ms. Resolved: the machine reader now opens after the first frame, when the shell sends `OpenMachine`; at a running speed the sampler samples at once, and while paused it takes one machine reading that publishes the devices and fixed figures without a history point.
- GPU 0 read 100% throughout the network screenshot (21% in the CPU one, 5% in the probe). Resolved: the machine GPU figure is now the busiest physical engine of the adapter, not a sum of engine instances of the same type.
- Resolved: the device list's adapter line used to read "Send 714.3 Kbps · Receive 4.1 Mbps" and was truncated beside the mini graph; it now uses the short form "S: 714 R: 4.1 Mbps".
- Fixed figures with a unit (Base speed "4.19 GHz") showed a wider gap between number and unit than live figures. Resolved: the unit gap now matches (one kit `widgets::UNIT_GAP`).
- Every history graph left its leftmost strip empty: history was pruned to points under 59.75 s old, so the oldest point sat up to one sample interval inside the window and the plot started there. Resolved: the newest point older than the window is kept and drawn, clipped at the left edge.
- The adapter name figure is truncated at a quarter of the grid width ("MediaTek Wi-Fi 6E MT7922 (RZ616) 160M").

## Docs Queue

- Task Manager Performance view: what it shows and where it lives (`src/perf/`, `src/sample/machine.rs`, `src/views.rs`).
- Task Manager per-application charts: the stacked charts of CPU share, RAM private working set and GPU dedicated memory per application, their legend and application menu, and the GPU memory column; code in `src/perf/gpu_view.rs`, `src/perf/apps.rs`, `src/perf/app_sources.rs`, `src/perf/apps_view.rs`, `src/perf/app_menu.rs`, `src/perf/legend.rs`, `src/sample/gpu.rs`, `src/cells.rs`.
