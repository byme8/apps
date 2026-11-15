# Audio

Audio is built on the shared kit `../Core/ui-kit-gpui` (path dependency). The UI rules in `../Core/CLAUDE.md` bind every change here; the UI/UX baseline is `../Core/docs/ui-ux.md`, edited in place in the Core repository.

@../Core/CLAUDE.md

- Audio's own screens (waveform editor, microphone priority list, recording panel, live level meter) stay in `src/` and get section 6 entries marked "pattern (Audio)".
- Baseline images for Audio are captured with `bun ../Core/tools/shot.ts` into `docs/img/`.
