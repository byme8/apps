import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";

import { submitted } from "./job";
import { ADB } from "./sdk";
import { chooseTarget } from "./target";

const LINK = /^harness:\/\/pair\?[A-Za-z0-9\-._~%&=:[\]]+$/;
const PORT = /[?&]at=[^&]*(?::|%3A)(\d{1,5})(?:&|$)/;
const MAC_OF_EMULATOR = "10.0.2.2";
const APP = "os.a.harness.debug";

function linkIn(file: string): string {
  const link = readFileSync(file, "utf8").trim();

  if (!LINK.test(link)) {
    throw new Error("the file holds no pairing link");
  }

  return link;
}

function forEmulator(link: string): string {
  const port = PORT.exec(link)?.[1];

  if (!port) {
    throw new Error("the link names no address with a port");
  }

  return link.replace("?", `?at=${MAC_OF_EMULATOR}:${port}&`);
}

export async function pair(args: string[]): Promise<boolean | undefined> {
  const [file, ...flags] = args;
  const isKnown = (flag: string) => ["--emulator", "--headless"].includes(flag);

  if (!file || file.startsWith("--") || !flags.every(isKnown)) {
    return undefined;
  }

  const path = resolve(file);

  if (!existsSync(path)) {
    throw new Error(`${path} is not there; \`host\` writes it`);
  }

  const target = await chooseTarget(flags.includes("--emulator"));
  const window = flags.includes("--headless") ? ["--headless"] : [];

  if (target.kind === "phone") {
    throw new Error("only the emulator takes a link from here; on a phone, paste it");
  }

  await submitted(target.name, window, ["bun", import.meta.path, path]);

  return true;
}

async function open(file: string): Promise<void> {
  const serial = process.env.MOBILE_DEVICE_SERIAL ?? "";
  const link = forEmulator(linkIn(file));

  const child = Bun.spawn([ADB, "-s", serial, "shell"], {
    stdio: ["pipe", "pipe", "inherit"],
  });

  child.stdin.write(`am start -W -a android.intent.action.VIEW -d '${link}' ${APP}\nexit $?\n`);
  child.stdin.end();

  const said = await new Response(child.stdout).text();

  if ((await child.exited) !== 0 || said.includes("Error:")) {
    throw new Error("the debug app did not take the link; is it installed?");
  }

  console.log("the link is in the app; press Pair there");
}

if (import.meta.main) {
  await open(process.argv[2] ?? "");
}
