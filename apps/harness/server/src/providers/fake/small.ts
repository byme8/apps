import { appendFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

import { isObject } from "../../calls";
import { RequestError } from "../../protocol";
import type { Question, Small } from "../provider";
import { smallRoom, smallWay } from "./environment";
import { isSorting, sortedFrom, wayOf } from "./sorting";
import { type Entry, type Known, topicsOf } from "./topics";

const SLOW_MS = 3_000;
const LOG = "small.log";

const MATERIAL = /<conversation>\n?([\s\S]*)<\/conversation>/;
const SO_FAR = /<topics_so_far>([\s\S]*?)<\/topics_so_far>/;
const HEADER = /^\[(\d+)\] (Tool: .*|[^\n]{1,80}:)$/;
const BETWEEN = /\n\n(?=\[\d+\] )/;

function entriesIn(text: string): Entry[] {
  const material = MATERIAL.exec(text)?.[1]?.trim() ?? "";

  return material.split(BETWEEN).flatMap((block) => {
    const [first = "", ...rest] = block.split("\n");
    const [, position, who] = HEADER.exec(first) ?? [];

    if (position === undefined || who === undefined) {
      return [];
    }

    const isUser = who === "User:" || who.startsWith("User (");

    return [{ position: Number(position), isUser, said: rest.join("\n") }];
  });
}

function knownIn(text: string): Known[] {
  const written = SO_FAR.exec(text)?.[1];

  if (written === undefined) {
    return [];
  }

  const value: unknown = JSON.parse(written);
  const topics = isObject(value) ? value.topics : value;

  return Array.isArray(topics) ? (topics.filter(isObject) as Known[]) : [];
}

function note(folder: string, entries: Entry[], purpose: string): void {
  const first = entries.at(0)?.position;
  const last = entries.at(-1)?.position;

  mkdirSync(folder, { recursive: true });
  appendFileSync(join(folder, LOG), `${purpose}positions ${first} to ${last}\n`);
}

function waitForStop(signal: AbortSignal): Promise<never> {
  return new Promise((_, reject) => {
    signal.addEventListener("abort", () => reject(signal.reason), { once: true });
  });
}

async function answer(folder: string, { text, form, signal }: Question): Promise<unknown> {
  signal.throwIfAborted();

  const entries = entriesIn(text);

  const isForSorting = isSorting(form);

  note(folder, entries, isForSorting ? "sorting " : "");

  switch ((isForSorting ? wayOf(entries) : undefined) ?? smallWay()) {
    case "never":
      return waitForStop(signal);
    case "fail":
      throw new RequestError("agent", "The fake small model failed, as it was asked to.");
    case "refuse":
      throw new RequestError("refused", "The fake small model refused, as it was asked to.");
    case "limit":
      throw new RequestError("limit", "The fake usage limit is reached.");
    case "wrong":
      return { segments: [{ from: 0, topic: 1 }], topics: [] };
    case "slow":
      await sleep(SLOW_MS, undefined, { signal });
  }

  return isForSorting ? sortedFrom(entries) : topicsOf(entries, knownIn(text));
}

export function fakeSmall(folder: string): Small {
  return { room: smallRoom(), answer: (question) => answer(folder, question) };
}
