import { constants, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import type { AppConfig } from "./app-config";

const ICON_NAME = "AppIcon";

export type BundleSpec = { exe: string; app: string; signingIdentity?: string; resources?: string[] };

function bundleDir(exe: string): string {
  return join(dirname(exe), `${basename(exe)}.app`);
}

export function bundledExe(app: string, exe: string): string {
  return join(app, "Contents", "MacOS", basename(exe));
}

export function launchExe(config: AppConfig, platform: NodeJS.Platform = process.platform): string {
  if (platform !== "darwin") return config.exe;
  return bundledExe(bundleDir(config.exe), config.exe);
}

export function displayName(root: string): string {
  const words = basename(resolve(root)).split("-");
  return words.map((word) => word.charAt(0).toUpperCase() + word.slice(1)).join(" ");
}

export function bundleIdentifier(exe: string): string {
  return `os.a.${basename(exe).replaceAll("_", "-")}`;
}

export function packageVersion(root: string): string {
  let inPackage = false;
  for (const line of readFileSync(join(root, "Cargo.toml"), "utf8").split("\n").map((l) => l.trim())) {
    if (line.startsWith("[")) inPackage = line === "[package]";
    else if (inPackage) {
      const match = /^version\s*=\s*"([^"]+)"/.exec(line);
      if (match) return match[1];
    }
  }
  throw new Error(`no [package] version in ${join(root, "Cargo.toml")}`);
}

function newestIco(exe: string): string | undefined {
  const buildDir = join(dirname(exe), "build");
  if (!existsSync(buildDir)) return undefined;
  const nested = join(buildDir, basename(exe));
  const units = [
    ...readdirSync(buildDir)
      .filter((d) => d.startsWith(`${basename(exe)}-`))
      .map((d) => join(buildDir, d)),
    ...(existsSync(nested) && statSync(nested).isDirectory() ? readdirSync(nested).map((d) => join(nested, d)) : []),
  ];
  return units
    .map((unit) => join(unit, "out", "icon.ico"))
    .filter((p) => existsSync(p))
    .sort((a, b) => statSync(b).mtimeMs - statSync(a).mtimeMs)[0];
}

function writeIcns(ico: string, icns: string): boolean {
  const work = mkdtempSync(join(tmpdir(), "a-icon-"));
  const png = join(work, "icon.png");
  const ok = [
    ["sips", "-s", "format", "png", ico, "--out", png],
    ["sips", "-s", "format", "icns", png, "--out", icns],
  ].every((cmd) => Bun.spawnSync(cmd, { stdout: "ignore", stderr: "pipe" }).exitCode === 0);
  rmSync(work, { recursive: true, force: true });
  return ok;
}

function sign(identity: string, exe: string, app: string) {
  const args = ["codesign", "--force", "--sign", identity, "--identifier", bundleIdentifier(exe), app];
  const result = Bun.spawnSync(args, { stdout: "pipe", stderr: "pipe" });
  if (result.exitCode !== 0) throw new Error(`codesign failed for ${app}: ${result.stderr.toString().trim()}`);
}

type PlistSpec = {
  name: string;
  exe: string;
  version: string;
  hasIcon: boolean;
  isMenuBarAgent: boolean;
  usage: Record<string, string>;
  allowsLocalNetworking: boolean;
};

const LOCAL_NETWORKING = `
  <key>NSAppTransportSecurity</key>
  <dict>
    <key>NSAllowsLocalNetworking</key>
    <true/>
  </dict>`;

export function infoPlist(spec: PlistSpec): string {
  const { name, exe, version, hasIcon, isMenuBarAgent, usage, allowsLocalNetworking } = spec;
  const entries: [string, string][] = [
    ["CFBundleExecutable", exe],
    ["CFBundleIdentifier", bundleIdentifier(exe)],
    ["CFBundleName", name],
    ["CFBundleDisplayName", name],
    ["CFBundlePackageType", "APPL"],
    ["CFBundleShortVersionString", version],
    ["CFBundleVersion", version],
    ["NSMicrophoneUsageDescription", `${name} uses the microphone only when you ask it to record.`],
    ...Object.entries(usage),
    ...(hasIcon ? ([["CFBundleIconFile", ICON_NAME]] as [string, string][]) : []),
  ];
  const body = entries.map(([k, v]) => `  <key>${k}</key>\n  <string>${v}</string>`).join("\n");
  return `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
${body}
  <key>NSHighResolutionCapable</key>
  <true/>${isMenuBarAgent ? "\n  <key>LSUIElement</key>\n  <true/>" : ""}${allowsLocalNetworking ? LOCAL_NETWORKING : ""}
</dict>
</plist>
`;
}

export function writeBundle(config: AppConfig, spec: BundleSpec) {
  const exe = basename(spec.exe);
  const contents = join(spec.app, "Contents");
  const resources = join(contents, "Resources");
  mkdirSync(join(contents, "MacOS"), { recursive: true });
  mkdirSync(resources, { recursive: true });
  const target = bundledExe(spec.app, spec.exe);
  rmSync(target, { force: true });
  copyFileSync(spec.exe, target, constants.COPYFILE_FICLONE);
  const ico = newestIco(spec.exe);
  const icon = ico !== undefined && writeIcns(ico, join(resources, `${ICON_NAME}.icns`));
  if (!icon) console.warn(`no app icon for ${exe}: icon.ico from build-icon not found or not convertible`);
  const plist = infoPlist({
    name: displayName(config.root),
    exe,
    version: packageVersion(config.root),
    hasIcon: icon,
    isMenuBarAgent: config.macMenuBarAgent === true,
    usage: config.macUsageDescriptions ?? {},
    allowsLocalNetworking: config.macAllowsLocalNetworking === true,
  });
  writeFileSync(join(contents, "Info.plist"), plist);
  for (const file of spec.resources ?? []) copyFileSync(file, join(resources, basename(file)));
  if (spec.signingIdentity !== undefined) sign(spec.signingIdentity, exe, spec.app);
}

export function bundle(config: AppConfig) {
  if (process.platform !== "darwin") return;
  writeBundle(config, { exe: config.exe, app: bundleDir(config.exe), signingIdentity: config.macSigningIdentity });
}
