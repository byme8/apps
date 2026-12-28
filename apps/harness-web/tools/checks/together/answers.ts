import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { webkit } from "../../../web/node_modules/@playwright/test";
import { config } from "../../cargo-args";
import { played, scenarios } from "../support/called";

type Accepted = { words: string; why: string };

const OLD = join(config.root, "..", "harness", "src", "ui", "shell", "agents");
const NEW = join(config.root, "src", "desk", "agents");

const ACCEPTED: Accepted[] = [
  { words: "harness-tool", why: "the name of the thread that reads folders, never shown" },
];

function wordsIn(folder: string): Map<string, string> {
  const found = new Map<string, string>();

  for (const file of new Bun.Glob("**/*.rs").scanSync(folder)) {
    const source = readFileSync(join(folder, file), "utf8");

    for (const [, words = ""] of source.matchAll(/"((?:[^"\\]|\\[\s\S])*)"/g)) {
      found.set(words.replaceAll(/\\\n\s*/g, ""), file);
    }
  }

  return found;
}

function lackingIn(other: Map<string, string>, words: Map<string, string>, side: string): string[] {
  return [...words]
    .filter(([text]) => !other.has(text) && !ACCEPTED.some((one) => one.words === text))
    .map(([text, file]) => `only the ${side} ${file} says ${JSON.stringify(text)}`);
}

function wordFaults(): string[] {
  const old = wordsIn(OLD);
  const now = wordsIn(NEW);

  const unused = ACCEPTED.filter(({ words }) => old.has(words) === now.has(words)).map(
    ({ words }) => `${JSON.stringify(words)} is no longer a difference`,
  );

  return [...lackingIn(now, old, "old"), ...lackingIn(old, now, "new"), ...unused];
}

function scenarioFaults(): string[] {
  return scenarios().flatMap(({ name, calls }) => {
    const row = played(name);

    if (!row) {
      return [`scenarios.json has no answers of the scenario ${name}`];
    }

    if (!Bun.deepEquals(row.calls, calls)) {
      return [`scenarios.json has other calls than the scenario ${name}`];
    }

    return [];
  });
}

export const engines = [webkit];

export function check(): Promise<string[]> {
  return Promise.resolve([...(existsSync(OLD) ? wordFaults() : []), ...scenarioFaults()]);
}
