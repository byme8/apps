import type { MessageBox } from "../link/types";

export function canBeSent({ canSend, refusal }: MessageBox, isBlank: boolean): boolean {
  return canSend && refusal === null && !isBlank;
}
