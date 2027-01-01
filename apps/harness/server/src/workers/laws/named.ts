import { existsSync, statSync } from "node:fs";
import { basename, join, relative, resolve } from "node:path";

import { type Aim, checkIndexed } from "../files/indexed";
import { filesIn, listed } from "../files/listing";
import { expanded } from "./expanding";
import { namingsIn } from "./naming";
import { inside, isWithin, realTarget, same, topOf } from "./paths";
import type { Naming } from "./reading";
import type { Where } from "./removal";
import { refuse } from "./shell";
import { SUBSTITUTED, type Word } from "./text/words";

const RULE = "RULE-indexed-file";
const TAKES_OWN = new Set(["rm", "mv", "gmv"]);

export const isFolder = (path: string) =>
  statSync(path, { throwIfNoEntry: false })?.isDirectory() ?? false;

export const isUnknown = ({ text, computed }: Word) =>
  computed && (text.includes("$") || text.includes(SUBSTITUTED) || text.includes("{}"));

function refuseUnknown({ program, unknown }: Unknown): never {
  const what = unknown ?? `${program} gets a path or a folder that`;
  const whether = unknown === undefined ? "it is" : "it works on";

  return refuse(
    RULE,
    `${what} is worked out as the command runs, ` +
      `so Harness cannot say whether ${whether} an indexed source file. ` +
      `Write it literally, or use find(what, where) and list(where) in the script.`,
  );
}

async function pathsOf(word: Word, base: string): Promise<string[]> {
  const end = /.\/$/.test(word.text) ? "/" : "";

  if (!word.computed) {
    return [resolve(base, word.text) + end];
  }

  try {
    return (await expanded(word.text, base)).map((path) => path + end);
  } catch (error) {
    return refuse(
      RULE,
      `${(error as Error).message} So Harness cannot say whether an indexed source file ` +
        `is among them. Name fewer paths.`,
    );
  }
}

async function below(source: string): Promise<string[]> {
  const files = isFolder(source) ? await filesIn({ root: source }, false) : [];

  return ["", ...files.map((file) => relative(source, file))];
}

type Unknown = Pick<Naming, "program" | "unknown">;
type Copied = { into: Word[]; program: string };
type Bounds = { base: string; work: string | undefined };
type Named = { aim: Aim; paths: string[] };

async function written({ into, program }: Copied, folder: string, base: string) {
  if (into.some(isUnknown)) {
    refuseUnknown({ program });
  }

  const sources = (await Promise.all(into.map((word) => pathsOf(word, base)))).flat();

  const targets = sources.map(async (source) => {
    const inner = await below(source);

    return inner.flatMap((path) => [join(folder, basename(source), path), join(folder, path)]);
  });

  return (await Promise.all(targets)).flat();
}

async function ofPathspecs({ named, mayBeRevision }: Naming, base: string): Promise<Named> {
  const specs = named.map(({ text }) => text);
  const folders = specs.map((spec) => resolve(base, spec));

  if (folders.every((path) => existsSync(path))) {
    return { aim: "search", paths: folders };
  }

  const files = await listed(base, specs);

  if (!files.length && mayBeRevision) {
    return { aim: "search", paths: [base] };
  }

  return { aim: "listed", paths: files };
}

function endsWithin({ to }: Naming, base: string, work: string): boolean {
  if (!to) {
    return true;
  }

  const target = realTarget(resolve(base, to.text));
  const root = realTarget(work);

  return !to.computed && (same(target, root) || inside(target, root));
}

function notOwn(naming: Naming, paths: string[], { base, work }: Bounds): string[] {
  const isFree =
    work !== undefined &&
    naming.aim === "remove" &&
    TAKES_OWN.has(naming.program) &&
    endsWithin(naming, base, work);

  return isFree ? paths.filter((path) => !isWithin(path, work)) : paths;
}

async function pathsNamed(naming: Naming, cwd: string, work?: string): Promise<Named> {
  const { aim, named, from, into, program, isInGit, isLater } = naming;
  const isHidden = (named.length || into) && [...named, ...from].some(isUnknown);

  if (isLater || naming.unknown !== undefined || isHidden) {
    refuseUnknown(naming);
  }

  if (!named.length) {
    return { aim, paths: [] };
  }

  const base = from.reduce((folder, { text }) => resolve(folder, text), cwd);

  if (isInGit) {
    const top = await topOf(base);
    const places = named.map(({ text }) => resolve(/^\.\.?\//.test(text) ? base : top, text));

    return { aim, paths: places };
  }

  if (naming.isPathspec && aim === "search") {
    return ofPathspecs(naming, base);
  }

  const paths = (await Promise.all(named.map((word) => pathsOf(word, base)))).flat();

  if (!into) {
    return { aim, paths: notOwn(naming, paths, { base, work }) };
  }

  const folders = paths.filter(isFolder);
  const copied = { into, program };
  const inside = await Promise.all(folders.map((folder) => written(copied, folder, base)));

  return { aim, paths: [...paths, ...inside.flat()] };
}

export async function checkNamed(
  command: string,
  { cwd, work, sources }: Pick<Where, "cwd" | "work" | "sources">,
): Promise<void> {
  if (!sources) {
    return;
  }

  const byAim = new Map<Aim, string[]>();

  for (const naming of namingsIn(command).filter(({ onlyForbidden }) => !onlyForbidden)) {
    const { aim, paths } = await pathsNamed(naming, cwd, work);

    byAim.set(aim, [...(byAim.get(aim) ?? []), ...paths]);
  }

  for (const [aim, paths] of byAim) {
    await checkIndexed(aim, paths, sources);
  }
}
