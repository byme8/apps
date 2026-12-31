import { lstat, readdir, rm } from "node:fs/promises";
import { join } from "node:path";

import { logError } from "../log";
import { isRunning } from "./run";
import { FILE } from "./script";

const DAY_MS = 24 * 60 * 60 * 1000;
const KEPT_MS = 14 * DAY_MS;

export const RUN_ID = /^[\w-]{1,200}$/;

async function endOf(folder: string): Promise<number | undefined> {
  const script = await lstat(join(folder, FILE)).catch(() => undefined);

  if (!script?.isFile()) {
    return undefined;
  }

  const paths = (await readdir(folder)).map((name) => join(folder, name));
  const found = await Promise.all([folder, ...paths].map((path) => lstat(path)));

  return Math.max(...found.map(({ mtimeMs }) => mtimeMs));
}

async function remove(folder: string): Promise<void> {
  const names = (await readdir(folder)).filter((name) => name !== FILE);

  await Promise.all(names.map((name) => rm(join(folder, name), { recursive: true, force: true })));
  await rm(folder, { recursive: true, force: true });
}

async function removeOld(runs: string): Promise<void> {
  const root = await lstat(runs).catch(() => undefined);

  if (!root?.isDirectory()) {
    return;
  }

  for (const entry of await readdir(runs, { withFileTypes: true })) {
    const folder = join(runs, entry.name);

    if (!entry.isDirectory() || !RUN_ID.test(entry.name) || isRunning(folder)) {
      continue;
    }

    try {
      const ended = await endOf(folder);

      if (ended !== undefined && Date.now() - ended > KEPT_MS) {
        await remove(folder);
      }
    } catch (error) {
      logError("an old run", error);
    }
  }
}

export function keepRuns(runs: string): Promise<void> {
  const once = () => removeOld(runs).catch((error: unknown) => logError("the old runs", error));

  setInterval(() => void once(), DAY_MS).unref();

  return once();
}
