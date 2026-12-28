import { mkdirSync, renameSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { BrowserContext } from "../../../../web/node_modules/@playwright/test";

type About = { status: number; headers: Record<string, string> };
type Kept = About & { body: Buffer };

const COPIES = join(tmpdir(), "harness-web-fetched");
const TRIES = 8;
const FIRST_WAIT_MS = 250;
const LONGEST_ANSWER_MS = 10_000;
const kept = new Map<string, Promise<Kept>>();

function copyOf(address: string): string {
  return join(COPIES, new Bun.CryptoHasher("sha256").update(address).digest("hex"));
}

async function write(file: string, content: string | Buffer): Promise<void> {
  const unfinished = `${file}.${process.pid}`;

  await Bun.write(unfinished, content);
  renameSync(unfinished, file);
}

async function keepCopy(address: string, { body, ...about }: Kept): Promise<void> {
  const copy = copyOf(address);

  mkdirSync(COPIES, { recursive: true });
  await write(`${copy}.body`, body);
  await write(`${copy}.json`, JSON.stringify(about));
}

export function forgetCopy(address: string): void {
  for (const ending of ["body", "json"]) {
    rmSync(`${copyOf(address)}.${ending}`, { force: true });
  }
}

async function readCopy(address: string): Promise<Kept | undefined> {
  const copy = copyOf(address);
  const about = Bun.file(`${copy}.json`);

  if (!(await about.exists())) {
    return undefined;
  }

  const body = Buffer.from(await Bun.file(`${copy}.body`).arrayBuffer());

  return { ...((await about.json()) as About), body };
}

async function asked(address: string): Promise<Kept> {
  const answer = await fetch(address, { signal: AbortSignal.timeout(LONGEST_ANSWER_MS) });
  const headers = Object.fromEntries(answer.headers);

  delete headers["content-encoding"];
  delete headers["content-length"];

  return { status: answer.status, headers, body: Buffer.from(await answer.arrayBuffer()) };
}

export async function fetched(address: string): Promise<Kept> {
  const copy = await readCopy(address);
  let wait = FIRST_WAIT_MS;

  for (let left = copy ? 1 : TRIES; ; left -= 1) {
    const answer = await asked(address).catch((error: unknown) => {
      if (left === 1 && !copy) {
        throw error;
      }

      return undefined;
    });

    if (answer && answer.status >= 200 && answer.status < 300) {
      await keepCopy(address, answer);

      return answer;
    }

    if (left === 1) {
      const last = copy ?? answer;

      if (last) {
        return last;
      }
    }

    await Bun.sleep(wait);
    wait *= 2;
  }
}

export async function askOnce(context: BrowserContext): Promise<void> {
  await context.route(/^https:/, async (route) => {
    const address = route.request().url();
    const answer = kept.get(address) ?? fetched(address);

    kept.set(address, answer);

    try {
      await route.fulfill(await answer);
    } catch {
      kept.delete(address);
      await route.abort();
    }
  });
}
