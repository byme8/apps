# Workarounds

## crates\ui-kit\tools\shot.ts:194
WORKAROUND: PrintWindow returns a black frame for a window that has not presented recently; asking again a moment later returns the real content.
Why it is unavoidable: `PrintWindow(PW_RENDERFULLCONTENT)` reads the last frame DWM holds for the window, and for a GPU-rendered (wgpu/glow) window that is covered or idle that frame is observed to be black on the first call and correct on the next (reproduced 2026-11-12: every `--each` frame black, the capture immediately after it correct). The capture tool cannot make another process present. The correct fix, once available, is to capture through an API that waits for a real frame (Windows.Graphics.Capture) or to have the app render a frame on request, and then drop the retry loop.
