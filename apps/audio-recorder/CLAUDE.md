# Audio Recorder

Audio Recorder is built on the shared kit `ui-kit-gpui`, a workspace dependency on `../../crates/ui-kit-gpui`. The UI rules in `../../CLAUDE.md` bind every change here; the UI/UX baseline is `../../docs/ui-ux.md`.

@../../CLAUDE.md

- RULE-build-check: Run `bun tools/build-check.ts` once when a feature is complete and include its output in the report; during work, only build (`bun tools/dev.ts build`).
- RULE-line-limit: No source file over 256 lines; build-check enforces it.
- RULE-dev-commands: Every dev command goes through `bun tools/dev.ts`; build arguments live only in `tools/cargo-args.ts`.

- Audio Recorder's own screens (waveform editor, microphone priority list, recording panel, live level meter) stay in `src/` and get section 6 entries marked "pattern (Audio Recorder)".
- Baseline images for Audio Recorder are captured with `bun tools/dev.ts shot` into `docs/img/`.
