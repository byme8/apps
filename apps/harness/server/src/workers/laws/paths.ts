import { execFile } from "node:child_process";
import { existsSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve, sep } from "node:path";
import { promisify } from "node:util";

const fold = (path: string) => (process.platform === "linux" ? path : path.toLowerCase());

export const same = (a: string, b: string) => fold(a) === fold(b);

export const inside = (path: string, root: string) =>
  fold(path).startsWith(fold(root.endsWith(sep) ? root : root + sep));

export function realTarget(path: string): string {
  if (existsSync(path)) {
    return realpathSync(path);
  }

  const parent = dirname(path);

  return parent === path ? path : join(realTarget(parent), path.slice(parent.length));
}

export function removalTarget(cwd: string, text: string): string {
  const path = resolve(cwd, text);

  return text.endsWith("/") ? realTarget(path) : join(realTarget(dirname(path)), basename(path));
}

export const isWithin = (path: string, folder: string) =>
  inside(removalTarget(folder, path), realTarget(folder));

export const TEMP_ROOTS = [tmpdir(), "/tmp"].map((root) => realTarget(resolve(root)));

export async function topOf(cwd: string): Promise<string> {
  try {
    const args = ["rev-parse", "--show-toplevel"];
    const { stdout } = await promisify(execFile)("git", args, { cwd, windowsHide: true });

    return stdout.trim();
  } catch {
    return cwd;
  }
}
