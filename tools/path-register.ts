import { lstatSync, mkdirSync, readlinkSync, rmSync, symlinkSync } from "node:fs";
import { delimiter, dirname, isAbsolute, join, resolve, sep } from "node:path";

export type LinkStatus = "created" | "unchanged" | "replaced" | "skipped";

export interface LinkResult {
  status: LinkStatus;
  link: string;
  message: string;
}

function normalised(dir: string, caseInsensitive: boolean): string {
  const trimmed = dir.trim().replace(/[\\/]+$/, "");
  return caseInsensitive ? trimmed.replaceAll("/", "\\").toLowerCase() : trimmed;
}

export function onPath(dir: string, pathVar: string, caseInsensitive = false, separator = delimiter): boolean {
  const wanted = normalised(dir, caseInsensitive);
  return pathVar.split(separator).some((entry) => entry.trim() !== "" && normalised(entry, caseInsensitive) === wanted);
}

export function expandWindowsVars(text: string, env: Record<string, string | undefined>): string {
  const byUpper = new Map(Object.entries(env).map(([k, v]) => [k.toUpperCase(), v]));
  return text.replace(/%([^%;]+)%/g, (whole, name: string) => byUpper.get(name.toUpperCase()) ?? whole);
}

export function mergeUserPath(
  current: string,
  dir: string,
  env: Record<string, string | undefined> = process.env,
): { path: string; added: boolean } {
  if (onPath(dir, expandWindowsVars(current, env), true, ";")) return { path: current, added: false };
  const kept = current.replace(/;+$/, "");
  return { path: kept === "" ? dir : `${kept};${dir}`, added: true };
}

function readLink(link: string): string | "file" | "absent" {
  let stat;
  try {
    stat = lstatSync(link);
  } catch {
    return "absent";
  }
  if (!stat.isSymbolicLink()) return "file";
  const raw = readlinkSync(link);
  return isAbsolute(raw) ? raw : resolve(dirname(link), raw);
}

function insideAny(path: string, roots: string[]): boolean {
  return roots.some((root) => path.startsWith(root.replace(/[\\/]+$/, "") + sep));
}

export function registerLink(binDir: string, name: string, target: string, bundleRoots: string[]): LinkResult {
  const link = join(binDir, name);
  const current = readLink(link);
  if (current === "file") {
    return { status: "skipped", link, message: `${link} is a regular file, not ours; left alone (the ${name} command is not registered)` };
  }
  if (current !== "absent" && !insideAny(current, bundleRoots)) {
    return { status: "skipped", link, message: `${link} points at ${current}, outside our bundles; left alone (the ${name} command is not registered)` };
  }
  if (current === target) return { status: "unchanged", link, message: `command    ${link} already points at ${target}` };
  mkdirSync(binDir, { recursive: true });
  if (current !== "absent") rmSync(link, { force: true });
  symlinkSync(target, link);
  const status = current === "absent" ? "created" : "replaced";
  return { status, link, message: `command    ${link} -> ${target}` };
}

export function pathHint(binDir: string, pathVar: string): string | undefined {
  if (onPath(binDir, pathVar)) return undefined;
  return `${binDir} is not on your PATH; add this line to ~/.zprofile and open a new terminal: export PATH="${binDir}:$PATH"`;
}
