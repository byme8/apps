import { existsSync, readFileSync } from "node:fs";
import pixelmatch from "pixelmatch";
import sharp from "sharp";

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

type Pixels = { data: Buffer; width: number; height: number };

async function rgba(path: string): Promise<Pixels> {
  const { data, info } = await sharp(path).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  return { data, width: info.width, height: info.height };
}

export async function writeLosslessWebp(source: string, target: string) {
  await sharp(source).webp({ lossless: true, effort: 6 }).toFile(target);
}

export async function compareImage(reference: string, actual: string, diffOut: string): Promise<Difference | null> {
  if (!existsSync(reference)) return { kind: "missing", detail: `no reference ${reference}` };
  const want = await rgba(reference);
  const got = await rgba(actual);
  if (want.width !== got.width || want.height !== got.height) {
    return {
      kind: "image",
      detail: `size ${want.width}x${want.height} → ${got.width}x${got.height}`,
    };
  }
  const diff = Buffer.alloc(got.width * got.height * 4);
  const changed = pixelmatch(want.data, got.data, diff, got.width, got.height, {
    threshold: PIXEL_THRESHOLD,
  });
  const ratio = changed / (got.width * got.height);
  if (ratio <= MAX_CHANGED_RATIO) return null;
  await sharp(diff, { raw: { width: got.width, height: got.height, channels: 4 } })
    .webp({ lossless: true })
    .toFile(diffOut);
  return {
    kind: "image",
    detail: `${changed} pixels changed (${(ratio * 100).toFixed(2)}%), diff ${diffOut}`,
  };
}
