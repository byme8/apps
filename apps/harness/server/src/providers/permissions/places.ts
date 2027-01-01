import { realpathSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";

const PROTECTED = new Set([
  ".git",
  ".vscode",
  ".idea",
  ".husky",
  ".cargo",
  ".devcontainer",
  ".yarn",
  ".mvn",
  ".claude",
]);

export function ownFolder(): string {
  return process.env.CLAUDE_CONFIG_DIR || join(homedir(), ".claude");
}

export function realPath(path: string): string {
  try {
    return realpathSync.native(path);
  } catch {
    const parent = dirname(path);

    return parent === path ? path : join(realPath(parent), relative(parent, path));
  }
}

export function spelled(cwd: string, path: string): string[] {
  return [resolve(cwd, path), realPath(isAbsolute(path) ? path : `${cwd}${sep}${path}`)];
}

export function spellings(folder: string): string[] {
  return [...new Set([resolve(folder), realPath(folder)])];
}

export function under(folder: string, path: string): string | undefined {
  const inside = relative(folder, path);
  const isOutside = inside === "" || inside === ".." || inside.startsWith(`..${sep}`);

  return isOutside || isAbsolute(inside) ? undefined : inside.split(sep).join("/");
}

export function isInside(folders: string[], path: string): boolean {
  return folders.flatMap(spellings).some((folder) => under(folder, path) !== undefined);
}

export function isProtected(path: string): boolean {
  const parts = path.toLowerCase().split(/[\\/]/);

  const isClosed = parts.some((part, at) => {
    const isWorktree = part === ".claude" && parts[at + 1] === "worktrees" && at + 3 < parts.length;
    const isGitConfig = part === ".config" && parts[at + 1] === "git";

    return isGitConfig || (PROTECTED.has(part) && !isWorktree);
  });

  return isClosed || isInside([ownFolder()], path);
}
