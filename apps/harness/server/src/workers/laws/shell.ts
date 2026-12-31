import { basename } from "node:path";

import { piecesIn } from "./text/pieces";
import { type Word, words } from "./text/words";
import { RUNNERS, WRAPPERS } from "./wrappers";

export { refuse, Refused } from "./text/refused";

const KEYWORDS = new Set(
  "then do else elif if while until { ! command builtin exec nohup time coproc".split(" "),
);

const ASSIGNMENT = /^[A-Za-z_]\w*(?:\[[^\]]*\])?\+?=/;
const EXECUTES = /^(?:-(?:exec|ok)(?:dir)?|-[xX]|--exec\S*)$/;
const SPLITS = /^(?:-[a-zA-Z]*S|--split-string=?)([\s\S]*)$/;
const RUNNER = "a runner";
const PLACEHOLDER = /^(?:-[0-9a-zA-Z]*?[IJ]|(-i|--replace)=?)([\s\S]*)$/;
const LATER = new Set(["xargs", "parallel"]);

export const SHELLS = new Set(["bash", "sh", "zsh", "dash", "ksh"]);

export type Plain = { name: string; args: Word[] };
type Fate = { isLater: boolean; placeholder?: string };
export type Called = Plain & Fate & { program: Word; text: string };
export type Command = Called & { bare: boolean };

export const literal = (text: string): Word => ({ text, computed: false });
export const textOf = (all: Word[]) => all.map(({ text }) => text).join(" ");

function called(all: Word[], { isLater, placeholder }: Fate): Called | undefined {
  const [found, ...args] = all;

  if (!found) {
    return undefined;
  }

  const name = basename(found.text)
    .toLowerCase()
    .replace(/\.exe$/, "");

  const isTest = /^\[\[?$/.test(found.text);
  const program = isTest ? literal(found.text) : found;
  const fate = { isLater, ...(placeholder === undefined ? {} : { placeholder }) };

  return { name, args, program, text: textOf(all), ...fate };
}

function behindRunner(all: Word[], start: number): { at: number; valued: string[] } | undefined {
  const runner = RUNNERS.get(basename(all[start]!.text));

  if (!runner) {
    return undefined;
  }

  const { subs, valued } = runner;
  let at = start + 1;

  while (subs.length && all[at]?.text.startsWith("-")) {
    at += valued.includes(all[at]!.text) ? 2 : 1;
  }

  if (!subs.length) {
    return { at, valued };
  }

  return subs.includes(all[at]?.text ?? "") ? { at: at + 1, valued } : undefined;
}

interface Behind extends Fate {
  at: number;
  program: string;
  valued: string[];
}

function pastOption(all: Word[], behind: Behind): Behind {
  const { at, program, valued } = behind;
  const { text } = all[at]!;
  const [, isShort, joined] = (program === "xargs" && PLACEHOLDER.exec(text)) || [];

  if (joined === undefined) {
    return { ...behind, at: at + (valued.includes(text) ? 2 : 1) };
  }

  const isNext = !joined && !isShort;
  const placeholder = joined || (isNext ? (all[at + 1]?.text ?? "") : "{}");

  return { ...behind, at: at + (isNext ? 2 : 1), placeholder };
}

function past(all: Word[], behind: Behind): Behind | undefined {
  const { at, program } = behind;
  const { text } = all[at]!;
  const name = basename(text);
  const runner = behindRunner(all, at);

  if (ASSIGNMENT.test(text)) {
    return { ...behind, at: at + 1 };
  }

  if (runner) {
    return { ...behind, ...runner, program: RUNNER };
  }

  if (WRAPPERS.has(name)) {
    const isLater = behind.isLater || LATER.has(name);
    const held = name === "parallel" ? { placeholder: "{}" } : {};

    return { ...behind, ...held, at: at + 1, program: name, valued: WRAPPERS.get(name)!, isLater };
  }

  if (KEYWORDS.has(text) || text === "function") {
    return { ...behind, at: at + (text === "function" ? 2 : 1), valued: [] };
  }

  const isOption = at > 0 && text.startsWith("-") && !(text === "-" && program === RUNNER);

  return isOption ? pastOption(all, behind) : undefined;
}

function behindAll(all: Word[], behind: Behind): Called | undefined {
  if (behind.at >= all.length && behind.isLater && behind.program !== "xargs") {
    return called([{ text: textOf(all), computed: true, endsComputed: true }], behind);
  }

  return called(all.slice(behind.at), behind);
}

export function commandFrom(all: Word[]): Called | undefined {
  let behind: Behind = { at: 0, program: "", valued: [], isLater: false };

  while (behind.at < all.length) {
    const { at, program, isLater } = behind;
    const { text } = all[at]!;
    const next = all[at + 1];
    const split = program === "env" ? SPLITS.exec(text)?.[1] : undefined;

    if (basename(text) === "command" && /^-[vV]$/.test(next?.text ?? "")) {
      return undefined;
    }

    if (split !== undefined) {
      const inner = commandFrom([
        ...words(split || (next?.text ?? "")),
        ...all.slice(at + (split ? 1 : 2)),
      ]);

      return inner && { ...inner, isLater: inner.isLater || isLater };
    }

    if (program === RUNNER && /^(?:-c|--call)$/.test(text) && next) {
      return called([literal("sh"), literal("-c"), next], behind);
    }

    const further = past(all, behind);

    if (!further) {
      break;
    }

    behind = further;
  }

  return behindAll(all, behind);
}

function givenScript(args: Word[]): string | undefined {
  let isGiven = false;

  for (let i = 0; i < args.length; i++) {
    const { text } = args[i]!;

    if (!/^[-+]/.test(text)) {
      return isGiven ? text : undefined;
    }

    isGiven ||= /^-\w*c\w*$/.test(text);
    i += /^(?:[-+]\w*[oO]|--(?:rcfile|init-file))$/.test(text) ? 1 : 0;
  }

  return undefined;
}

export function scriptOf({ name, args }: Plain): string | undefined {
  if (name === "eval") {
    return textOf(args[0]?.text === "--" ? args.slice(1) : args);
  }

  if (name === "trap") {
    const [action] = args.filter(({ text }) => !text.startsWith("-"));

    return args.length > 1 ? action?.text : undefined;
  }

  return SHELLS.has(name) ? givenScript(args) : undefined;
}

export function executed({ name, args }: Plain): Called[] {
  if (!/^(?:find|fd)$/.test(name)) {
    return [];
  }

  return args.flatMap(({ text }, at) => {
    const rest = args.slice(at + 1);
    const end = rest.findIndex((word) => /^[;+]$/.test(word.text));
    const inner = EXECUTES.test(text) && commandFrom(end < 0 ? rest : rest.slice(0, end));

    return inner ? [{ ...inner, placeholder: "{}" }] : [];
  });
}

function commandsOf(command: Called): Called[] {
  const script = scriptOf(command);

  return [command, ...executed(command).flatMap(commandsOf), ...(script ? commandsIn(script) : [])];
}

export function commandsIn(source: string): Command[] {
  const pieces = piecesIn(source);

  return pieces.flatMap(({ text }) => {
    const all = words(text);
    const command = commandFrom(all);

    if (!command) {
      return [];
    }

    const first = all.findIndex((word) => !ASSIGNMENT.test(word.text));
    const bare = pieces.length === 1 && all.length - first === command.args.length + 1;
    const [own, ...inner] = commandsOf(command);

    return [{ ...own!, bare }, ...inner.map((one) => ({ ...one, bare: false }))];
  });
}
