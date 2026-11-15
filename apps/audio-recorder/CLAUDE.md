# Audio Recorder

Audio Recorder is built on the shared kit `ui-kit-gpui`, a git-tag dependency on `NoBS-OS/core`. The UI rules in `../Core/CLAUDE.md` bind every change here; the UI/UX baseline is `../Core/docs/ui-ux.md`, edited in place in the Core repository.

@../Core/CLAUDE.md

- Audio Recorder's own screens (waveform editor, microphone priority list, recording panel, live level meter) stay in `src/` and get section 6 entries marked "pattern (Audio Recorder)".
- Baseline images for Audio Recorder are captured with `bun ../Core/tools/shot.ts` into `docs/img/`.
