import { rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { build } from "./build";
import { host } from "./host";
import { runOnEmulator, runOnPhone } from "./job";
import { pair } from "./pair";
import type { BuildType } from "./rust";
import { APP_ROOT, androidEnv } from "./sdk";
import { SCREENS, shot } from "./shot";
import { chooseTarget } from "./target";

const DEMO = "--demo";

const USAGE = `usage: bun tools/dev.ts <command>
  build [--release]                          build Rust, the Kotlin bindings and the APK
  test                                       build and run the unit tests
  run [--emulator] [--release] [--headless]  build, install and start; the debug app if not told
  run --demo[=<screen>] [--headless]         the debug app with fixed data, on the emulator:
                                             ${SCREENS.join("|")}
  install [--emulator] [--debug]             the same with the release app
  shot [screens] [--font=<1 to 2.9>] [--out=<folder>] [--headless]
                                             pictures of these demo screens, light and dark, on the
                                             emulator, into docs/img; all but stream if not told
  host [--data=<folder>] [--window]          a built Harness with the fake agent that shares, in a
                                             temp folder, until Ctrl+C; --data keeps the folder.
                                             It has no window without --window: it prints the
                                             question of a device; type "let in" or "refuse"
  pair <file> --emulator [--headless]        open the pairing link that host wrote in the debug app
  stop                                       stop Gradle's daemons
Without --emulator a connected phone comes first. --headless starts the emulator without a window.`;

const DEMO_FLAGS = [DEMO, ...SCREENS.map((screen) => `${DEMO}=${screen}`)];
const FLAGS = ["--release", "--debug", "--emulator", "--headless", ...DEMO_FLAGS];

const appId = { debug: "os.a.harness.debug", release: "os.a.harness" };

function demoOf(flags: string[]): string | undefined {
  const flag = flags.find((one) => DEMO_FLAGS.includes(one));

  return flag && (flag.slice(DEMO.length + 1) || SCREENS[0]);
}

async function deliver(type: BuildType, flags: string[]): Promise<boolean> {
  const screen = demoOf(flags);
  const target = await chooseTarget(flags.includes("--emulator") || screen !== undefined);
  const apk = join(tmpdir(), `harness-android-${process.pid}.apk`);

  console.log(`${type} app for the ${target.kind} ${target.name}`);

  try {
    if (!(await build({ type, copyTo: apk }))) {
      return false;
    }

    const app = { apk, id: appId[type], screen };

    if (target.kind === "phone") {
      await runOnPhone(target.name, app, target.isProtected);
    } else {
      await runOnEmulator(target.name, app, flags.includes("--headless") ? ["--headless"] : []);
    }

    return true;
  } finally {
    rmSync(apk, { force: true });
  }
}

async function stopGradle(): Promise<boolean> {
  const stop = Bun.spawn([join(APP_ROOT, "gradlew"), "--stop"], {
    cwd: APP_ROOT,
    env: androidEnv(),
    stdio: ["ignore", "inherit", "inherit"],
  });

  return (await stop.exited) === 0;
}

function orUsage(isDone: boolean | undefined): boolean {
  if (isDone === undefined) {
    console.error(USAGE);
  }

  return isDone ?? false;
}

function isKnown(command: string | undefined, flags: string[]): boolean {
  const canShowDemo = command === "run" && !flags.includes("--release");

  return flags.every((flag) => FLAGS.includes(flag)) && (canShowDemo || !demoOf(flags));
}

async function main(): Promise<boolean> {
  const [command, ...flags] = process.argv.slice(2);

  switch (command) {
    case "shot":
      return orUsage(await shot(flags, appId.debug));
    case "host":
      return orUsage(await host(flags));
    case "pair":
      return orUsage(await pair(flags));
  }

  if (!isKnown(command, flags)) {
    return orUsage(undefined);
  }

  switch (command) {
    case "build":
      return build({ type: flags.includes("--release") ? "release" : "debug" });
    case "test":
      return build({ type: "debug", test: true });
    case "run":
      return deliver(flags.includes("--release") ? "release" : "debug", flags);
    case "install":
      return deliver(flags.includes("--debug") ? "debug" : "release", flags);
    case "stop":
      return stopGradle();
    default:
      return orUsage(undefined);
  }
}

try {
  process.exitCode = (await main()) ? 0 : 1;
} catch (error) {
  console.error((error as Error).message);
  process.exitCode = 1;
}
