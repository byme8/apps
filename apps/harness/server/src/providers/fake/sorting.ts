import { isObject } from "../../calls";
import type { SmallWay } from "./environment";
import type { Entry } from "./topics";

type Sorted = {
  saysNext: boolean;
  place: "parked" | "decide" | "ready" | "check";
  line: string;
  progress: string;
  isRisky: boolean;
};

const WAYS: [RegExp, SmallWay][] = [
  [/the small model fails/i, "fail"],
  [/the small model reports a limit/i, "limit"],
  [/the small model never answers/i, "never"],
  [/the small model takes three seconds/i, "slow"],
  [/the small model answers in a wrong form/i, "wrong"],
];

const PLACES: [RegExp, Sorted["place"]][] = [
  [/\bpaused\b|stopped here, as you asked|wait until/i, "parked"],
  [/which (one|of)|do you prefer|\bor for each\b/i, "decide"],
  [/shall i|next step|next i /i, "ready"],
  [/all is done|is finished|is complete/i, "check"],
];

const RISKY = /\b(push|commit|deploy|release|delete|send)/i;
const PROGRESS = /\b(stage|step) \d+ of \d+( is done)?/i;
const SENTENCE = /[^.!?\n]+[.!?]?/g;

const UNCLEAR: Sorted = {
  saysNext: false,
  place: "check",
  line: "",
  progress: "",
  isRisky: false,
};

function sortedBy(said: string): Sorted | undefined {
  const [words, place] = PLACES.find(([pattern]) => pattern.test(said)) ?? [];

  if (!words || !place) {
    return undefined;
  }

  const sentences = said.match(SENTENCE) ?? [];
  const line = sentences.find((sentence) => words.test(sentence)) ?? said;

  return {
    saysNext: true,
    place,
    line: line.trim(),
    progress: PROGRESS.exec(said)?.[0] ?? "",
    isRisky: place === "ready" && RISKY.test(line),
  };
}

export function isSorting(form: unknown): boolean {
  return isObject(form) && isObject(form.properties) && "place" in form.properties;
}

export function wayOf(entries: Entry[]): SmallWay | undefined {
  const last = entries.at(-1)?.said ?? "";

  return WAYS.find(([words]) => words.test(last))?.[1];
}

export function sortedFrom(entries: Entry[]): Sorted {
  const newest = entries.filter(({ isUser }) => !isUser).reverse();

  for (const { said } of newest) {
    const sorted = sortedBy(said);

    if (sorted) {
      return sorted;
    }
  }

  return UNCLEAR;
}
