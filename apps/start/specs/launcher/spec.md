# NoBS Start: keyboard launcher

## Goal

Run `bun tools/dev.ts run` and nothing shows. Press Alt+Space and a centred launcher window appears with the
cursor in its search field. Type "note" and Notepad is the top result; Enter starts it and the launcher hides.
Choose "Create command", make "gh", a URL command for `https://github.com`, then type "gh" and press Enter: the
browser opens GitHub. Make "logs", a shell command that runs `explorer %TEMP%`, and run it the same way.
Esc or clicking elsewhere hides the launcher, and Alt+Space brings it back instantly, with the commands kept
after a restart. Type "settings" to see and manage every command, and start a NoBS app from the repo even
when it is not built yet.

## Current state

The first version is built and kept (2026-11-15).
- Hotkey and sign-in (2026-11-20): Settings → Hotkey chooses Alt+Space, Ctrl+Space or the Windows key alone
  (`src/trigger.rs`, saved in `commands.json`; `src/hotkey.rs` switches the registration on its thread;
  `src/winkey.rs` is the low-level keyboard hook for the Windows key). Settings → Start has "Run Start when you
  sign in to Windows" (`src/autostart.rs`, the per-user Run key; `src/settings_start.rs`).
- Resident: `src/main.rs` (explicit quit mode, one hidden PopUp window), `src/hotkey.rs` (RegisterHotKey thread),
  `src/window_ctl.rs` (Win32 show/hide, DPI-correct sizing, foreground), `src/instance.rs` (single instance;
  a second launch opens Settings in the first).
- Index: `src/apps.rs` (Start Menu .lnk files plus AppsFolder Store apps), `src/nobs_apps.rs` (every folder in the
  repository's `apps/` except Start, built or not: the installed app on macOS, else the newest exe in the shared
  `target/`; the repository root is `NOBS_ROOT` or the nearest folder above the exe holding `Cargo.toml` and `apps/`).
- Search: `src/matching.rs` (prefix, word start, substring, initials; query history and frecency),
  `src/launcher*.rs`, `src/result_row.rs`, `src/icons.rs`, `src/brand.rs`.
- Commands and settings: `src/commands.rs` (`%APPDATA%\NoBS\Start\commands.json`), `src/command_dialog*.rs`,
  `src/settings*.rs`.
- Status lines (2026-11-15, `specs/status-lines/spec.md`): a Status command runs hidden as soon as its row
  appears and shows its output on the row: `src/status.rs` (run, Job object, display template),
  `src/launcher_status.rs` (one run per showing, Enter re-runs, hiding stops runs), `src/result_row.rs`.
- Environment variables (2026-11-24): the built-in entries "Environment variables" and "Path" open one
  resizable window (`src/env_window.rs` window and footer, `src/env_list.rs` list, `src/env_editor.rs` edits,
  validation and saving, `src/env_path.rs` the Path list, `src/env_vars.rs` registry, `src/path_env.rs`
  splitting and folder checks). A filter field at the top, focused on open, narrows both lists by name or value.
  Your variables are edited in place (name and value fields, a remove button per row, "Add variable"); system
  variables are listed read only and dimmer, with the system Path one folder per line. The user Path row has
  "Edit as list", which shows its folders one per line with move up, move down, remove, "Add folder" and a
  "Missing" mark for folders that do not exist; "Path" opens the window with that list shown. Save writes
  only what changed to the user environment and announces it; Revert discards. Enter saves; Esc clears the
  filter, then closes, and with unsaved changes asks for a second Esc. A second open reuses the window.
- Bluetooth audio (2026-11-26, `specs/bluetooth-audio/spec.md`): each paired Bluetooth audio device is a
  "Bluetooth" row that says Connect or Disconnect (`src/launcher_audio.rs`). Windows sends
  KSPROPERTY_ONESHOT_RECONNECT or DISCONNECT (`src/bt_audio.rs`); macOS lists paired devices of the audio
  major class and calls IOBluetooth `openConnection` or `closeConnection` (`src/bt_audio_mac.rs`).
- Webcam and microphone (2026-12-06, `specs/webcam/spec.md`): the built-in entry "Webcam" (also "Camera",
  "Microphone", "Mic test") opens a window with a mirrored live preview, a camera picker, Take photo (PNG
  to Pictures/NoBS Start), a microphone picker, a level meter and Test (records 5 s, plays it back).
  Windows captures through Media Foundation (`src/webcam.rs`), macOS through AVFoundation
  (`src/webcam_mac.rs`), the mic through cpal (`src/mic_test.rs`); the view is `src/webcam_window*.rs`.
  `__START_DIALOG=webcam` opens the window at start.
- Launching: `src/launch.rs` (ShellExecuteEx on a thread; the result comes back to the launcher).
- Dev hooks: `src/launcher_boot.rs` reads `__START_*` variables so `bun tools/dev.ts shot` can capture screens;
  `__START_DIALOG=env` or `path` opens the environment window at start.
  `NOBS_APPEARANCE=light|dark|system` starts in that mode without reading, watching or saving the appearance
  file, and runs as a separate instance without the Alt+Space hotkey.
  `NOBS_FIXTURE=1` (`src/fixture.rs`, used by `bun tools/dev.ts snapshot` with the scenes in `tools/snapshots.ts`)
  takes no single-instance socket and registers no hotkey, shows the launcher at start (unless an environment
  window is requested) at the normal window level so the capture finds it, keeps it open when it loses focus, and replaces live data with fixed data: a fixed app list
  instead of indexing, fixed commands instead of `commands.json` (nothing is saved), fixed user and system
  environment variables, no status commands or Bluetooth scan, and a frozen animation clock.

## Approach

One resident gpui app with a hidden PopUp window that Win32 shows and hides. Opening and closing a window per
press was rejected because it would be slow on the first frame and lose the query.
- gpui only applies its requested size when it shows a window itself, so `window_ctl::show` moves the hidden
  window to the cursor's monitor first, lets the DPI change settle, then sizes it from `theme::layout`.
- The foreground: SetForegroundWindow, then AttachThreadInput, then a harmless unassigned key, and never a
  synthetic Alt, which would break the held Alt+Space.
- NoBS apps keep plain names and carry the NoBS mark on the right; they take no part in the name dedupe, so
  Windows' own Task Manager and Disk Cleanup stay reachable. On macOS an app installed as
  `/Applications/NoBS <Name>.app` or `~/Applications/NoBS <Name>.app` (`bun tools/dev.ts install`) starts
  from there instead of its build. An unbuilt app opens a console that builds and runs it (user).
- Windows app icons are off by default, because many look poor; a Settings toggle turns them on (user).
- Settings → Appearance: a Theme choice, System / Light / Dark, sets the appearance every NoBS app follows,
  saved in the shared appearance file; then the Show Windows app icons checkbox (user).
- Start follows the suite palette in light and dark; the Settings window has a top row with the Start mark, a
  Settings breadcrumb and the window buttons, with no title-bar fill (user).
- History: running an item from a query boosts it for prefixes of that query, with a 14-day half-life. The
  scattered-letter match was dropped as too noisy (user).
- A failed launch never pops the window back; its error shows on the next show. A commands file that cannot be
  read is never overwritten.
- The Windows key alone: a keyboard hook lets every key through, and when Win goes up with no other key pressed
  since it went down, it sends one unassigned key first, so Windows does not open its Start menu, then shows the
  launcher. Win+E and the other Win shortcuts are untouched, and the Windows Start menu stays on Ctrl+Esc.
  Swallowing the Win key itself was rejected because it would break those shortcuts.
- On macOS the Windows key choice is Command+Space, registered like the other hotkeys. Spotlight uses the same
  shortcut by default, so the Hotkey page says to turn Spotlight's off in System Settings.
- On macOS the launcher is a non-activating panel that takes key, and then activates the app: macOS switches
  the input source with Caps Lock only for the active app, so without activation Caps Lock toggled case in the
  search field instead of the language. Activating before taking key made gpui resign key on the first show,
  which hid the launcher right away. Dismissing the launcher hides the app when no other Start window is
  visible, so the previous app gets activation back; opening Settings or Environment only hides the launcher.
- On macOS Start runs as an accessory app: no Dock icon and no menu bar (user). The hotkey opens the launcher,
  and starting Start again opens Settings.
- Environment variables live in their own window, not a dialog in the popup: the popup was too small for a
  long list (user). A new variable with no value is not written; an existing one cleared to empty is.
- A hotkey that cannot be registered leaves the previous one in force and saves nothing.
- Sign-in: the checkbox is on only when the Run key holds this exe's path and Task Manager's Startup page has
  not turned the entry off; ticking it writes this exe's path and clears that switch.
- Later items: file name search (a whole-disk index), a free-form hotkey recorder, pinned apps,
  rounded corners (needs a transparent window), and moving the result row into the kit.
