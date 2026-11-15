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
- Resident: `src/main.rs` (explicit quit mode, one hidden PopUp window), `src/hotkey.rs` (RegisterHotKey thread),
  `src/window_ctl.rs` (Win32 show/hide, DPI-correct sizing, foreground), `src/instance.rs` (single instance;
  a second launch opens Settings in the first).
- Index: `src/apps.rs` (Start Menu .lnk files plus AppsFolder Store apps), `src/nobs_apps.rs` (apps from the
  meta repo's `projects.json`, built or not).
- Search: `src/matching.rs` (prefix, word start, substring, initials; query history and frecency),
  `src/launcher*.rs`, `src/result_row.rs`, `src/icons.rs`, `src/brand.rs`.
- Commands and settings: `src/commands.rs` (`%APPDATA%\NoBS\Start\commands.json`), `src/command_dialog*.rs`,
  `src/settings*.rs`.
- Status lines (2026-11-15, `specs/status-lines/spec.md`): a Status command runs hidden as soon as its row
  appears and shows its output on the row: `src/status.rs` (run, Job object, display template),
  `src/launcher_status.rs` (one run per showing, Enter re-runs, hiding stops runs), `src/result_row.rs`.
- Launching: `src/launch.rs` (ShellExecuteEx on a thread; the result comes back to the launcher).
- Dev hooks: `src/launcher_boot.rs` reads `__START_*` variables so `bun tools/dev.ts shot` can capture screens.
  `NOBS_APPEARANCE=light|dark|system` starts in that mode without reading, watching or saving the appearance
  file, and runs as a separate instance without the Alt+Space hotkey.

## Approach

One resident gpui app with a hidden PopUp window that Win32 shows and hides. Opening and closing a window per
press was rejected because it would be slow on the first frame and lose the query.
- gpui only applies its requested size when it shows a window itself, so `window_ctl::show` moves the hidden
  window to the cursor's monitor first, lets the DPI change settle, then sizes it from `theme::layout`.
- The foreground: SetForegroundWindow, then AttachThreadInput, then a harmless unassigned key, and never a
  synthetic Alt, which would break the held Alt+Space.
- NoBS apps keep plain names and carry the NoBS mark on the right; they take no part in the name dedupe, so
  Windows' own Task Manager and Disk Cleanup stay reachable. An unbuilt app opens a console that builds and
  runs it (user).
- Windows app icons are off by default, because many look poor; a Settings toggle turns them on (user).
- Settings → Appearance: a Theme choice, System / Light / Dark, sets the appearance every NoBS app follows,
  saved in the shared appearance file; then the Show Windows app icons checkbox (user).
- Start follows the suite palette in light and dark; the Settings window has a top row with the Start mark, a
  Settings breadcrumb and the window buttons, with no title-bar fill (user).
- History: running an item from a query boosts it for prefixes of that query, with a 14-day half-life. The
  scattered-letter match was dropped as too noisy (user).
- A failed launch never pops the window back; its error shows on the next show. A commands file that cannot be
  read is never overwritten.
- Later items: file name search (a whole-disk index), autostart at login, Win-key takeover and pinned apps,
  rounded corners (needs a transparent window), and moving the result row into the kit.
