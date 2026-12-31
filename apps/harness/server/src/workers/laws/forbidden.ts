import { basename, join, relative, resolve } from "node:path";

import { filesUnder, listed, walked } from "../files/listing";
import type { FileRules, Policy } from "../types";
import { expanded } from "./expanding";
import { isFolder, isUnknown } from "./named";
import { namingsIn } from "./naming";
import { topOf } from "./paths";
import type { Naming } from "./reading";
import { refuse } from "./shell";
import type { Word } from "./text/words";

const RULE = "RULE-forbidden-file";
const FINAL = "Do not try another way.";
const OWN_PLACE = /~|\$\{?(?:HOME|TMPDIR)\b/;
const SETS_PLACE = /\b(?:HOME|TMPDIR)=/;

const DONE = {
  read: { verb: "reading", to: "read", done: "nothing was read" },
  change: { verb: "changing", to: "change", done: "nothing was changed" },
};

export type Kind = keyof typeof DONE;
type Test = (path: string) => boolean;
type Look = { kind: Kind; isForbidden: Test; cwd: string };
type Asked = { cwd: string; policy: Policy; env?: Record<string, string> | undefined };

function testOf(kind: Kind, rules: FileRules): Test | undefined {
  if (rules.problem !== undefined) {
    refuse(RULE, `${rules.problem} So ${DONE[kind].done}. ${FINAL}`);
  }

  return rules[kind];
}

function shown(path: string, cwd: string): string {
  const inside = relative(cwd, path);

  return !inside || inside.startsWith("..") ? path : inside;
}

function refuseUnknown({ program, unknown }: Naming): never {
  return refuse(
    RULE,
    `${unknown ?? `${program} gets a path or a folder that`} is worked out as the command runs, ` +
      `so Harness cannot say whether the user's permission rules forbid it. ` +
      `Write every path literally.`,
  );
}

function checkPaths(paths: string[], { kind, isForbidden, cwd }: Look): void {
  const hit = paths.find(isForbidden);

  if (hit !== undefined) {
    const { verb, done } = DONE[kind];

    refuse(
      RULE,
      `${shown(hit, cwd)}: the user's permission rules forbid ${verb} this file, ` +
        `so ${done}. ${FINAL}`,
    );
  }
}

async function filesBelow(folder: string, skipsHidden = false): Promise<string[]> {
  if (!skipsHidden) {
    return walked(folder, true, { most: Infinity });
  }

  const files = await filesUnder(folder, false);

  return files.filter((file) => !/(?:^|[\\/])\./.test(relative(folder, file)));
}

async function checkFolders(paths: string[], look: Look, skipsHidden?: boolean): Promise<void> {
  for (const folder of new Set(paths.filter(isFolder))) {
    if ((await filesBelow(folder, skipsHidden)).some(look.isForbidden)) {
      const { to, done } = DONE[look.kind];

      refuse(
        RULE,
        `${shown(folder, look.cwd)} holds a file ` +
          `that the user's permission rules forbid to ${to}, so ${done}. ${FINAL}`,
      );
    }
  }
}

export async function checkForbidden(
  kind: Kind,
  path: string,
  { cwd, policy, isDeep = false }: { cwd: string; policy: Policy; isDeep?: boolean },
): Promise<void> {
  const isForbidden = testOf(kind, policy.fileRules);

  if (isForbidden) {
    const look = { kind, isForbidden, cwd };

    checkPaths([path], look);

    if (isDeep) {
      await checkFolders([path], look);
    }
  }
}

export function allowed(files: string[], { fileRules }: Policy): string[] {
  const isForbidden = testOf("read", fileRules);

  return isForbidden ? files.filter((file) => !isForbidden(file)) : files;
}

async function pathsOf(all: Word[], base: string): Promise<string[]> {
  const paths = all.map(({ text, computed }) =>
    computed ? expanded(text, base) : [resolve(base, text)],
  );

  return (await Promise.all(paths)).flat();
}

async function copiedTo(targets: string[], sources: string[], isDeep = false): Promise<string[]> {
  const inner = await Promise.all(
    sources.map(async (source) => {
      const files = isDeep && isFolder(source) ? await filesBelow(source) : [];

      return ["", ...files.map((file) => relative(source, file))].flatMap((path) => [
        join(basename(source), path),
        path,
      ]);
    }),
  );

  return targets.flatMap((target) => inner.flat().map((path) => join(target, path)));
}

async function checkNaming(naming: Naming, base: string, look: Look): Promise<void> {
  const { named, into, isDeep, isInGit, isPathspec, mayBeRevision, skipsHidden } = naming;

  if (isInGit) {
    const top = await topOf(base);

    checkPaths(
      named.map(({ text }) => resolve(/^\.\.?\//.test(text) ? base : top, text)),
      look,
    );

    return;
  }

  const paths = await pathsOf(named, base);

  checkPaths(paths, look);

  if (into) {
    checkPaths(await copiedTo(paths, await pathsOf(into, base), isDeep), look);
  } else if (isPathspec) {
    const specs = named.map(({ text }) => text);
    const files = await listed(base, specs);

    checkPaths(files.length || !mayBeRevision ? files : await listed(base, ["."]), look);
  } else if (isDeep) {
    await checkFolders(paths, look, skipsHidden);
  }
}

function movesPlace(command: string, env: Asked["env"]): boolean {
  return (
    OWN_PLACE.test(command) &&
    (SETS_PLACE.test(command) || env?.HOME !== undefined || env?.TMPDIR !== undefined)
  );
}

export async function checkForbiddenIn(command: string, asked: Asked): Promise<void> {
  const { cwd, policy, env } = asked;
  const { fileRules } = policy;

  if (fileRules.problem === undefined && !fileRules.read && !fileRules.change) {
    return;
  }

  const isMoved = movesPlace(command, env);

  for (const naming of namingsIn(command)) {
    const { named, from, into = [], aim, isLater } = naming;

    if (naming.unknown !== undefined) {
      refuseUnknown(naming);
    }

    if (!named.length && !isLater) {
      continue;
    }

    const kind = aim === "print" || aim === "search" ? "read" : "change";
    const isForbidden = testOf(kind, fileRules);

    if (!isForbidden) {
      continue;
    }

    if (isLater || isMoved || [...named, ...from, ...into].some(isUnknown)) {
      refuseUnknown(naming);
    }

    const bases = from.reduce((all, { text }) => [...all, resolve(all.at(-1)!, text)], [cwd]);

    for (const base of new Set(bases.reverse())) {
      await checkNaming(naming, base, { kind, isForbidden, cwd });
    }
  }
}
