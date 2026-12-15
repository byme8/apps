import { copyFileSync, existsSync, mkdirSync, renameSync, rmSync } from "node:fs";
import { basename, join } from "node:path";
import { type AppConfig, TARGET_DIR, cargo, commandArgs } from "./app-config";
import { displayName, packageVersion } from "./bundle-mac";
import { NOTICES_FILE, writeNotices } from "./notices";
import { stopRunning } from "./stop-running";

function knownFolder(variable: string): string {
  const dir = process.env[variable];
  if (dir === undefined) throw new Error(`${variable} is not set`);
  return dir;
}

function quoted(text: string): string {
  return `'${text.replaceAll("'", "''")}'`;
}

function powershell(script: string) {
  const result = Bun.spawnSync(["powershell", "-NoProfile", "-NonInteractive", "-Command", script], {
    stdout: "pipe",
    stderr: "pipe",
  });
  if (result.exitCode !== 0) throw new Error(`powershell failed: ${result.stderr.toString().trim()}`);
}

function replace(source: string, target: string) {
  const incoming = `${target}.installing`;
  const outgoing = `${target}.replaced`;
  rmSync(incoming, { force: true });
  rmSync(outgoing, { force: true });
  copyFileSync(source, incoming);
  const hadPrevious = existsSync(target);
  if (hadPrevious) renameSync(target, outgoing);
  try {
    renameSync(incoming, target);
  } catch (error) {
    if (hadPrevious) renameSync(outgoing, target);
    throw error;
  }
  rmSync(outgoing, { force: true });
}

function writeShortcut(link: string, exe: string, dir: string) {
  const script = [
    `$s = (New-Object -ComObject WScript.Shell).CreateShortcut(${quoted(link)})`,
    `$s.TargetPath = ${quoted(exe)}`,
    `$s.WorkingDirectory = ${quoted(dir)}`,
    `$s.IconLocation = ${quoted(`${exe},0`)}`,
    "$s.Save()",
  ].join("; ");
  powershell(script);
}

export async function installWindows(config: AppConfig): Promise<number> {
  const result = cargo(config, commandArgs(config).release);
  if (result.exitCode !== 0) return result.exitCode ?? 1;

  const name = displayName(config.root);
  const exeName = basename(config.exe);
  const releaseExe = join(TARGET_DIR, "release", exeName);
  const dir = join(knownFolder("LOCALAPPDATA"), "Programs", "NoBS", name);
  const installed = join(dir, exeName);

  const notices = join(TARGET_DIR, "release", NOTICES_FILE);
  writeNotices(config, notices);

  const stopped: number[] = [];
  for (const exe of new Set([config.exe, releaseExe, installed])) stopped.push(...(await stopRunning(exe)));
  if (stopped.length > 0) console.log(`stopped ${stopped.join(", ")}`);

  mkdirSync(dir, { recursive: true });
  replace(releaseExe, installed);
  copyFileSync(notices, join(dir, NOTICES_FILE));

  const menu = join(knownFolder("APPDATA"), "Microsoft", "Windows", "Start Menu", "Programs", "NoBS");
  mkdirSync(menu, { recursive: true });
  const link = join(menu, `${name}.lnk`);
  writeShortcut(link, installed, dir);

  if (stopped.length > 0) {
    powershell(`Start-Process -FilePath ${quoted(installed)} -WorkingDirectory ${quoted(dir)}`);
    console.log(`restarted  ${installed}`);
  }
  console.log(`installed  ${installed}`);
  console.log(`version    ${packageVersion(config.root)}`);
  console.log(`shortcut   ${link}`);
  return 0;
}
