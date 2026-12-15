import { existsSync, mkdirSync, readdirSync, renameSync, rmSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

type Leftover = { what: string; present: () => boolean; remove: () => string[] };

const apply = process.argv.includes("--apply");
const LEGACY = "NoBS";
const SUITE = "a";

function env(name: string): string | undefined {
  const value = process.env[name];
  return value === undefined || value === "" ? undefined : value;
}

function folder(what: string, path: string): Leftover {
  return {
    what: `${what}: ${path}`,
    present: () => existsSync(path),
    remove: () => {
      rmSync(path, { recursive: true, force: true });
      return [];
    },
  };
}

function data(base: string | undefined): Leftover[] {
  if (base === undefined) return [];
  const from = join(base, LEGACY);
  const to = join(base, SUITE);
  return [
    {
      what: `old settings and data: ${from} (moved into ${to})`,
      present: () => existsSync(from),
      remove: () => {
        mkdirSync(to, { recursive: true });
        const kept: string[] = [];
        for (const entry of readdirSync(from)) {
          const target = join(to, entry);
          if (existsSync(target)) kept.push(`kept     ${join(from, entry)}: ${target} already exists`);
          else renameSync(join(from, entry), target);
        }
        if (kept.length === 0) rmSync(from, { recursive: true, force: true });
        return kept;
      },
    },
  ];
}

function bundles(dir: string): Leftover[] {
  if (!existsSync(dir)) return [];
  return readdirSync(dir)
    .filter((name) => name.startsWith(`${LEGACY} `) && name.endsWith(".app"))
    .map((name) => folder("old app", join(dir, name)));
}

function launchAgent(label: string): Leftover {
  const plist = join(homedir(), "Library", "LaunchAgents", `${label}.plist`);
  return {
    what: `old login item: ${plist}`,
    present: () => existsSync(plist),
    remove: () => {
      Bun.spawnSync(["launchctl", "bootout", `gui/${process.getuid?.()}`, plist], { stdout: "ignore", stderr: "ignore" });
      rmSync(plist, { force: true });
      return [];
    },
  };
}

function runValue(key: string): Leftover {
  const value = `${LEGACY} Start`;
  return {
    what: `old login item: HKCU\\${key} "${value}"`,
    present: () => Bun.spawnSync(["reg", "query", `HKCU\\${key}`, "/v", value], { stdout: "ignore", stderr: "ignore" }).exitCode === 0,
    remove: () => {
      Bun.spawnSync(["reg", "delete", `HKCU\\${key}`, "/v", value, "/f"], { stdout: "ignore", stderr: "ignore" });
      return [];
    },
  };
}

function macLeftovers(): Leftover[] {
  return [
    ...bundles("/Applications"),
    ...bundles(join(homedir(), "Applications")),
    launchAgent("com.nobs.start"),
    launchAgent("os.nobs.nobs-whisper"),
    ...data(join(homedir(), "Library", "Application Support")),
  ];
}

function windowsLeftovers(): Leftover[] {
  const appData = env("APPDATA");
  const localAppData = env("LOCALAPPDATA");
  return [
    runValue("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
    runValue("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run"),
    ...(localAppData === undefined ? [] : [folder("old installs", join(localAppData, "Programs", LEGACY))]),
    ...(appData === undefined
      ? []
      : [folder("old Start menu folder", join(appData, "Microsoft", "Windows", "Start Menu", "Programs", LEGACY))]),
    ...data(appData),
    ...data(localAppData),
  ];
}

function unixLeftovers(): Leftover[] {
  return [
    ...data(env("XDG_CONFIG_HOME") ?? join(homedir(), ".config")),
    ...data(env("XDG_DATA_HOME") ?? join(homedir(), ".local", "share")),
  ];
}

const all =
  process.platform === "darwin" ? macLeftovers() : process.platform === "win32" ? windowsLeftovers() : unixLeftovers();
const found = all.filter((leftover) => leftover.present());

if (found.length === 0) {
  console.log(`nothing left from the ${LEGACY} apps`);
  process.exit(0);
}
let failed = false;
for (const leftover of found) {
  if (!apply) {
    console.log(`found    ${leftover.what}`);
    continue;
  }
  try {
    const kept = leftover.remove();
    console.log(`done     ${leftover.what}`);
    for (const line of kept) console.log(line);
  } catch (error) {
    failed = true;
    console.log(`failed   ${leftover.what}: ${(error as Error).message}`);
  }
}
const photos = join(homedir(), "Pictures", `${LEGACY} Start`);
if (existsSync(photos)) console.log(`kept     your photos: ${photos}`);
if (!apply) console.log("\ndry run: quit the old apps, then pass --apply to move settings to the new folders and remove the rest");
process.exit(failed ? 1 : 0);
