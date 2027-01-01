import type { Aim } from "../files/indexed";
import type { Word } from "./text/words";

export interface Naming {
  aim: Aim;
  program: string;
  named: Word[];
  from: Word[];
  into?: Word[];
  to?: Word;
  isInGit?: boolean;
  isPathspec?: boolean;
  mayBeRevision?: boolean;
  unknown?: string;
  isLater?: boolean;
  isDeep?: boolean;
  skipsHidden?: boolean;
  onlyForbidden?: boolean;
}

export type Told = Pick<Naming, "aim" | "named"> & Partial<Naming>;

export const listOf = (names: string) => new Set(names.split(" "));

const HERE: Word = { text: ".", computed: false };

const ARCHIVE = /^(?:-[a-zA-Z]*a[a-zA-Z]*|--archive)$/;

export const PATTERN = /^(?:-[a-zA-Z]*[ef]|--(?:regexp|file|expression)(?:=.*)?)$/;
export const RECURSIVE = /^(?:-[a-zA-Z]*[rR][a-zA-Z]*|--(?:dereference-)?recursive)$/;

export const has = (args: Word[], flag: RegExp) => args.some(({ text }) => flag.test(text));

export function operands(args: Word[], valued?: RegExp): Word[] {
  const found: Word[] = [];

  for (let i = 0; i < args.length; i++) {
    const { text } = args[i]!;

    if (text === "--") {
      return [...found, ...args.slice(i + 1)];
    }

    if (valued?.test(text)) {
      i++;
    } else if (!text.startsWith("-") || text === "-") {
      found.push(args[i]!);
    }
  }

  return found;
}

export function copiedBlocks(args: Word[]): Told[] {
  const given = (key: string) =>
    args
      .filter(({ text }) => text.startsWith(key))
      .map((word) => {
        return { ...word, text: word.text.slice(key.length) };
      });

  return [
    { aim: "print", named: given("if=") },
    { aim: "change", named: given("of=") },
  ];
}

export function copied(name: string, args: Word[]): Told[] {
  const at = args.findIndex(({ text }) => /^(?:-t|--target-directory(?:=.*)?)$/.test(text));
  const joined = args[at]?.text.split("=")[1];
  const own = joined === undefined ? args[at + 1] : { text: joined, computed: args[at]!.computed };
  const rest = args.filter((_, i) => at < 0 || i < at || i > at + (joined === undefined ? 1 : 0));
  const given = operands(rest);
  const target = at < 0 ? given.pop() : own;

  if (target && !given.length && name === "ln") {
    return copied(name, [target, HERE]);
  }

  if (!target || !given.length) {
    return [];
  }

  const isMoved = name.endsWith("mv");
  const isDeep = isMoved || name === "ditto" || has(args, RECURSIVE) || has(args, ARCHIVE);

  return [
    ...(isMoved ? [{ aim: "remove" as const, named: given, to: target, isDeep }] : []),
    { aim: "print", named: given, isDeep, onlyForbidden: true },
    { aim: "change", named: [target], into: given, isDeep },
  ];
}
