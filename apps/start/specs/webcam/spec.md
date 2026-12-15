# Webcam and microphone check

## Goal

Press Alt+Space, type "webcam", and a row "Webcam" comes first. Press Enter (or click it) and a window
opens with the live camera picture, a picker listing every camera, and a "Take photo" button that saves
a PNG and says where. Below the picture, a microphone picker with a live level meter that moves when you
speak, and "Test" records five seconds and plays them back. Closing the window turns the camera off.

## Current state

- Built-in rows: `Entry` in `src/launcher.rs` (`Create`, `Settings`, `Path`, `Env`, `Audio`). Each
  matches a fixed name list in `src/launcher_results.rs` (`ENV_NAMES` etc., `strong()` = word start or
  better) and is run in `run_selected`; `Path`/`Env` call `hide_for_own_window` then
  `env_window::open` in a `cx.defer`. Labels, tags and icons are in `src/launcher_list.rs`.
- Own windows: `src/env_window.rs` is the model — `open()` reuses the handle kept in the `Shared`
  global (`src/settings.rs`, field `env`) or opens one with `ui_kit_gpui::chrome::window_options`.
- Pixels to gpui: `src/icons.rs` / `icons_mac.rs` build `Arc<RenderImage>` from BGRA (`render_image`).
- Kit has `widgets::meter(frac, color)`, `segmented`, `menu::ContextMenu`, `button`/`primary_button`.
- AudioRecorder already does mic capture with `cpal` 0.18 (`AudioRecorder/src/devices.rs` lists inputs,
  `ui_mic.rs::level` draws the meter, clip colour above 0.98).
- macOS usage keys live in `tools/cargo-args.ts` (`NSBluetoothAlwaysUsageDescription`); a missing key
  makes macOS kill Start on first access, as it did for Bluetooth.
- `image` is in with default features off (no PNG encoder). Nothing camera- or mic-related exists in Start.

## Approach

Capture through each OS's native camera API, the same split as `bt_audio.rs` / `bt_audio_mac.rs`:
Windows Media Foundation `IMFSourceReader` (devices from `MFEnumDeviceSources` with
`MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP`, output type `MFVideoFormat_RGB32` with
`MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING` so NV12/MJPG cameras convert for us), and on macOS
`AVCaptureSession` + `AVCaptureVideoDataOutput` in BGRA (`objc2-av-foundation`). The `nokhwa` crate was
considered and set aside: it wraps the same two APIs but lags on maintenance, and Start already owns
platform modules; it is the fallback if Media Foundation fights back (assumed). Microphone through `cpal`,
as AudioRecorder does — the established Rust choice over raw WASAPI/CoreAudio.

- New `Entry::Webcam`, names "Webcam", "Camera", "Microphone", "Mic test" (assumed: the mic test lives in
  the same window, no separate row). Opens `webcam_window::open` the way `Env` opens its window, handle in
  `Shared.webcam`.
- Modules under the 256-line limit: `webcam.rs` (Windows capture), `webcam_mac.rs`, `webcam_window.rs`
  (view), `mic_test.rs` (cpal input, level, record/playback).
- Capture runs on its own thread and sends the latest frame over `flume` (bounded 1, newest wins); the
  view swaps in a new `Arc<RenderImage>` per frame. Trap: gpui keeps every `RenderImage` in its sprite
  atlas until `window.drop_image` is called — drop the previous frame or memory grows every frame.
- Camera is opened when the window opens and released when it closes or the picker switches (assumed:
  not when merely unfocused). The OS camera light is the user's signal.
- Preview mirrored like a mirror; the saved photo is not mirrored (assumed, as Windows Camera does).
- Photo: PNG to `Pictures\NoBS Start\Webcam <date> <time>.png` (macOS `~/Pictures/NoBS Start/`), a note
  with the path, clicking it reveals the file (assumed). Enable `image` feature `png`.
- Mic: picker of input devices (default selected), level meter from the kit, "Test" records 5 s into
  memory and plays it on the default output (assumed). The input stream runs only while the window is open.
- Denied access: Windows camera/mic privacy returns `E_ACCESSDENIED`; show the message and a button to
  `ms-settings:privacy-webcam` / `privacy-microphone`. macOS: add `NSCameraUsageDescription` and
  `NSMicrophoneUsageDescription` to `tools/cargo-args.ts`; denied shows a button to the Privacy pane.
- No camera: the picture area says "No camera found"; the mic half still works.
- `windows` features: add `Win32_Media_MediaFoundation` (plus whatever 0.62 needs, settled by trying).
- Unknown, settled by trying: whether advanced video processing converts every webcam format at full
  resolution or we must pick a native type ≤1080p first; frame rate gpui sustains with per-frame textures.
- Limit: the dev machine is macOS; the Windows path needs a Windows machine with a webcam to demo.
- Updates `specs/launcher/spec.md` Current state when it is kept (RULE-specs).
