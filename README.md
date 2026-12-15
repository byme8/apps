# Core

The shared foundation for the gpui apps in TheApp. It was extracted from Disk Cleanup with its git history, and every app depends on it.

- `ui-kit-gpui/`: the UI kit: theme and palette roles in a dark and a light mode, the suite-wide appearance setting, title bar, buttons, text and number fields, menus, dialogs, tree table, navigation rail, history and stacked graphs, scrollbar, icons, motion.
- `ui-kit-gpui/examples/showcase/`: a window that shows every token and every kit component in its states, disabled and keyboard focus included, one page each, in either mode (L switches). Run it with `cargo run -p ui-kit-gpui --example showcase [page]` before building anything new; every page but Colour and Contrast fits the window, so `tools/shot.ts` can capture it whole.
- `docs/ui-ux.md`: the UI/UX baseline, the recorded state of the interface: layout, colour, type, components, keys, wording and how to adopt the kit. `docs/testing.md` covers end-to-end testing of an app on the kit. `docs/img/` holds the baseline captures.
- `tools/`: the shared dev commands (build, test, lint, run, screenshot, release, install, build-check). Each app runs them through its own thin `tools/dev.ts` and `tools/build-check.ts`, with its settings in `tools/cargo-args.ts`.
- `CLAUDE.md`: the UI rules; every app imports it.

Apps depend on `ui-kit-gpui` and `build-icon` by git tag on `NoBS-OS/core`, so a kit change reaches an app when Core is tagged and the app moves to that tag. To try kit edits before tagging, an app's dev commands can build against the Core checkout next to it instead (`localKitArgs` in `tools/app-config.ts`). The shared dev tooling needs that checkout in every case. Disk Cleanup, Task Manager and Audio Recorder are working examples of apps built on it.
