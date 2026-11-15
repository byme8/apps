# Status lines

## Goal

In Start, choose "Create command", pick the new Status kind and make "Logitech PRO X Wireless" running
`headsetcontrol -b -o json` with the display `{devices.0.battery.level}% · {devices.0.battery.status}`.
Press Alt+Space and type "logitech pro": with no Enter, the row shows a spinner on its right while the
command runs, then the headset's battery level and status fade in, read from the command's output, and no
console window flashes.

## Current state

- Commands are user items in `src/commands.rs` (`Store.commands`, saved to `%APPDATA%\NoBS\Start\commands.json`);
  each is a name plus a `Target` from `src/item.rs`. `Kind` drives the row tag; `Target` is serde-tagged by
  `kind`, so a new variant loads and saves without migration.
- The dialog (`src/command_dialog*.rs`) has one kind picker (`CommandKind::ALL`: URL, Program, Shell) and one
  target text field; `build_target` / `describe` map that text to and from a `Target`.
- Results: `src/launcher_results.rs` `refresh` scores items and builds `Entry::Item` rows; `result_list`
  renders them through `src/result_row.rs` `ResultRow`, which has a name and a right-side `tag` and nothing
  else to put status text in.
- Running: `src/launch.rs` runs targets with ShellExecuteEx on a thread and returns only success or error;
  nothing in Start captures a process's output today.
- HeadsetControl (`D:\3\HeadsetControl`, C++/CMake, presets incl. `windows-msvc`): `headsetcontrol -b -o json`
  prints device data; per device, `battery.status` is one of `BATTERY_AVAILABLE`, `BATTERY_CHARGING`,
  `BATTERY_UNAVAILABLE`, `BATTERY_ERROR`, `BATTERY_TIMEOUT` and `battery.level` is 0–100 or -1
  (`cli/output/output_data.hpp`). The devices sit under a top-level `devices` array (guess, check with a run).
- The G PRO X wireless is `lib/devices/logitech_gpro.hpp` (PIDs 0x0aaa / 0x0aba); whether it reports battery
  is a guess until it runs.
- No `headsetcontrol.exe` is built in that checkout or on PATH; CMake is installed.

## Approach

A new `Target::Status { line, display }` and a fourth dialog kind, Status, with a second field for the
display template. The launcher runs a status line in the background as soon as it appears in the results
and fills its row from the output. Chosen over linking HeadsetControl's C API because the user asked for
status lines as a general feature: any command that prints JSON or text works, and Start gains no C++ build.

- Status lines are user-defined, not a built-in headset feature (user); the text a row shows is part of
  each status line's configuration, the display template (user).
- Loading is animated, because a command can take seconds (user): while it runs the status slot shows
  the spinner Disk Cleanup already draws (`DiskCleanup/src/screens.rs` `spinner`, driven by a clock like
  `Launcher::clock`), and the result text fades in when it arrives. The spinner moves into
  `Core/ui-kit-gpui` first (RULE-kit-first), and `Core/docs/ui-ux.md` section 7 changes its rule
  "nothing loops except the scan spinner" to cover any running work (assumed).
- The command runs as `cmd /C <line>` through `std::process::Command` with `CREATE_NO_WINDOW`, stdout
  captured, on a thread, with a timeout of a few seconds; the result comes back to the launcher like
  `launch::run` does (assumed).
- Display: `{a.b.0.c}` placeholders are paths into the JSON output; if the output is not JSON, the row shows
  its first non-empty line; a missing path shows `?`. Kept as plain template substitution, no expressions
  (assumed).
- A failure or timeout shows a short error in the status slot, in place of the spinner (assumed).
- Results are cached per status line for the current launcher showing, and a new show or Enter on the row
  runs it again; typing more letters never re-runs it (assumed).
- The row needs a status text slot: add an optional status field to `ResultRow` and show it where the tag
  sits, keeping the tag. If it reads as a reusable pattern, it goes to the kit later with the result row,
  which is already a "later item" (assumed).
- Trap: `battery.level` is -1 while charging before a level is known, so the demo line can read "-1% ·
  BATTERY_CHARGING"; acceptable for the first demo, and a fix is a template feature, not a special case.
- Getting `headsetcontrol.exe`: build `D:\3\HeadsetControl` with the `windows-msvc` preset, or take the
  Windows release from its GitHub page; the status line points at the full exe path. Settled by trying.
- Keep files under 256 lines: the runner goes in its own `src/status.rs`, not in `launch.rs`.
- When kept, `specs/launcher/spec.md` gains the feature, and `Core/docs/ui-ux.md` section 6 the row's new
  status slot and the spinner as a kit entry.
