# Core

The shared foundation for the gpui apps in TheApp. It was extracted from Disk Cleanup with its git history, and every app depends on it.

- `ui-kit-gpui/`: the UI kit: theme and palette roles, title bar, buttons, text and number fields, menus, dialogs, tree table, navigation rail, history and stacked graphs, scrollbar, icons, motion.
- `ui-kit-gpui/examples/showcase/`: a window that shows every token and component in its states. Run it with `cargo run -p ui-kit-gpui --example showcase` before building anything new.
- `docs/ui-ux.md`: the UI/UX baseline, the recorded state of the interface: layout, colour, type, components, keys, wording and how to adopt the kit. `docs/testing.md` covers end-to-end testing of an app on the kit. `docs/img/` holds the baseline captures.
- `tools/`: the shared dev commands (build, test, lint, run, screenshot, release, build-check). Each app runs them through its own thin `tools/dev.ts` and `tools/build-check.ts`, with its settings in `tools/cargo-args.ts`.
- `CLAUDE.md`: the UI rules; every app imports it.

An app lives next to this repository and depends on `ui-kit-gpui` by path, so kit changes show up in it immediately; once Core is pushed, apps depend on it by git URL. The shared dev tooling needs a Core checkout next to the app in both cases. Disk Cleanup, Task Manager and Audio are working examples of apps built on it.
