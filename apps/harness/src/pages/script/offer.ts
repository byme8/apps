import { tell } from "./tell";

function offer(text: unknown): void {
  tell({ kind: "offer", text: String(text) });
}

export function giveOffer(): void {
  Object.defineProperty(window, "harness", {
    configurable: true,
    writable: true,
    value: Object.freeze({ offer }),
  });
}
