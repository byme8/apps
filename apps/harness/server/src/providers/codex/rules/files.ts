import { readFile, realpath, stat } from "node:fs/promises";
import { dirname, join, sep } from "node:path";

export type RuleFile = { path: string; real: string; size: number };

const LONGEST = 256 * 1024;

export async function fileAt(path: string): Promise<RuleFile | undefined> {
  try {
    const found = await stat(path);

    return found.isFile() ? { path, real: await realpath(path), size: found.size } : undefined;
  } catch {
    return undefined;
  }
}

export async function textOf({ real, size }: RuleFile): Promise<string | undefined> {
  if (size > LONGEST) {
    return undefined;
  }

  const text = await readFile(real, "utf8").catch(() => undefined);

  return text?.includes("\0") ? undefined : text;
}

export async function firstOf(folder: string, names: string[]): Promise<RuleFile | undefined> {
  for (const name of names) {
    const found = await fileAt(join(folder, name));

    if (found) {
      return found;
    }
  }

  return undefined;
}

export function isInside(real: string, border: string): boolean {
  return real.startsWith(border.endsWith(sep) ? border : `${border}${sep}`);
}

export function withParents(folder: string): string[] {
  const parent = dirname(folder);

  return parent === folder ? [folder] : [folder, ...withParents(parent)];
}

export async function hasAny(folder: string, names: string[]): Promise<boolean> {
  const found = await Promise.all(
    names.map((name) =>
      stat(join(folder, name)).then(
        () => true,
        () => false,
      ),
    ),
  );

  return found.includes(true);
}
