import { setTimeout as sleep } from "node:timers/promises";

import { RequestError } from "../../../protocol";
import type { Compared } from "../../compare";
import type { Link } from "../link/link";
import { type OpenedThread, threadOpened } from "../link/types";

export type Begun = { opened: OpenedThread; found?: Compared };

const HELD = /already has an active writer/;
const UNFINISHED = /identifies an in-progress turn/;
const FREE_WAIT_MS = 3000;
const LOOK_AGAIN_MS = 250;

const OPEN_ELSEWHERE =
  "The conversation is open in another Codex program. Close it there, then press Retry.";

export class OpenElsewhere extends RequestError {
  constructor() {
    super("agent", OPEN_ELSEWHERE);
  }
}

function says(error: unknown, words: RegExp): boolean {
  return error instanceof RequestError && words.test(error.message);
}

export async function resumeWhenFree(link: Link, params: object): Promise<OpenedThread> {
  const end = Date.now() + FREE_WAIT_MS;

  for (;;) {
    try {
      return await link.request("thread/resume", params, threadOpened);
    } catch (error) {
      if (!says(error, HELD)) {
        throw error;
      }
    }

    if (Date.now() >= end) {
      throw new OpenElsewhere();
    }

    await sleep(LOOK_AGAIN_MS);
  }
}

export async function forkAtFinished(
  link: Link,
  params: object,
  cuts: Compared[],
): Promise<Begun | undefined> {
  for (const found of cuts) {
    try {
      const asked = { ...params, lastTurnId: found.mark };

      return { found, opened: await link.request("thread/fork", asked, threadOpened) };
    } catch (error) {
      if (!says(error, UNFINISHED)) {
        throw error;
      }
    }
  }

  return undefined;
}
