import { homedir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";

import { log } from "../../../log";
import { type RuleFile, fileAt, isInside, textOf } from "./files";

export type Rule = { path: string; text: string };
type Walk = { given: Set<string>; border?: string | undefined };
type Step = Walk & { hops: number };

const IMPORTING = "CLAUDE.md";
const MOST_HOPS = 4;
const COMMENTS = /<!--[\s\S]*?-->/g;
const BLOCKS = /^ *(`{3,}|~{3,})[\s\S]*?(?:^ *\1|(?![\s\S]))/gm;
const SPANS = /(`+)[^`][\s\S]*?\1/g;
const IMPORT = /(?:^|\s)@((?:\\ |[^\s\\])+)/g;
const LAST_MARKS = /[.,;:!?)]+$/;

function namedIn(text: string): string[] {
  const read = [COMMENTS, BLOCKS, SPANS].reduce((left, not) => left.replace(not, " "), text);

  return [...read.matchAll(IMPORT)].map(([, name = ""]) => name.replaceAll("\\ ", " "));
}

function placeOf(name: string, folder: string): string {
  return name.startsWith("~/") ? join(homedir(), name.slice(2)) : resolve(folder, name);
}

async function imported(name: string, folder: string): Promise<RuleFile | undefined> {
  return (
    (await fileAt(placeOf(name, folder))) ??
    (await fileAt(placeOf(name.replace(LAST_MARKS, ""), folder)))
  );
}

async function follow(from: RuleFile, text: string, step: Step): Promise<Rule[]> {
  const rules: Rule[] = [];

  if (step.hops === 0) {
    return rules;
  }

  for (const name of namedIn(text)) {
    const file = await imported(name, dirname(from.path));

    if (file && step.border !== undefined && !isInside(file.real, step.border)) {
      log(`codex: ${from.path} imports a file from outside its place, which was skipped`);
    } else if (file) {
      rules.push(...(await take(file, { ...step, hops: step.hops - 1 })));
    }
  }

  return rules;
}

async function take(file: RuleFile, step: Step): Promise<Rule[]> {
  if (step.given.has(file.real)) {
    return [];
  }

  step.given.add(file.real);

  const text = await textOf(file);

  if (text === undefined) {
    log(`codex: ${file.path} is too long or not a text and was skipped`);

    return [];
  }

  return [{ path: file.path, text }, ...(await follow(file, text, step))];
}

export async function importsOf(file: RuleFile, walk: Walk): Promise<Rule[]> {
  const text = basename(file.path) === IMPORTING ? await textOf(file) : undefined;

  return text === undefined ? [] : follow(file, text, { ...walk, hops: MOST_HOPS });
}

export function withImports(file: RuleFile, walk: Walk): Promise<Rule[]> {
  return take(file, { ...walk, hops: basename(file.path) === IMPORTING ? MOST_HOPS : 0 });
}
