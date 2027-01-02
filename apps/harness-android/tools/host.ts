import { existsSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";

import { launchExe } from "../../../tools/bundle-mac";
import { config } from "../../harness/tools/cargo-args";
import { speakWith } from "./hidden";

const DATA = "--data=";
const WINDOW = "--window";
const SHORT_TMP = "/private/tmp/hh-";
const OF_THE_USER = /^(HARNESS_|A_APPEARANCE$)/;
const LONGEST_LEAVE_MS = 20_000;
const LOOK_MS = 200;

type Place = { root: string; isKept: boolean };
type Run = { exe: string; link: string; temp: string; hasWindow: boolean };

function placeOf(args: string[]): Place | undefined {
  if (args.length === 0) {
    return { root: mkdtempSync(join(tmpdir(), "harness-host-")), isKept: false };
  }

  const folder = args[0]?.startsWith(DATA) ? args[0].slice(DATA.length) : "";

  return args.length === 1 && folder ? { root: resolve(folder), isKept: true } : undefined;
}

async function tellWhenShared(link: string, isOver: () => boolean): Promise<void> {
  while (!isOver() && !existsSync(link)) {
    await Bun.sleep(LOOK_MS);
  }

  if (!isOver()) {
    console.log(`the fake Harness shares; pair with: bun tools/dev.ts pair ${link} --emulator`);
  }
}

function started({ exe, link, temp, hasWindow }: Run): Bun.Subprocess {
  const root = dirname(link);
  const home = join(root, "home");
  const project = join(root, "harness-demo");
  const kept = Object.entries(process.env).filter(([name]) => !OF_THE_USER.test(name));

  mkdirSync(home, { recursive: true });
  mkdirSync(project, { recursive: true });
  rmSync(link, { force: true });

  const args = ["--fake", "--folder", project, "--share", link];

  const options = {
    cwd: root,
    env: {
      ...Object.fromEntries(kept),
      HOME: home,
      TMPDIR: temp,
      HARNESS_DATA_DIR: join(root, "data"),
      HARNESS_SCENARIOS: join(root, "scenarios"),
      HARNESS_FAKE_SECOND: "none",
    },
  };

  if (hasWindow) {
    return Bun.spawn([exe, ...args], { ...options, stdio: ["ignore", "inherit", "inherit"] });
  }

  const app = Bun.spawn([exe, ...args, "--no-console", "--hidden"], {
    ...options,
    stdio: ["pipe", "pipe", "inherit"],
  });

  speakWith(app);

  return app;
}

async function untilStopped(app: Bun.Subprocess, link: string): Promise<boolean> {
  let isOver = false;
  let late: Timer | undefined;

  const stop = () => {
    app.kill("SIGTERM");
    late ??= setTimeout(() => app.kill("SIGKILL"), LONGEST_LEAVE_MS);
  };

  process.on("SIGINT", stop);
  process.on("SIGTERM", stop);
  void tellWhenShared(link, () => isOver);

  await app.exited;
  isOver = true;
  clearTimeout(late);
  process.off("SIGINT", stop);
  process.off("SIGTERM", stop);

  return late !== undefined || app.exitCode === 0;
}

export async function host(args: string[]): Promise<boolean | undefined> {
  const exe = launchExe(config);

  if (!existsSync(exe)) {
    throw new Error("Harness is not built; run `bun tools/dev.ts build` in apps/harness");
  }

  const hasWindow = args.includes(WINDOW);
  const place = placeOf(args.filter((arg) => arg !== WINDOW));

  if (!place) {
    return undefined;
  }

  const link = join(place.root, "link");
  const temp = mkdtempSync(SHORT_TMP);

  try {
    return await untilStopped(started({ exe, link, temp, hasWindow }), link);
  } finally {
    rmSync(temp, { recursive: true, force: true });
    rmSync(link, { force: true });

    if (!place.isKept) {
      rmSync(place.root, { recursive: true, force: true });
    }
  }
}
