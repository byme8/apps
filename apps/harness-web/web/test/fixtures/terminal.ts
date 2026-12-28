import type { Change } from "../../src/link/types";

export const TERMINAL: Record<string, Change[]> = {
  open: [{ kind: "terminal", panel: { thread: 1, run: 1 }, height: null }],
  high: [{ kind: "terminal", panel: { thread: 1, run: 1 }, height: 420 }],
  closed: [{ kind: "terminal", panel: null, height: 420 }],
};

const encoder = new TextEncoder();

export const FRAMES: Uint8Array[] = [
  "\u001b[32mlist\u001b[0m $ ",
  "cargo test\r\n",
  "test result: \u001b[32mok\u001b[0m. 60 passed\r\n",
].map((text) => encoder.encode(text));
