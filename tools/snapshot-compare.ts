import { existsSync, readFileSync, writeFileSync } from "node:fs";
import pixelmatch from "pixelmatch";
import { PNG } from "pngjs";

export const PIXEL_THRESHOLD = 0.1;
export const MAX_CHANGED_RATIO = 0.0005;

export type Difference = { kind: "layout" | "image" | "missing"; detail: string };

export function compareLayout(reference: string, actual: string): Difference | null {
  if (!existsSync(reference)) return { kind: "missing", detail: `no reference ${reference}` };
  const want = readFileSync(reference, "utf8").split("\n");
  const got = readFileSync(actual, "utf8").split("\n");
  const lines: string[] = [];
  for (let i = 0; i < Math.max(want.length, got.length); i++) {
    if (want[i] === got[i]) continue;
    if (want[i] !== undefined) lines.push(`- ${want[i]}`);
    if (got[i] !== undefined) lines.push(`+ ${got[i]}`);
    if (lines.length >= 40) {
      lines.push("  …");
      break;
    }
  }
  return lines.length === 0 ? null : { kind: "layout", detail: lines.join("\n") };
}

export function compareImage(reference: string, actual: string, diffOut: string): Difference | null {
  if (!existsSync(reference)) return { kind: "missing", detail: `no reference ${reference}` };
  const want = PNG.sync.read(readFileSync(reference));
  const got = PNG.sync.read(readFileSync(actual));
  if (want.width !== got.width || want.height !== got.height) {
    return {
      kind: "image",
      detail: `size ${want.width}x${want.height} → ${got.width}x${got.height}`,
    };
  }
  const diff = new PNG({ width: got.width, height: got.height });
  const changed = pixelmatch(want.data, got.data, diff.data, got.width, got.height, {
    threshold: PIXEL_THRESHOLD,
  });
  const ratio = changed / (got.width * got.height);
  if (ratio <= MAX_CHANGED_RATIO) return null;
  writeFileSync(diffOut, PNG.sync.write(diff));
  return {
    kind: "image",
    detail: `${changed} pixels changed (${(ratio * 100).toFixed(2)}%), diff ${diffOut}`,
  };
}
