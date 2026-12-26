import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Update } from "../../server/src/protocol";
import { Options } from "../../server/src/providers/fake/options/options";
import { FIRST, SECOND } from "../../server/src/providers/fake/persona";
import { Commands } from "../../server/src/providers/fake/talk/commands";

const HARNESS = "fake";
const NEXT_ID = 10;

export type Sender = { thread: number; title: string };
export type Said = { said: string; images?: string[]; from?: Sender };
export type Got = "whole" | "text" | "mention" | "counted";
export type Part = { title: string; ranges: [number, number][]; got: Got; text?: string };
export type Remark = { context: string; parts?: Part[] } | { notes: string } | { break: string };

export type SeedGroup = {
  id: number;
  name: string;
  collapsed?: boolean;
  notes?: string;
  revision?: number;
  by?: Sender;
};

export type Talk = (Said | Remark | Update)[];

export type SeedThread = {
  id: number;
  folder: string;
  used: number;
  harness?: string | undefined;
  title?: string | undefined;
  has_given_title?: boolean | undefined;
  session?: string | undefined;
  isForgotten?: boolean | undefined;
  talk?: Talk | undefined;
  started?: boolean | undefined;
  settled?: boolean | undefined;
  unseen?: boolean | undefined;
  group?: number | undefined;
  parent?: number | undefined;
  creator?: Sender | undefined;
  halted?: boolean | undefined;
  folded?: boolean | undefined;
  aside?: boolean | undefined;
  notes_seen?: [group: number, revision: number] | undefined;
  picks?: Record<string, Record<string, string | boolean>> | undefined;
  unsent?: { text?: string; images?: string[]; queue?: object[] } | undefined;
};

export type Seed = {
  threads?: SeedThread[];
  groups?: SeedGroup[];
  open?: number | undefined;
  sidebarWidth?: number;
  sendMode?: Record<string, "steer" | "queue">;
  defaultModes?: Record<string, string>;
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

  const offers = [FIRST, SECOND].flatMap((persona) => {
    const harness = persona.definition.id;
    const options = new Options(persona).list();
    const commands = new Commands(persona).list();

    return [...folders].map((folder) => ({ harness, folder, options, commands }));
  });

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
