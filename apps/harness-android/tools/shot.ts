import { mkdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

import { build } from "./build";
import { emulatorName, installApp, startDemo, submitted } from "./job";
import { ADB, APP_ROOT } from "./sdk";

const MOVING = "stream";
const SETTLE_MS = 1800;
const APPEARANCES = ["light", "dark"];
const OPTION = /^--(out|font)=(.+)$/;
const FONT = /^[12](\.\d+)?$/;

export const SCREENS = [
  "threads",
  "needsMe",
  "empty",
  "offline",
  "loading",
  "unloaded",
  "pairing",
  "waiting",
  "failed",
  "conversation",
  "opening",
  "earlier",
  "queued",
  "refused",
  "held",
  "late",
  "unsure",
  "trouble",
  "request",
  MOVING,
];

type Order = { apk: string; id: string; out: string; end: string; names: string[] };
type Wish = { names: string[]; out: string; font?: string; isHeadless: boolean };

function wishOf(args: string[]): Wish | undefined {
  const names = args.filter((arg) => !arg.startsWith("--"));
  const options = args.filter((arg) => arg.startsWith("--") && arg !== "--headless");
  const pairs = options.map((option) => OPTION.exec(option));
  const found = (name: string) => pairs.find((pair) => pair?.[1] === name)?.[2];
  const font = found("font");

  if (pairs.includes(null) || names.some((name) => !SCREENS.includes(name))) {
    return undefined;
  }

  if (font && !FONT.test(font)) {
    return undefined;
  }

  return {
    names: names.length > 0 ? names : SCREENS.filter((name) => name !== MOVING),
    out: resolve(found("out") ?? join(APP_ROOT, "docs", "img")),
    font,
    isHeadless: args.includes("--headless"),
  };
}

export async function shot(args: string[], id: string): Promise<boolean | undefined> {
  const wish = wishOf(args);

  if (!wish) {
    return undefined;
  }

  const apk = join(tmpdir(), `harness-android-${process.pid}.apk`);

  try {
    if (!(await build({ type: "debug", copyTo: apk }))) {
      return false;
    }

    const name = await emulatorName();
    const size = wish.font ? `-font${Number(wish.font) * 100}` : "";
    const window = wish.isHeadless ? ["--headless"] : [];

    mkdirSync(wish.out, { recursive: true });

    for (const look of APPEARANCES) {
      const order: Order = { apk, id, out: wish.out, end: `${size}-${look}`, names: wish.names };
      const settings = [`appearance=${look}`, `system.font_scale=${wish.font ?? "1.0"}`];
      const options = ["--settings", settings.join(","), ...window];

      await submitted(name, options, ["bun", import.meta.path, JSON.stringify(order)]);
    }

    return true;
  } finally {
    rmSync(apk, { force: true });
  }
}

export async function capture(path: string): Promise<void> {
  const serial = process.env.MOBILE_DEVICE_SERIAL ?? "";

  const child = Bun.spawn([ADB, "-s", serial, "exec-out", "screencap", "-p"], {
    stdio: ["ignore", Bun.file(path), "inherit"],
  });

  if ((await child.exited) !== 0) {
    throw new Error("the emulator gave no picture");
  }

  console.log(path);
}

async function takeAll({ apk, id, out, end, names }: Order): Promise<void> {
  await installApp(process.env.MOBILE_DEVICE ?? "", apk);

  for (const screen of names) {
    await startDemo({ apk, id, screen });
    await Bun.sleep(SETTLE_MS);
    await capture(join(out, `${screen}${end}.png`));
  }
}

if (import.meta.main) {
  await takeAll(JSON.parse(process.argv[2] ?? "{}") as Order);
}
