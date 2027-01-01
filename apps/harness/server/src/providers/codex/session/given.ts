import { randomUUID } from "node:crypto";
import { realpathSync } from "node:fs";

import type { Message } from "../../provider";

const OURS = "harness-";

export function ourMessage(text: string): Message {
  return { id: 0, uuid: `${OURS}${randomUUID()}`, text, images: [] };
}

export function isOurs(uuid: string): boolean {
  return uuid.startsWith(OURS);
}

export function realFolder(folder: string): string {
  try {
    return realpathSync(folder);
  } catch {
    return folder;
  }
}
