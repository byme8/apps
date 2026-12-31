import { readdir } from "node:fs/promises";
import { join, resolve } from "node:path";

const MOST = 1_000;
const MOST_FOUND = 20_000;
const MAGIC = /[*?[]/;
const CHOICE = /\{([^{}]*,[^{}]*)\}/;
const RANGE = /\{[^{}]*\.\.[^{}]*\}/g;
const CLASS = /\[[!^]?\]?[^\]]*\]/g;

export function choices(pattern: string): string[] {
  const found = CHOICE.exec(pattern);

  if (!found) {
    return [pattern];
  }

  const before = pattern.slice(0, found.index);
  const after = pattern.slice(found.index + found[0].length);
  const all = found[1]!.split(",").flatMap((one) => choices(before + one + after));

  if (all.length > MOST) {
    throw new Error(`${pattern} stands for more than ${MOST} paths.`);
  }

  return all;
}

function named(segment: string): RegExp {
  const body = segment
    .replace(CLASS, "?")
    .replace(/[.+^${}()|[\]\\]/g, "\\$&")
    .replace(/\*+/g, "[^/]*")
    .replace(/\?/g, "[^/]");

  return new RegExp(`^${segment.startsWith(".") ? "" : "(?!\\.)"}${body}$`, "i");
}

async function under(folders: string[], segment: string): Promise<string[]> {
  if (!MAGIC.test(segment)) {
    return folders.map((folder) => join(folder, segment));
  }

  const name = named(segment);

  const found = await Promise.all(
    folders.map(async (folder) => {
      const names = await readdir(folder).catch(() => []);

      return names.filter((one) => name.test(one)).map((one) => join(folder, one));
    }),
  );

  const paths = found.flat();

  if (paths.length > MOST_FOUND) {
    throw new Error(`${segment} stands for more than ${MOST_FOUND} paths.`);
  }

  return paths;
}

export async function expanded(pattern: string, base: string): Promise<string[]> {
  const found = await Promise.all(
    choices(pattern.replace(RANGE, "*")).map(async (one) => {
      let paths = [one.startsWith("/") ? "/" : base];

      for (const segment of one.split("/").filter(Boolean)) {
        paths = await under(paths, segment);
      }

      return [resolve(base, one), ...paths];
    }),
  );

  return found.flat();
}
