import { existsSync } from "node:fs";
import { dirname, join } from "node:path";

import { WORKSPACE_ROOT } from "../../../tools/app-config";
import { ADB, androidEnv } from "./sdk";

const SCRIPT = ".claude/skills/mobile-developer/device.ts";
const INTERRUPTED = 130;
const TOO_LONG = 124;
const LONGEST_MINUTES = 3;
const MINUTE_MS = 60_000;
const STOPPED = `stopped: an emulator run may take ${LONGEST_MINUTES} minutes, waiting included`;
const LEASE_MINUTES = "5";

const DEMO = "os.a.harness.demo.DemoActivity";

export type App = { apk: string; id: string; screen?: string };

function mainFolder(): string {
  const args = ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"];
  const result = Bun.spawnSync(args, { cwd: WORKSPACE_ROOT });

  return dirname(result.stdout.toString().trim());
}

function deviceHome(): string {
  const home = [WORKSPACE_ROOT, mainFolder()].find((folder) => existsSync(join(folder, SCRIPT)));

  if (!home) {
    throw new Error(`${SCRIPT} was not found; it is kept on the Mac and is not in git`);
  }

  return home;
}

function start(args: string[], stdout: "inherit" | "pipe") {
  const home = deviceHome();

  return Bun.spawn(["bun", join(home, SCRIPT), ...args], {
    cwd: home,
    env: androidEnv(),
    stdio: ["ignore", stdout, "inherit"],
  });
}

async function show(...args: string[]): Promise<void> {
  const exit = await start(args, "inherit").exited;

  if (exit !== 0) {
    throw new Error(`device.ts ${args[0]} ended with ${exit}`);
  }
}

export async function ask(...args: string[]): Promise<string> {
  const child = start(args, "pipe");
  const text = await new Response(child.stdout as ReadableStream).text();
  const exit = await child.exited;

  if (exit !== 0) {
    throw new Error(`device.ts ${args[0]} ended with ${exit}`);
  }

  return text.trim();
}

export async function emulatorName(): Promise<string> {
  const config = Bun.file(join(deviceHome(), "mobile-devices.json"));
  const { android } = (await config.json()) as { android?: { phone?: string } };

  if (!android?.phone) {
    throw new Error("mobile-devices.json names no android.phone, the emulator");
  }

  return android.phone;
}

function refuseLong(options: string[]): void {
  const at = options.indexOf("--timeout");

  if (at >= 0 && !(Number(options[at + 1]) <= LONGEST_MINUTES)) {
    throw new Error(`refused: an emulator run may take ${LONGEST_MINUTES} minutes at most`);
  }
}

export async function submitted(name: string, options: string[], command: string[]): Promise<void> {
  refuseLong(options);

  const owner = ["--owner", `harness-android-${process.pid}`];
  const job = await ask("submit", name, ...owner, ...options, "--", ...command);

  const end = (why: number) => {
    void show("cancel", job, ...owner).finally(() => process.exit(why));
  };

  const cancel = () => end(INTERRUPTED);
  let isLate = false;

  const limit = setTimeout(
    () => {
      isLate = true;

      console.error(STOPPED);

      end(TOO_LONG);
    },
    LONGEST_MINUTES * MINUTE_MS - performance.now(),
  );

  process.once("SIGINT", cancel);
  console.log(`job ${job} waits for ${name}`);

  try {
    await show("wait", job);
  } catch (error) {
    if (isLate) {
      await new Promise(() => {});
    }

    throw error;
  } finally {
    clearTimeout(limit);
    process.off("SIGINT", cancel);
  }
}

export async function runOnEmulator(name: string, app: App, options: string[]): Promise<void> {
  await submitted(name, options, ["bun", import.meta.path, app.apk, app.id, app.screen ?? ""]);
}

export async function installApp(device: string, apk: string): Promise<void> {
  await show("install", device, apk);
}

export async function startDemo(app: App): Promise<void> {
  const serial = process.env.MOBILE_DEVICE_SERIAL ?? "";

  const start = [
    "am",
    "start",
    "-W",
    "-n",
    `${app.id}/${DEMO}`,
    "--es",
    "screen",
    app.screen ?? "",
  ];

  const child = Bun.spawn([ADB, "-s", serial, "shell", ...start], {
    stdio: ["ignore", "inherit", "inherit"],
  });

  if ((await child.exited) !== 0) {
    throw new Error("the demo did not start");
  }
}

async function installAndLaunch(device: string, app: App): Promise<void> {
  await installApp(device, app.apk);

  if (app.screen) {
    await startDemo(app);

    return;
  }

  await show("launch", device, app.id);
}

export async function runOnPhone(name: string, app: App, isProtected: boolean): Promise<void> {
  if (isProtected) {
    console.log(`${name} is protected: it takes installs, but no lock`);
    await installAndLaunch(name, app);

    return;
  }

  const owner = ["--owner", `harness-android-${process.pid}`];

  await show("lock", name, ...owner, "--lease", LEASE_MINUTES);

  try {
    await installAndLaunch(name, app);
  } finally {
    await show("release", name, ...owner);
  }
}

if (import.meta.main) {
  const apk = process.argv[2] ?? "";
  const id = process.argv[3] ?? "";
  const screen = process.argv[4];

  await installAndLaunch(process.env.MOBILE_DEVICE ?? "", { apk, id, screen });
}
