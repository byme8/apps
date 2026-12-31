import { existsSync, readFileSync, readdirSync } from "node:fs";
import { stripVTControlCharacters } from "node:util";

import { type Cut, cutOf, logOf } from "./writing";

const MOST = 4000;
const HEAD_ROOM = 600;
const BEFORE_MATCH = 1000;
const LOG = /^(\d+)\.log$/;
const COLOURS = "(?:\\x1b\\[[0-9;]*m)*";

export interface Asked {
  from?: number | undefined;
  around?: string | undefined;
}

export interface Told {
  text: string;
  failed: boolean;
}

interface Match {
  at: number;
  end: number;
}

interface Wanted {
  name: string;
  index: number;
  found?: Match;
}

interface Search {
  name: string;
  around: string;
  place: number;
  index: number;
  lost: string;
}

const refused = (text: string): Told => ({ text, failed: true });
const told = (text: string): Told => ({ text, failed: false });

function cutIn(folder: string, command: number, length: number): Cut {
  try {
    const { start, left } = JSON.parse(readFileSync(cutOf(folder, command), "utf8")) as Cut;
    const fits = [start, left].every((value) => Number.isSafeInteger(value) && value >= 0);

    if (fits && start <= length) {
      return { start, left };
    }
  } catch {}

  return { start: length, left: 0 };
}

class Output {
  readonly total: number;

  constructor(
    readonly text: string,
    readonly cut: Cut,
  ) {
    this.total = text.length + cut.left;
  }

  placeOf(index: number): number {
    return index < this.cut.start ? index : index + this.cut.left;
  }

  indexOf(place: number): number {
    const { start, left } = this.cut;

    return place < start ? place : Math.max(place - left, start);
  }

  matches(words: string): Match[] {
    const letters = [...words].map((letter) => letter.replace(/[$()*+.?[\\\]^{|}]/, "\\$&"));
    const found = this.text.matchAll(new RegExp(letters.join(COLOURS), "giu"));

    return [...found].map((match) => ({ at: match.index, end: match.index + match[0].length }));
  }
}

function whole(text: string, from: number, to: number): string {
  const isLow = (at: number) => (text.charCodeAt(at) & 0xfc00) === 0xdc00;
  const begin = from > 0 && isLow(from) ? from + 1 : from;

  return text.slice(begin, to < text.length && isLow(to) ? to - 1 : to);
}

function beginOf(text: string, first: number, found: Match): number {
  const earliest = Math.max(first, found.at - BEFORE_MATCH);

  if (earliest === first) {
    return first;
  }

  const line = text.lastIndexOf("\n", found.at - 1) + 1;
  const near = text.indexOf("\n", earliest) + 1;

  return near > 0 && near <= line ? near : earliest;
}

function part(output: Output, { name, index, found }: Wanted) {
  const { text, cut, total } = output;
  const isBefore = cut.left > 0 && index < cut.start;
  const [first, last] = isBefore ? [0, cut.start] : [cut.left > 0 ? cut.start : 0, text.length];
  const begin = found ? beginOf(text, first, found) : index;
  let end = Math.min(begin + MOST - HEAD_ROOM, last);

  if (end < last) {
    const line = text.lastIndexOf("\n", end - 1) + 1;

    end = line > Math.max(found?.end ?? 0, begin + (MOST - HEAD_ROOM) / 2) ? line : end;
  }

  const until = isBefore && end === last ? cut.start : output.placeOf(end - 1) + 1;
  const place = `characters ${output.placeOf(begin)} to ${until} of ${total}`;
  const next = isBefore && end === last ? cut.start + cut.left : until;
  const gap = next === until ? "" : `; the ${cut.left} characters after them were not kept`;
  const more = next < total ? `; go on with from: ${next}` : "";

  return { end, head: `${name}: ${place}${gap}${more}`, body: whole(text, begin, end) };
}

function partAround(output: Output, { name, around, place, index, lost }: Search): Told {
  const { cut } = output;
  const matches = output.matches(around);
  const found = matches.find(({ at }) => at >= index);

  if (!found) {
    const where = place > 0 ? ` from ${place} on` : "";
    const kept = cut.left > 0 ? `; ${cut.left} characters from ${cut.start} on were not kept` : "";

    return told(`The words do not occur in ${name}${where}${kept}.`);
  }

  const { end, head, body } = part(output, { name, index: found.at, found });
  const next = matches.find(({ at }) => at >= end);
  const after = next ? `, the next after this part at ${output.placeOf(next.at)}` : "";
  const total = `${matches.length} ${matches.length === 1 ? "match" : "matches"}`;
  const about = `${total}, this one at ${output.placeOf(found.at)}${after}`;

  return told(`${head}\n${about}${lost}\n${stripVTControlCharacters(body)}`);
}

function missing(folder: string, command: number): Told | undefined {
  if (!existsSync(folder)) {
    return refused(
      "The script and the output of this run are deleted: they are kept for 14 days after its end.",
    );
  }

  if (!existsSync(logOf(folder, command))) {
    const commands = readdirSync(folder).filter((name) => LOG.test(name)).length;

    return refused(`This run has no command ${command}. It started ${commands || "none"}.`);
  }

  return undefined;
}

export function outputPart(folder: string, command: number, asked: Asked): Told {
  const nothing = missing(folder, command);

  if (nothing) {
    return nothing;
  }

  const text = readFileSync(logOf(folder, command), "utf8");
  const output = new Output(text, cutIn(folder, command, text.length));
  const { total, cut } = output;
  const name = `command ${command}`;

  if (total === 0) {
    return told(`${name} printed nothing`);
  }

  const { from = 0, around } = asked;
  const place = from < 0 ? Math.max(total + from, 0) : from;

  if (place >= total) {
    return refused(`The output of ${name} has ${total} characters, counted from 0.`);
  }

  const index = output.indexOf(place);
  const isLost = place >= cut.start && place < cut.start + cut.left;
  const lost = isLost ? `\n${place} is in the part that was not kept` : "";

  if (around !== undefined) {
    return partAround(output, { name, around, place, index, lost });
  }

  const { head, body } = part(output, { name, index });

  return told(`${head}${lost}\n${stripVTControlCharacters(body)}`);
}
