import { copyFileSync, existsSync, mkdirSync, renameSync, rmSync } from "node:fs";
import { basename, join } from "node:path";
import { type AppConfig, TARGET_DIR, cargo, commandArgs } from "./app-config";
import { displayName, packageVersion } from "./bundle-mac";
import { NOTICES_FILE, writeNotices } from "./notices";
import { mergeUserPath } from "./path-register";
import { stopRunning } from "./stop-running";

function knownFolder(variable: string): string {
  const dir = process.env[variable];
  if (dir === undefined) throw new Error(`${variable} is not set`);
  return dir;
}

function quoted(text: string): string {
  return `'${text.replace(/['‘-‛]/g, (quote) => quote + quote)}'`;
}

function powershell(script: string) {
  const encoded = Buffer.from(`$ErrorActionPreference = 'Stop'\n${script}`, "utf16le").toString("base64");
  const result = Bun.spawnSync(["powershell", "-NoProfile", "-NonInteractive", "-EncodedCommand", encoded], {
    stdout: "pipe",
    stderr: "pipe",
  });
  if (result.exitCode !== 0) throw new Error(`powershell failed: ${result.stderr.toString().trim()}`);
  return result.stdout.toString();
}

const USER_ENV_KEY = "'HKCU:\\Environment'";

const BROADCAST_SETTING_CHANGE = [
  "Add-Type -Namespace NoBS -Name Env -MemberDefinition @'",
  '[DllImport("user32.dll", CharSet = CharSet.Unicode)]',
  "public static extern IntPtr SendMessageTimeout(IntPtr hWnd, uint msg, UIntPtr wParam, string lParam, uint flags, uint timeout, out UIntPtr result);",
  "'@",
  "$result = [UIntPtr]::Zero",
  "[void][NoBS.Env]::SendMessageTimeout([IntPtr]0xffff, 0x1A, [UIntPtr]::Zero, 'Environment', 2, 5000, [ref]$result)",
].join("\n");

function addToUserPath(dir: string) {
  const read = `[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false; (Get-Item -LiteralPath ${USER_ENV_KEY}).GetValue('Path', '', 'DoNotExpandEnvironmentNames')`;
  const current = powershell(read).replace(/^﻿/, "").replace(/\r?\n$/, "");
  const merged = mergeUserPath(current, dir);
  if (!merged.added) return;
  powershell(
    `New-ItemProperty -LiteralPath ${USER_ENV_KEY} -Name 'Path' -PropertyType ExpandString -Value ${quoted(merged.path)} -Force | Out-Null\n` +
      BROADCAST_SETTING_CHANGE,
  );
  console.log(`Added ${dir} to your user PATH; open a new terminal`);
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
  try {
    rmSync(outgoing, { force: true });
  } catch (error) {
    console.log(`left       ${outgoing} (${(error as Error).message}); the next install removes it`);
  }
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
  const dir = join(knownFolder("LOCALAPPDATA"), "Programs", "a", name);
  const installed = join(dir, exeName);
  const consoleBin = config.windowsConsoleBin;
  const releaseConsole = consoleBin === undefined ? undefined : join(TARGET_DIR, "release", `${consoleBin}.exe`);
  const installedConsole = join(dir, `${basename(exeName, ".exe")}.com`);

  const notices = join(TARGET_DIR, "release", NOTICES_FILE);
  writeNotices(config, notices);

  const stopped: number[] = [];
  for (const exe of new Set([config.exe, releaseExe, installed])) stopped.push(...(await stopRunning(exe)));
  if (stopped.length > 0) console.log(`stopped ${stopped.join(", ")}`);
  if (releaseConsole !== undefined) {
    const consoles = await stopRunning(installedConsole);
    if (consoles.length > 0) console.log(`stopped ${consoles.join(", ")} (${basename(installedConsole)})`);
  }

  mkdirSync(dir, { recursive: true });
  replace(releaseExe, installed);
  if (releaseConsole !== undefined) {
    replace(releaseConsole, installedConsole);
    console.log(`console    ${installedConsole}`);
  }
  copyFileSync(notices, join(dir, NOTICES_FILE));

  const menu = join(knownFolder("APPDATA"), "Microsoft", "Windows", "Start Menu", "Programs", "a");
  mkdirSync(menu, { recursive: true });
  const link = join(menu, `${name}.lnk`);
  writeShortcut(link, installed, dir);

  addToUserPath(dir);

  if (stopped.length > 0) {
    powershell(`Start-Process -FilePath ${quoted(installed)} -WorkingDirectory ${quoted(dir)}`);
    console.log(`restarted  ${installed}`);
  }
  console.log(`installed  ${installed}`);
  console.log(`version    ${packageVersion(config.root)}`);
  console.log(`shortcut   ${link}`);
  return 0;
}
