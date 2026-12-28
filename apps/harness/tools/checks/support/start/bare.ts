import { chmodSync, cpSync, mkdirSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Page } from "../../../../web/node_modules/@playwright/test";
import { config } from "../../../cargo-args";
import { type App, openPage, type Room } from "../../app";
import { Driver, LOG } from "../driving";
import { inRoom } from "../threads";

export const PLAIN_PATH = "/usr/bin:/bin";
export const NO_SHELL = "/usr/bin/false";
export const OWN = join(".apps", "harness-web");

export type Bare = {
  args?: string[];
  env?: Record<string, string>;
  hasOwnCopy?: boolean;
};

type Play = (page: Page, app: App) => Promise<string[]>;

export function binOf({ root }: Room): string {
  return join(root, "bin");
}

export function copyOf({ root }: Room): string {
  return join(root, "aharness-web");
}

export function putBun(room: Room): void {
  const bin = binOf(room);

  mkdirSync(bin, { recursive: true });
  rmSync(join(bin, "bun"), { force: true });
  symlinkSync(process.execPath, join(bin, "bun"));
}

export function putStub(room: Room, name: string, script: string): void {
  const bin = binOf(room);
  const file = join(bin, name);

  mkdirSync(bin, { recursive: true });
  rmSync(file, { force: true });
  writeFileSync(file, `#!${process.execPath}\n${script}\n`);
  chmodSync(file, 0o755);
}

function spawnBare({ args = ["--fake"], env = {}, hasOwnCopy = false }: Bare, room: Room) {
  if (hasOwnCopy) {
    cpSync(config.exe, copyOf(room));
  }

  const exe = hasOwnCopy ? copyOf(room) : config.exe;

  return Bun.spawn([exe, ...args, "--browser", "--folder", room.folder], {
    stdin: "pipe",
    stdout: "pipe",
    stderr: Bun.file(join(room.root, LOG)),
    env: { HOME: room.home, SHELL: NO_SHELL, PATH: `${binOf(room)}:${PLAIN_PATH}`, ...env },
  });
}

async function startBare(bare: Bare, room: Room): Promise<App> {
  const driver = new Driver(spawnBare(bare, room), room, () => undefined);
  const { pid, ended, heard, hear, tell, kill, stop } = driver;
  const address = await driver.address();

  return { address, pid, room, ended, heard, hear, tell, kill, stop };
}

export function inBare(browser: Browser, bare: (room: Room) => Bare, play: Play) {
  return inRoom(async (room) => {
    const app = await startBare(bare(room), room);

    try {
      const { page, faults, close } = await openPage(browser, app);

      try {
        return [...(await play(page, app)), ...faults];
      } finally {
        await close();
      }
    } finally {
      await app.stop();
    }
  });
}
