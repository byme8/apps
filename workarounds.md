# Workarounds

## tools\shot.ts:208
WORKAROUND: PrintWindow returns a black frame for a window that has not presented recently; asking again a moment later returns the real content.
Why it is unavoidable: `PrintWindow(PW_RENDERFULLCONTENT)` reads the last frame DWM holds for the window, and for a GPU-rendered (wgpu/glow) window that is covered or idle that frame is observed to be black on the first call and correct on the next (reproduced 2026-11-12: every `--each` frame black, the capture immediately after it correct). The capture tool cannot make another process present. The correct fix, once available, is to capture through an API that waits for a real frame (Windows.Graphics.Capture) or to have the app render a frame on request, and then drop the retry loop.

## .cargo\config.toml:4
WORKAROUND: every build runs with `CMAKE_FIND_APPBUNDLE=LAST`, which `whisper-rs-sys` passes on to CMake.
Why it is unavoidable: on macOS CMake's `find_program` looks for app bundles before the search path, so with Git installed whisper.cpp's lookup of `git` finds `/Applications/git.app`, opens the app's window as if it were git and waits for it to close (reproduced 2026-12-21). whisper.cpp's CMake files do the lookup, not this repository. It goes away if the Git app's bundle is no longer named `git.app`.

## ui-kit-gpui\src\frame.rs:49
WORKAROUND: the kit sets the window frame's dark-mode attribute (`DWMWA_USE_IMMERSIVE_DARK_MODE`) itself through the raw HWND, once when a window starts following the theme, whenever an in-app appearance change switches the active palette set, and again on the frame after each system theme change.
Why it is unavoidable: gpui's Windows backend sets that attribute from the system setting when a window is created and again on `WM_SETTINGCHANGE` "ImmersiveColorSet", which it handles after notifying appearance observers, and offers no public way to choose the frame's mode; when the user's suite-wide Light/Dark choice differs from the system, the title bar and border would otherwise stay in the system's mode. The correct fix, once available, is a gpui window API that sets the frame appearance (or that skips its own write when the app has chosen one), and then `frame.rs` goes away.

## ui-kit-gpui\src\focus.rs:77
WORKAROUND: the focus ring learns that its control is keyboard-focused from a transparent text background the control sets in its `focus_visible` style; the marker cascades to descendants, so a control must not nest another control.
Why it is unavoidable: the ring must be a hitbox-free child (a focusable child steals the click focus and the pressed state), and the kit's controls are built without a `Window`/`App`, so they cannot own a focus handle; the handle gpui creates for a `tab_index` div is private to its `Interactivity`, and gpui's only per-element focus-visible signal is the element's own style, of which only the text style cascades to children. The correct fix, once available, is a gpui focus-visible group style (like `group_hover`) or a public accessor for an element's focus handle, and then the ring reads that instead.
