import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Update } from "../../server/src/protocol";
import { Options } from "../../server/src/providers/fake/options/options";
import { Commands } from "../../server/src/providers/fake/talk/commands";

const HARNESS = "fake";
const NEXT_ID = 10;

export type Said = { said: string; images?: string[] };
export type Talk = (Said | Update)[];

export type SeedThread = {
  id: number;
  folder: string;
  used: number;
  harness?: string | undefined;
  title?: string | undefined;
  session?: string | undefined;
  isForgotten?: boolean | undefined;
  talk?: Talk | undefined;
  started?: boolean | undefined;
  settled?: boolean | undefined;
  unseen?: boolean | undefined;
  group?: number | undefined;
  unsent?: { text?: string; images?: string[]; queue?: object[] } | undefined;
};

export type Seed = {
  threads?: SeedThread[];
  groups?: { id: number; name: string; collapsed?: boolean }[];
  tabs?: { thread: number; preview?: boolean; pinned?: boolean }[];
  activeTab?: number | undefined;
  sendMode?: Record<string, "steer" | "queue">;
  offeredIn?: string[];
};

type Line = { uuid: string; said?: string };

function markOf(session: string): string {
  return `${session}-mark`;
}

function entriesOf(session: string, talk: Talk): object[] {
  return talk.map((part, at) => ("said" in part ? { ...part, uuid: `${session}-${at}` } : part));
}

function agentCopyOf(session: string, talk: Talk): Line[] {
  const said = talk.flatMap((part, at) =>
    "said" in part ? [{ uuid: `${session}-${at}`, said: part.said }] : [],
  );

  return [...said, { uuid: markOf(session) }];
}

function threadOf(thread: SeedThread): object {
  const { talk = [], session, isForgotten: _, ...kept } = thread;

  return {
    harness: HARNESS,
    ...kept,
    ...(session ? { session: { id: session, mark: markOf(session) } } : {}),
    entries: entriesOf(session ?? `thread-${thread.id}`, talk),
  };
}

function writeAgentCopies(data: string, threads: SeedThread[]): void {
  const sessions = join(data, "sessions");

  mkdirSync(sessions, { recursive: true });

  for (const { session, isForgotten, talk = [] } of threads) {
    if (session && !isForgotten) {
      const lines = agentCopyOf(session, talk).map((line) => `${JSON.stringify(line)}\n`);

      writeFileSync(join(sessions, `${session}.jsonl`), lines.join(""));
    }
  }
}

export function writeSeed(data: string, seed: Seed): void {
  const { threads = [], offeredIn = [], ...rest } = seed;
  const folders = new Set([...threads.map(({ folder }) => folder), ...offeredIn]);
  const options = new Options().list();
  const commands = new Commands().list();

  const offers = [...folders].map((folder) => ({ harness: HARNESS, folder, options, commands }));

  const file = {
    next: NEXT_ID,
    lastHarness: HARNESS,
    ...rest,
    threads: threads.map(threadOf),
    offers,
  };

  writeAgentCopies(data, threads);
  writeFileSync(join(data, "seed.json"), JSON.stringify(file));
}
