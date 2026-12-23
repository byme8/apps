import { existsSync } from "node:fs";

import type { Image } from "../../provider";

const MENTION = /(?:^|\s)@(?:"([^"]+)"|(\S+))/g;

const KINDS: Record<string, string> = {
  "image/png": "PNG",
  "image/jpeg": "JPEG",
  "image/gif": "GIF",
  "image/webp": "WEBP",
};

function plural(count: number, word: string): string {
  return `${count} ${word}${count === 1 ? "" : "s"}`;
}

function describe({ mime, data }: Image): string {
  const bytes = Buffer.from(data, "base64").length;

  return `${KINDS[mime] ?? mime}, ${bytes.toLocaleString("en-US")} bytes`;
}

export function mentionsOf(text: string): string[] {
  return [...text.matchAll(MENTION)].map((found) => found[1] ?? found[2] ?? "");
}

export function imagesSaid(images: Image[]): string | undefined {
  if (images.length === 0) {
    return undefined;
  }

  return `I got ${plural(images.length, "image")}: ${images.map(describe).join("; ")}.`;
}

export function mentionsSaid(text: string, placed: (path: string) => string): string | undefined {
  const names = mentionsOf(text);

  if (names.length === 0) {
    return undefined;
  }

  const seen = names.map((name) => `${name} (${existsSync(placed(name)) ? "found" : "missing"})`);

  return `You pointed me to: ${seen.join(", ")}.`;
}
