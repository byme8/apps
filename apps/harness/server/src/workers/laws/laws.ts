import { homedir } from "node:os";
import { resolve } from "node:path";
import { removalTarget } from "./paths";
import { checkPlace, checkRemoval, type Where } from "./removal";
import { readsCode } from "./code";
import { operands } from "./reading";
import { isSearch, searchedPaths } from "./searching";
import { type Command, commandsIn, type Plain, refuse, Refused } from "./shell";
import type { Word } from "./text/words";

import type { Policy } from "../types";

const SWEEPS = new Set([
  "/",
  homedir(),
  "/Users",
  "/home",
  "/System",
  "/Library",
  "/usr",
  "/var",
  "/opt",
  "/private",
]);

const WAITS = new Set(["sleep", "timeout", "gtimeout"]);
const FD_ROOT = /^--(?:search-path|base-directory)$/;
const FD_VALUED = /^(?:-[etEdSoxXj]|--(?:extension|type|exclude|search-path|base-directory))$/;
const CODE_WAIT = /\btime\.sleep\s*\(|\bThread\.sleep\s*\(|\bBun\.sleep(?:Sync)?\s*\(/;

const plain = (args: Word[]) => args.filter(({ text }) => !text.startsWith("-"));
const trimmed = (path: string) => (path.length > 1 ? path.replace(/\/+$/, "") : path);

export function checkSweep(name: string, folder: string): void {
  if (SWEEPS.has(trimmed(folder))) {
    refuse(
      "RULE-scoped-search",
      `${name} would sweep all of ${folder}. ` +
        `Search a concrete folder instead, and widen one folder at a time.`,
    );
  }
}

function sweptBy({ name, args }: Plain): Word[] {
  if (isSearch(name)) {
    return searchedPaths({ name, args });
  }

  if (name === "find") {
    const end = args.findIndex(({ text }) => /^(?:-(?![HLPEXdsx]+$)|[(!])/.test(text));

    return plain(end < 0 ? args : args.slice(0, end));
  }

  if (name === "fd") {
    const roots = args.filter((_, at) => FD_ROOT.test(args[at - 1]?.text ?? ""));

    return [...operands(args, FD_VALUED).slice(1), ...roots];
  }

  return name === "ls" ? plain(args) : [];
}

function checkSearch(command: Command): void {
  sweptBy(command).forEach(({ text }) => checkSweep(command.name, text));
}

function checkWait({ name, args }: Command, source: string): void {
  if (name === "watch") {
    refuse(
      "RULE-no-polling-loop",
      "watch polls. Run a command that exits when the thing has happened.",
    );
  }

  const code =
    readsCode(name, args) === "argument" && args.some(({ text }) => CODE_WAIT.test(text));

  if (!WAITS.has(name) && !code) {
    return;
  }

  if (/\b(?:while|until)\s|\bfor\s*\(\(/.test(source)) {
    refuse(
      "RULE-no-polling-loop",
      "a shell loop with a wait in it polls. Run a command that exits when the thing has happened.",
    );
  }

  refuse(
    "RULE-no-sleep",
    `${code ? "this code sleeps" : name + " is not allowed"}. ` +
      `To limit a command's time, pass { timeout } in milliseconds to sh.`,
  );
}

export function gitCall({
  name,
  args,
}: Plain): { sub: string; rest: Word[]; dir: Word | undefined } | undefined {
  if (name !== "git") {
    return undefined;
  }

  let dir: Word | undefined;
  let i = 0;

  while (args[i]?.text.startsWith("-")) {
    if (args[i]!.text === "-C") {
      dir = args[i + 1];
    }

    i += ["-C", "-c", "--git-dir", "--work-tree"].includes(args[i]!.text) ? 2 : 1;
  }

  return { sub: args[i]?.text ?? "", rest: args.slice(i + 1), dir };
}

const isTreeRemoval = (sub: string, rest: Word[]) =>
  sub === "worktree" && rest[0]?.text === "remove";

function lostBy(sub: string, rest: Word[]): string | undefined {
  const has = (...flags: string[]) => rest.some(({ text }) => flags.includes(text));

  if (sub === "reset" && has("--hard")) {
    return "git reset --hard";
  }

  if (sub === "clean") {
    return "git clean";
  }

  if (sub === "checkout" && has("--")) {
    return "git checkout -- <paths>";
  }

  if (sub === "restore" && (!has("--staged", "-S") || has("--worktree", "-W"))) {
    return "git restore";
  }

  if (isTreeRemoval(sub, rest) && has("--force", "-f")) {
    return "git worktree remove --force";
  }

  return undefined;
}

function checkGit(command: Command, where: Where): void {
  const git = gitCall(command);

  if (!git) {
    return;
  }

  const { sub, rest, dir } = git;
  const removesTree = isTreeRemoval(sub, rest);

  const lost = lostBy(sub, rest);

  if (lost) {
    refuse(
      "RULE-outright-denials",
      `${lost} discards work that exists nowhere else. ` +
        `Edit the files back, or commit first and revert the commit.`,
    );
  }

  if (!removesTree) {
    return;
  }

  const tree = plain(rest.slice(1))[0];

  if (!tree) {
    return;
  }

  if (tree.computed || dir?.computed) {
    refuse("RULE-dedicated-rm", "write the path of the worktree literally, so it can be checked.");
  }

  checkPlace(removalTarget(resolve(where.cwd, dir?.text ?? "."), tree.text), where);
}

export function checkClosed(text: string, { closed }: Policy): void {
  const hit = closed.find(({ path }) => path.test(text));

  if (hit) {
    throw new Refused(hit.reason);
  }
}

export async function checkLaws(source: string, where: Where): Promise<void> {
  checkClosed(source, where.policy);

  for (const command of commandsIn(source)) {
    checkSearch(command);
    checkWait(command, source);
    checkGit(command, where);
    await checkRemoval(command, where);
  }
}
