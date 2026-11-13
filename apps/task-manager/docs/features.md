# Features

## Process tree
Live parent/child tree of every process with sortable, resizable columns; narrow windows scroll sideways; multi-select within a section; type a name to jump to it.
Code: `src/tree.rs`, `src/model.rs`, `src/model/`, `src/table_view.rs`, `src/table_keys.rs`, `src/column_resize.rs`, `src/column_widths.rs`, `src/type_ahead.rs`, `src/list_sync.rs`; sampling in `src/sample/nt.rs`.

## Pinned groups
Named regular expressions over process name, executable path or command line; matching processes stay together above the tree. Created from Ctrl+N or "Pin as group…".
Code: `src/groups.rs`, `src/group_dialog.rs`, `src/group_dialog_view.rs`, `src/group_actions.rs`.

## Ending processes
End task, End process tree and End group, each confirmed in a dialog that names every process it ends; a process is re-identified before it is ended, so a reused PID is never touched.
Code: `src/end_task.rs`, `src/end_actions.rs`, `src/end_many.rs`, `src/end_dialog.rs`.

## Filter
Narrows every section by name, PID or command line, keeping ancestors visible.
Code: `src/filter_field.rs`, `src/model/filter.rs`.

## GPU and network columns
Per-process GPU load from Windows performance counters; per-process network from a kernel trace, available when elevated; "Restart as administrator" hands over to an elevated instance.
Code: `src/sample/gpu.rs`, `src/sample/net.rs`, `src/admin.rs`, `src/elevation.rs`.

## GPU memory
Dedicated and shared GPU memory per process from the graphics kernel's statistics, shown as a column and, in Performance, as a memory graph and a per-application stacked chart.
Code: `src/sample/gpu_memory.rs`, `src/perf/gpu_view.rs`, `src/perf/apps_view.rs`.

## Memory by application
The Memory pane in Performance shows a stacked chart of each application's private working set over the last minute, expandable to its processes, with hover highlighting the band and legend row; the GPU per-application chart shares the same code.
Code: `src/perf/apps.rs`, `src/perf/app_sources.rs`, `src/perf/apps_view.rs`, `src/perf/legend.rs`.

## Performance view
History graphs and figures for CPU, memory, disks, network adapters and GPUs.
Code: `src/perf/`, `src/sample/machine.rs`, `src/views.rs`.
