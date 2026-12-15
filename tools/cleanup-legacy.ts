import { existsSync, mkdirSync, readdirSync, renameSync, rmdirSync, rmSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";

type Leftover = { what: string; present: () => boolean; remove: () => string[] };

const apply = process.argv.includes("--apply");
const LEGACY = "NoBS";
const SHORT_LIVED = "a";
const RECORD_OLD = "Audio";

function env(name: string): string | undefined {
  const value = process.env[name];
  return value === undefined || value === "" ? undefined : value;
}

const ROOT = join(env(process.platform === "win32" ? "USERPROFILE" : "HOME") ?? homedir(), ".apps");

function moveItem(from: string, to: string, kept: string[]): void {
  if (existsSync(to)) {
    kept.push(`kept     ${from}: ${to} already exists`);
    return;
  }
  mkdirSync(dirname(to), { recursive: true });
  renameSync(from, to);
}

function removeIfEmpty(dir: string): void {
  if (existsSync(dir) && readdirSync(dir).length === 0) rmdirSync(dir);
}

function mergeInto(from: string, to: string, kept: string[]): void {
  for (const entry of readdirSync(from)) moveItem(join(from, entry), join(to, entry), kept);
  removeIfEmpty(from);
}

function isDir(path: string): boolean {
  return existsSync(path) && statSync(path).isDirectory();
}

function isFile(path: string): boolean {
  return existsSync(path) && statSync(path).isFile();
}

function folder(what: string, path: string, keepIfPresent: () => string[] = () => []): Leftover {
  return {
    what: `${what}: ${path}`,
    present: () => existsSync(path),
    remove: () => {
      const unmoved = keepIfPresent().filter(isFile);
      if (unmoved.length > 0) throw new Error(`Tasks settings were not moved out: ${unmoved.join(", ")}`);
      rmSync(path, { recursive: true, force: true });
      return [];
    },
  };
}

function suiteFolder(from: string): Leftover {
  return {
    what: `old settings and data: ${from} (moved into ${ROOT})`,
    present: () => isDir(from),
    remove: () => {
      const kept: string[] = [];
      for (const entry of readdirSync(from)) {
        const source = join(from, entry);
        if (isDir(source)) mergeInto(source, join(ROOT, entry.toLowerCase()), kept);
        else moveItem(source, join(ROOT, entry), kept);
      }
      removeIfEmpty(from);
      return kept;
    },
  };
}

function data(base: string | undefined): Leftover[] {
  if (base === undefined) return [];
  return [suiteFolder(join(base, SHORT_LIVED)), suiteFolder(join(base, LEGACY))];
}

function recordData(dir: string, parent?: string): Leftover {
  const settings = join(dir, "settings.json");
  const unsaved = join(dir, "unsaved");
  const to = join(ROOT, "record");
  return {
    what: `old Record settings and recordings: ${dir} (moved into ${to})`,
    present: () => isFile(settings) || isDir(unsaved),
    remove: () => {
      const kept: string[] = [];
      if (isFile(settings)) moveItem(settings, join(to, "settings.json"), kept);
      if (isDir(unsaved)) mergeInto(unsaved, join(to, "unsaved"), kept);
      removeIfEmpty(dir);
      if (parent !== undefined) removeIfEmpty(parent);
      return kept;
    },
  };
}

function tasksSettings(installDir: string): Leftover {
  const settings = join(installDir, "settings.json");
  const to = join(ROOT, "tasks", "settings.json");
  return {
    what: `old Tasks settings: ${settings} (moved to ${to})`,
    present: () => isFile(settings),
    remove: () => {
      if (!existsSync(to)) {
        moveItem(settings, to, []);
        return [];
      }
      const aside = join(ROOT, "tasks", `settings.old-${Date.now()}.json`);
      moveItem(settings, aside, []);
      return [`kept     ${settings}: ${to} already exists, the old file is now ${aside}`];
    },
  };
}

function oldBundleNames(dir: string): string[] {
  if (!existsSync(dir)) return [];
  return readdirSync(dir).filter((name) => name.startsWith(`${LEGACY} `) && name.endsWith(".app"));
}

function bundles(dir: string): Leftover[] {
  return oldBundleNames(dir).map((name) =>
    folder("old app", join(dir, name), () => [join(dir, name, "Contents", "MacOS", "settings.json")]),
  );
}

function bundleTasksSettings(dir: string): Leftover[] {
  return oldBundleNames(dir)
    .filter((name) => /task/i.test(name))
    .map((name) => tasksSettings(join(dir, name, "Contents", "MacOS")));
}

function currentBundleTasksSettings(): Leftover[] {
  return ["/Applications", join(homedir(), "Applications")].map((dir) =>
    tasksSettings(join(dir, "Tasks.app", "Contents", "MacOS")),
  );
}

function installTasksSettings(programs: string): Leftover[] {
  if (!isDir(programs)) return [];
  return readdirSync(programs)
    .filter((name) => /task/i.test(name))
    .map((name) => tasksSettings(join(programs, name)));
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
  const userApplications = join(homedir(), "Applications");
  const support = join(homedir(), "Library", "Application Support");
  return [
    ...bundleTasksSettings("/Applications"),
    ...bundleTasksSettings(userApplications),
    ...currentBundleTasksSettings(),
    ...bundles("/Applications"),
    ...bundles(userApplications),
    launchAgent("com.nobs.start"),
    launchAgent("os.nobs.nobs-whisper"),
    ...data(support),
    recordData(join(support, RECORD_OLD)),
  ];
}

function windowsLeftovers(): Leftover[] {
  const appData = env("APPDATA");
  const localAppData = env("LOCALAPPDATA");
  const programs = localAppData === undefined ? undefined : join(localAppData, "Programs", LEGACY);
  return [
    runValue("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
    runValue("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run"),
    ...(localAppData === undefined ? [] : installTasksSettings(join(localAppData, "Programs", SHORT_LIVED))),
    ...(programs === undefined ? [] : [
          ...installTasksSettings(programs),
          folder("old installs", programs, () =>
            isDir(programs) ? readdirSync(programs).map((name) => join(programs, name, "settings.json")) : [],
          ),
        ]),
    ...(appData === undefined
      ? []
      : [folder("old Start menu folder", join(appData, "Microsoft", "Windows", "Start Menu", "Programs", LEGACY))]),
    ...data(appData),
    ...data(localAppData),
    ...(appData === undefined ? [] : [recordData(join(appData, RECORD_OLD, "config"), join(appData, RECORD_OLD))]),
    ...(localAppData === undefined
      ? []
      : [recordData(join(localAppData, RECORD_OLD, "data"), join(localAppData, RECORD_OLD))]),
  ];
}

function unixLeftovers(): Leftover[] {
  const config = env("XDG_CONFIG_HOME") ?? join(homedir(), ".config");
  const share = env("XDG_DATA_HOME") ?? join(homedir(), ".local", "share");
  return [
    ...data(config),
    ...data(share),
    recordData(join(config, RECORD_OLD.toLowerCase())),
    recordData(join(share, RECORD_OLD.toLowerCase())),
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
if (!apply) console.log(`\ndry run: quit the old apps, then pass --apply to move settings into ${ROOT} and remove the rest`);
process.exit(failed ? 1 : 0);
