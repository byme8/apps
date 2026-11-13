# Workarounds

## crates\ui-kit-gpui\tools\shot.ts:194
WORKAROUND: PrintWindow returns a black frame for a window that has not presented recently; asking again a moment later returns the real content.
Why it is unavoidable: `PrintWindow(PW_RENDERFULLCONTENT)` reads the last frame DWM holds for the window, and for a GPU-rendered (wgpu/glow) window that is covered or idle that frame is observed to be black on the first call and correct on the next (reproduced 2026-11-12: every `--each` frame black, the capture immediately after it correct). The capture tool cannot make another process present. The correct fix, once available, is to capture through an API that waits for a real frame (Windows.Graphics.Capture) or to have the app render a frame on request, and then drop the retry loop.

## crates\ui-kit-gpui\src\focus.rs:77
WORKAROUND: the focus ring learns that its control is keyboard-focused from a transparent text background the control sets in its `focus_visible` style; the marker cascades to descendants, so a control must not nest another control.
Why it is unavoidable: the ring must be a hitbox-free child (a focusable child steals the click focus and the pressed state), and the kit's controls are built without a `Window`/`App`, so they cannot own a focus handle; the handle gpui creates for a `tab_index` div is private to its `Interactivity`, and gpui's only per-element focus-visible signal is the element's own style, of which only the text style cascades to children. The correct fix, once available, is a gpui focus-visible group style (like `group_hover`) or a public accessor for an element's focus handle, and then the ring reads that instead.
