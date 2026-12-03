import { constants, copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import type { AppConfig } from "./app-config";

const ICON_NAME = "AppIcon";

function bundleDir(exe: string): string {
  return join(dirname(exe), `${basename(exe)}.app`);
}

export function launchExe(config: AppConfig, platform: NodeJS.Platform = process.platform): string {
  if (platform !== "darwin") return config.exe;
  return join(bundleDir(config.exe), "Contents", "MacOS", basename(config.exe));
}

export function displayName(root: string): string {
  return `NoBS ${basename(resolve(root)).replace(/([a-z0-9])([A-Z])/g, "$1 $2")}`;
}

function newestIco(exe: string): string | undefined {
  const buildDir = join(dirname(exe), "build");
  if (!existsSync(buildDir)) return undefined;
  return readdirSync(buildDir)
    .filter((d) => d.startsWith(`${basename(exe)}-`))
    .map((d) => join(buildDir, d, "out", "icon.ico"))
    .filter((p) => existsSync(p))
    .sort((a, b) => statSync(b).mtimeMs - statSync(a).mtimeMs)[0];
}

function writeIcns(ico: string, icns: string): boolean {
  const work = mkdtempSync(join(tmpdir(), "nobs-icon-"));
  const png = join(work, "icon.png");
  const ok = [
    ["sips", "-s", "format", "png", ico, "--out", png],
    ["sips", "-s", "format", "icns", png, "--out", icns],
  ].every((cmd) => Bun.spawnSync(cmd, { stdout: "ignore", stderr: "pipe" }).exitCode === 0);
  rmSync(work, { recursive: true, force: true });
  return ok;
}

function bundleIdentifier(exe: string): string {
  return `os.nobs.${exe.replaceAll("_", "-")}`;
}

function sign(config: AppConfig, exe: string) {
  if (config.macSigningIdentity === undefined) return;
  const app = bundleDir(config.exe);
  const args = ["codesign", "--force", "--sign", config.macSigningIdentity, "--identifier", bundleIdentifier(exe), app];
  const result = Bun.spawnSync(args, { stdout: "pipe", stderr: "pipe" });
  if (result.exitCode !== 0) throw new Error(`codesign failed for ${app}: ${result.stderr.toString().trim()}`);
}

function infoPlist(name: string, exe: string, icon: boolean): string {
  const entries: [string, string][] = [
    ["CFBundleExecutable", exe],
    ["CFBundleIdentifier", bundleIdentifier(exe)],
    ["CFBundleName", name],
    ["CFBundleDisplayName", name],
    ["CFBundlePackageType", "APPL"],
    ["CFBundleShortVersionString", "0.0.0"],
    ["NSMicrophoneUsageDescription", `${name} uses the microphone only when you ask it to record.`],
    ...(icon ? ([["CFBundleIconFile", ICON_NAME]] as [string, string][]) : []),
  ];
  const body = entries.map(([k, v]) => `  <key>${k}</key>\n  <string>${v}</string>`).join("\n");
  return `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
${body}
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
`;
}

export function bundle(config: AppConfig) {
  if (process.platform !== "darwin") return;
  const exe = basename(config.exe);
  const contents = join(bundleDir(config.exe), "Contents");
  const resources = join(contents, "Resources");
  mkdirSync(join(contents, "MacOS"), { recursive: true });
  mkdirSync(resources, { recursive: true });
  const target = launchExe(config);
  rmSync(target, { force: true });
  copyFileSync(config.exe, target, constants.COPYFILE_FICLONE);
  const ico = newestIco(config.exe);
  const icon = ico !== undefined && writeIcns(ico, join(resources, `${ICON_NAME}.icns`));
  if (!icon) console.warn(`no app icon for ${exe}: icon.ico from build-icon not found or not convertible`);
  writeFileSync(join(contents, "Info.plist"), infoPlist(displayName(config.root), exe, icon));
  sign(config, exe);
}
