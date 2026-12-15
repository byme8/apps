# NoBS Whisper: push-to-talk dictation on Core

## Goal

On the Mac: start NoBS Whisper from `bun tools/dev.ts run`, download Large v3 Turbo from its window, focus any text field (VS Code, Slack, Terminal), hold right ⌥, say "задеплой useEffect на прод", release — the Ukrainian text, English terms intact, appears in that field within about a second, and the clipboard holds what it held before. Holding the English hotkey dictates English. Silence pastes nothing.
This is ZeroWhisper's behaviour moved into the suite as one Rust codebase; the Windows build of the same demo is the next spec (see Approach).

## Current state

- `ZeroWhisper/` (outside nobs): ~8k lines Swift 6, macOS 26 only, WhisperKit on Core ML. Nothing is reusable as code. Behaviour reference is `specs/zerowhisper.md` (Ukrainian); the reasoning behind every non-obvious choice is `docs/design-decisions.md`; `specs/zerowhisper.testplan.md` lists what was never verified on real hardware.
- Its layers, each a folder of `Sources/ZeroWhisperKit/`: `Input/` (passive `NSEvent` global monitor, `HoldDetector` with modifier-only hotkeys cancelled by any chord key), `Audio/` (device policy: ordered preferences plus blocked devices, never the system default), `Hygiene/` (pure: energy VAD on the 10th-percentile floor, hallucination phrase filter run twice, n-gram repeat collapse, NFC + invisible-char strip), `Transcription/` (forced language, vocabulary prompt capped at 111 tokens by binary search, model download with `.incomplete` resume), `Delivery/` (preflight, clipboard snapshot, synthetic ⌘V, restore only if change count is still ours, recovery window), `Session/` (state machine, HUD, menu bar), `Settings/`.
- `apps/whisper/` does not exist as a folder yet; only this spec. Not in `projects.json`.
- The shared tooling already builds and bundles on macOS: `tools/bundle-mac.ts`, `shot-mac.ts`, `stop-running.ts` (unix branch), `app-config.ts` (`.exe` suffix only on win32), kit insets for traffic lights (`chrome::TITLE_INSET`, `leading_inset()`). What is Windows-only is wording: `projects.json` topics and the org description.
- `apps/audio-recorder/src/devices.rs`: cpal input enumeration plus a learned mic priority list (`Settings::learn`, `ranked_ids`) persisted with `directories`. Closest existing piece to the device policy; it has no blocked list.
- `apps/start/src/winkey.rs`: a `WH_KEYBOARD_LL` hook that observes and calls `CallNextHookEx` — the passive pattern the Windows hotkey needs. `apps/start/src/hotkey.rs` uses `RegisterHotKey`, which consumes the key and is wrong here. `apps/start/src/main.rs` opens a `WindowKind::PopUp` with `focus: false`, the shape of the HUD.
- The kit has no tray/menu-bar item and no download progress component (guess; not found by `rg` in `crates/ui-kit-gpui/src`).

## Approach

New app `apps/whisper/` built the way Task Manager is (`CLAUDE.md` new-app steps), one binary crate with modules mirroring ZeroWhisper's layers. Pure layers (hygiene, VAD, hold detection, device policy, session state machine, prompt budget) are ported first and are platform-free. Everything touching the OS sits behind one trait per concern — `KeyObserver`, `Paster` (clipboard snapshot/write/restore + synthetic paste), `FocusProbe`, `TrayItem`, `Permissions` — with `mac/` and `win/` modules selected by `cfg(target_os)`. Inference is whisper.cpp through `whisper-rs` (user): one ggml model format, Metal on macOS with the Core ML encoder on the Neural Engine, Vulkan on Windows, CUDA behind a cargo feature, CPU fallback. Chosen over ONNX Runtime because the decoding loop, tokenizer and language forcing come built in.

- Port semantics, not code: every rule in `design-decisions.md` is re-checked against whisper.cpp rather than assumed. The 111-token prompt cap is a WhisperKit constant; whisper.cpp's `n_text_ctx / 2` limit and which end it truncates must be read in its source at the pinned version. Language forcing is `params.language = "uk"` with `detect_language = false`; `[BLANK_AUDIO]` is also whisper.cpp's marker and stays in the phrase list.
- Models: `ggerganov/whisper.cpp` on Hugging Face — `ggml-large-v3-turbo`, `ggml-large-v3`, `ggml-small`, multilingual only (spec rule kept), plus the matching `*-encoder.mlmodelc.zip` on macOS. Download over HTTPS with `Range` resume into the app data dir; "installed" is re-derived from disk, as in ZeroWhisper. assumed: no quantized variants until benchmarked.
- Compute backend picked at build time by target, not at run time; the HUD/settings show which one loaded. assumed.
- Hotkey is passive on both platforms: macOS `CGEventTap` in listen-only mode (`kCGEventTapOptionListenOnly`) or an `NSEvent` global monitor via `objc2` — listen-only cannot consume, which keeps ZeroWhisper's invariant; Windows the `WH_KEYBOARD_LL` pattern from Start. Never `RegisterHotKey`.
- Clipboard guard: macOS `NSPasteboard.changeCount`, Windows `GetClipboardSequenceNumber`; restore only on match. macOS `accessBehavior` rule (snapshot only in `.alwaysAllow`) carries over.
- Audio: cpal; extend `apps/audio-recorder`'s priority list with a blocked set rather than copying it blindly. assumed: no shared crate yet — the second user of device policy is the trigger to move it into Core.
- UI: settings window on the kit; HUD as a non-focusing `PopUp`; menu-bar/tray item. If the kit lacks a tray or progress bar, build it in `crates/ui-kit-gpui` (RULE-kit-first), not in the app.
- Recording archive (diagnostic, off by default) and the benchmark script come after the demo.
- Suite wording: `projects.json` entry, org description and the root `README.md` drop "Windows-only" once the app exists. assumed; needs your yes when the repo is created.
- Hard limit: ZeroWhisper stays untouched as the reference until NoBS Whisper replaces it in daily use.
- Next spec, separate demo: the same Goal on Windows (Vulkan build, `SendInput` Ctrl+V, `GetFocus`/UI Automation preflight, tray via `Shell_NotifyIconW`, process spawning rule from the suite `CLAUDE.md` if any child process is added).
- Unknowns settled by trying: gpui tray/menu-bar support at the pinned rev; whisper-rs build with `coreml` + `metal` features on macOS 26; whether the Core ML encoder beats Metal-only for an 8 s phrase (ZeroWhisper measured GPU faster than ANE for the encoder — may repeat here); Vulkan build of whisper.cpp under the suite's Cranelift dev profile.
