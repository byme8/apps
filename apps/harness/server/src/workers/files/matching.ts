import { readFile, stat } from "node:fs/promises";
import { resolve } from "node:path";
import { types } from "node:util";

const MOST_BYTES = 5 * 1024 * 1024;
const LINE = 300;
const MOST_INDEXED = 20;
const SHARE_INDEXED = 4;

const mostOf = (lines: number) =>
  Math.max(1, Math.min(MOST_INDEXED, Math.floor(lines / SHARE_INDEXED)));

export type What = string | RegExp;
export type By = string | ((...found: string[]) => string);

export interface Found {
  matches: { file: string; line: number; text: string }[];
  files: string[];
  total: number;
  skipped: string[];
  cut: string[];
  forbidden?: number;
}

interface Searching {
  files: string[];
  indexed: Set<string>;
  cwd: string;
  limit: number;
}

interface Looked {
  file: string;
  lines: string[];
  most: number;
  limit: number;
}

type Tester = (line: string) => boolean;

function checked(what: unknown): What {
  if (types.isRegExp(what)) {
    return what;
  }

  if (typeof what !== "string" || !what) {
    throw new TypeError("what to look for is a text or a RegExp, and not empty.");
  }

  return what;
}

function tester(given: unknown): Tester {
  const what = checked(given);

  if (typeof what === "string") {
    if (what.includes("\n")) {
      throw new TypeError("find looks line by line, so the text cannot hold a line break.");
    }

    return (line) => line.includes(what);
  }

  const single = new RegExp(what.source, what.flags.replace(/[gy]/g, ""));

  return (line) => single.test(line);
}

async function searchable(path: string): Promise<string | undefined> {
  try {
    if ((await stat(path)).size > MOST_BYTES) {
      return undefined;
    }

    const text = await readFile(path, "utf8");

    return text.includes("\0") ? undefined : text;
  } catch {
    return undefined;
  }
}

function take(found: Found, { file, lines, most, limit }: Looked, matching: Tester): number {
  let here = 0;

  lines.forEach((line, index) => {
    if (!matching(line)) {
      return;
    }

    here++;

    if (here <= most && found.matches.length < limit) {
      found.matches.push({ file, line: index + 1, text: line.slice(0, LINE) });
    }
  });

  return here;
}

export async function search(
  what: unknown,
  { files, indexed, cwd, limit }: Searching,
): Promise<Found> {
  const matching = tester(what);
  const found: Found = { matches: [], files: [], total: 0, skipped: [], cut: [] };

  for (const file of files) {
    const text = await searchable(resolve(cwd, file));

    if (text === undefined) {
      found.skipped.push(file);
      continue;
    }

    const lines = text.replace(/\r?\n$/, "").split(/\r?\n/);
    const most = indexed.has(file) ? mostOf(lines.length) : Infinity;
    const here = take(found, { file, lines, most, limit }, matching);

    found.total += here;

    if (here > 0) {
      found.files.push(file);
    }

    if (here > most) {
      found.cut.push(file);
    }
  }

  return found;
}

export function changed(text: string, given: unknown, by: By): { text: string; count: number } {
  const what = checked(given);

  if (typeof by !== "string" && typeof by !== "function") {
    throw new TypeError("what to put in its place is a text or a function.");
  }

  if (typeof what === "string") {
    const parts = text.split(what);
    const put = typeof by === "string" ? () => by : () => String(by(what));

    return {
      text: parts.reduce((done, part) => done + put() + part),
      count: parts.length - 1,
    };
  }

  const every = new RegExp(what.source, what.flags.includes("g") ? what.flags : `${what.flags}g`);
  const count = [...text.matchAll(every)].length;

  return {
    text: typeof by === "string" ? text.replace(every, by) : text.replace(every, by),
    count,
  };
}
