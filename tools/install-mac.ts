import { accessSync, constants, existsSync, mkdirSync, mkdtempSync, renameSync, rmSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { basename, join } from "node:path";
import { type AppConfig, TARGET_DIR, cargo, commandArgs } from "./app-config";
import { bundledExe, displayName, launchExe, packageVersion, writeBundle } from "./bundle-mac";
import { NOTICES_FILE, writeNotices } from "./notices";
import { pathHint, registerLink } from "./path-register";
import { runningPids, stopRunning } from "./stop-running";

const SYSTEM_APPLICATIONS = "/Applications";
const USER_APPLICATIONS = join(homedir(), "Applications");

function writable(dir: string): boolean {
  try {
    accessSync(dir, constants.W_OK);
    return true;
  } catch {
    return false;
  }
}

function destinationDir(): string {
  if (writable(SYSTEM_APPLICATIONS)) return SYSTEM_APPLICATIONS;
  console.warn(`${SYSTEM_APPLICATIONS} is not writable; installing into ${USER_APPLICATIONS}`);
  mkdirSync(USER_APPLICATIONS, { recursive: true });
  return USER_APPLICATIONS;
}

function run(cmd: string[]) {
  const result = Bun.spawnSync(cmd, { stdout: "pipe", stderr: "pipe" });
  if (result.exitCode !== 0) throw new Error(`${cmd.join(" ")} failed: ${result.stderr.toString().trim()}`);
  return result.stdout.toString();
}

const OWN_BUNDLE_PREFIX = "os.a.";

function ownedOrAbsent(app: string): boolean {
  if (!existsSync(app)) return true;
  const plist = join(app, "Contents", "Info.plist");
  const id = Bun.spawnSync(["plutil", "-extract", "CFBundleIdentifier", "raw", plist], { stdout: "pipe", stderr: "ignore" });
  return id.exitCode === 0 && id.stdout.toString().trim().startsWith(OWN_BUNDLE_PREFIX);
}

function replace(staged: string, app: string) {
  if (!ownedOrAbsent(app)) {
    throw new Error(`${app} belongs to another app (its bundle id does not start with ${OWN_BUNDLE_PREFIX}); move it away and install again`);
  }
  const incoming = `${app}.installing`;
  const outgoing = `${app}.replaced`;
  rmSync(incoming, { recursive: true, force: true });
  rmSync(outgoing, { recursive: true, force: true });
  run(["ditto", staged, incoming]);
  const hadPrevious = existsSync(app);
  if (hadPrevious) renameSync(app, outgoing);
  try {
    renameSync(incoming, app);
  } catch (error) {
    if (hadPrevious) renameSync(outgoing, app);
    throw error;
  }
  rmSync(outgoing, { recursive: true, force: true });
}

export function whyNotNow(config: AppConfig, exes: string[]): string | undefined {
  if (config.mustBeClosed !== true) return undefined;
  const running = exes.flatMap(runningPids);
  if (running.length === 0) return undefined;
  return `${displayName(config.root)} is open (${running.join(", ")}). Quit it and install again.`;
}

function mayReplace(config: AppConfig, exes: string[]): boolean {
  const why = whyNotNow(config, exes);
  if (why !== undefined) console.error(why);
  return why === undefined;
}

async function stopInstances(config: AppConfig, exes: string[]): Promise<number[]> {
  if (config.mustBeClosed === true) return [];
  const stopped: number[] = [];
  for (const exe of new Set([config.exe, launchExe(config), ...exes])) stopped.push(...(await stopRunning(exe)));
  if (stopped.length > 0) console.log(`stopped ${stopped.join(", ")}`);
  return stopped;
}

function registerCommand(config: AppConfig, app: string) {
  const binDir = join(homedir(), ".local", "bin");
  const target = bundledExe(app, config.exe);
  const result = registerLink(binDir, basename(config.exe), target, [SYSTEM_APPLICATIONS, USER_APPLICATIONS]);
  console.log(result.message);
  const hint = pathHint(binDir, process.env.PATH ?? "");
  if (hint !== undefined) console.log(hint);
}

export async function installMac(config: AppConfig): Promise<number> {
  const identity = config.macSigningIdentity;
  if (identity === undefined) {
    console.error(
      "install needs a signing identity (macSigningIdentity in tools/cargo-args.ts, e.g. A_MAC_SIGN_IDENTITY): " +
        "an ad-hoc signature changes with every build and macOS drops the app's privacy grants",
    );
    return 1;
  }
  const name = `${displayName(config.root)}.app`;
  const releaseExe = join(TARGET_DIR, "release", basename(config.exe));
  const installed = [SYSTEM_APPLICATIONS, USER_APPLICATIONS].map((dir) => bundledExe(join(dir, name), config.exe));
  if (!mayReplace(config, [releaseExe, ...installed])) return 1;
  const result = cargo(config, commandArgs(config).release);
  if (result.exitCode !== 0) return result.exitCode ?? 1;

  const staging = mkdtempSync(join(tmpdir(), "a-install-"));
  try {
    const staged = join(staging, name);
    const notices = join(staging, NOTICES_FILE);
    writeNotices(config, notices);
    writeBundle(config, { exe: releaseExe, app: staged, signingIdentity: identity, resources: [notices] });
    if (!mayReplace(config, [releaseExe, ...installed])) return 1;
    const stopped = await stopInstances(config, [releaseExe, ...installed]);
    const app = join(destinationDir(), name);
    replace(staged, app);
    if (stopped.length > 0) {
      run(["open", app]);
      console.log(`restarted  ${app}`);
    }
    const plist = join(app, "Contents", "Info.plist");
    const agent = Bun.spawnSync(["plutil", "-extract", "LSUIElement", "raw", plist], { stdout: "pipe", stderr: "ignore" });
    console.log(`installed  ${app}`);
    registerCommand(config, app);
    console.log(`version    ${packageVersion(config.root)}`);
    console.log(`signed by  ${identity}`);
    console.log(`LSUIElement ${agent.exitCode === 0 ? agent.stdout.toString().trim() : "not set"}`);
    return 0;
  } finally {
    rmSync(staging, { recursive: true, force: true });
  }
}
