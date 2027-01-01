import { execFile } from "node:child_process";
import { existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";

import type { Policy, Sources } from "../types";
import { inside, isWithin, realTarget, removalTarget, same, TEMP_ROOTS } from "./paths";
import { type Command, refuse } from "./shell";
import type { Word } from "./text/words";

const LISTED = 8;

export interface Where {
  cwd: string;
  project: string;
  work?: string | undefined;
  policy: Policy;
  env?: Record<string, string> | undefined;
  sources?: Sources | undefined;
  folder?: string | undefined;
}

export function checkPlace(target: string, { project, policy, folder }: Where): "free" | "project" {
  const own = [...policy.ownFolders, ...(folder === undefined ? [] : [folder])].map(realTarget);
  const safe = [...TEMP_ROOTS, ...own];

  if (safe.some((root) => same(root, target) || inside(root, target))) {
    refuse(
      "RULE-dedicated-rm",
      `${target} is or holds a whole temp folder, the run's folder or a folder of the agent. ` +
        `Remove the paths you created inside it.`,
    );
  }

  const root = realTarget(project);

  if (inside(target, root)) {
    return "project";
  }

  if (same(target, root) || inside(root, target)) {
    refuse("RULE-dedicated-rm", `${target} is or holds the whole project.`);
  }

  if (safe.some((root) => inside(target, root))) {
    return "free";
  }

  return refuse(
    "RULE-dedicated-rm",
    `${target} is not inside the project ${project}, or ${[tmpdir(), ...own].join(", ")}. ` +
      `Leave it, do not remove it another way, and tell the user.`,
  );
}

function repositoryOf(target: string): string | undefined {
  let root = target;

  while (!existsSync(join(root, ".git"))) {
    if (dirname(root) === root) {
      return undefined;
    }

    root = dirname(root);
  }

  return root;
}

function statusOf(root: string, target: string): Promise<{ output: string; ok: boolean }> {
  const args = ["-C", root, "status", "--porcelain", "--ignored", "--", target];

  return new Promise((done) => {
    execFile("git", args, { windowsHide: true, maxBuffer: Infinity }, (error, output) =>
      done({ output, ok: !error }),
    );
  });
}

async function checkHeld(target: string, work: string | undefined): Promise<void> {
  if (basename(target).startsWith("__")) {
    return;
  }

  const root = repositoryOf(target);
  const git = root && join(root, ".git");

  if (git && (same(root, target) || inside(target, git) || same(target, git))) {
    refuse("RULE-worktree-rm", `${target} is the repository itself or its .git.`);
  }

  if (work !== undefined && isWithin(target, work)) {
    return;
  }

  if (!root) {
    return refuse(
      "RULE-worktree-rm",
      `${target} is not in a git repository, so nothing holds a copy of it. Ask the user.`,
    );
  }

  await checkCopied(root, target);
}

async function checkCopied(root: string, target: string): Promise<void> {
  const { output, ok } = await statusOf(root, target);

  if (!ok) {
    refuse("RULE-worktree-rm", `git could not say whether it holds ${target}.`);
  }

  const unheld = output.split("\n").filter((line) => line && line[1] !== " ");

  if (!unheld.length) {
    return;
  }

  const more = unheld.length > LISTED ? `\n  … and ${unheld.length - LISTED} more` : "";

  refuse(
    "RULE-worktree-rm",
    `git holds no copy of this, so removing it destroys it:\n${unheld
      .slice(0, LISTED)
      .map((line) => "  " + line)
      .join("\n")}${more}\nStage it first with git add, or use git mv to move it.`,
  );
}

function checkFind(name: string, args: Word[]): void {
  const deletes = args.some(
    ({ text }, i) =>
      text === "-delete" ||
      (/^-(?:exec|ok)(?:dir)?$/.test(text) && basename(args[i + 1]?.text ?? "") === "rm"),
  );

  if (name === "find" && deletes) {
    refuse(
      "RULE-dedicated-rm",
      "find would choose what to delete as it runs. " +
        "List the files first, then remove each with remove(path).",
    );
  }
}

function targetsOf(args: Word[]): Word[] {
  const end = args.findIndex(({ text }) => text === "--");

  return args.filter(
    ({ text }, i) => text && i !== end && !(text.startsWith("-") && (end < 0 || i < end)),
  );
}

export async function checkRemoval({ name, args, bare }: Command, where: Where): Promise<void> {
  checkFind(name, args);

  if (name !== "rm") {
    return;
  }

  if (!bare) {
    refuse(
      "RULE-dedicated-rm",
      "a removal is its own sh() call, with one plain rm and nothing else on the line.",
    );
  }

  for (const { text, computed } of targetsOf(args)) {
    if (computed || text.split("/").includes("..")) {
      refuse(
        "RULE-dedicated-rm",
        `the target ${text.replaceAll("\0", "$(…)")} is worked out as the command runs. ` +
          `Write every path literally, without globs, variables or "..".`,
      );
    }

    const target = removalTarget(where.cwd, text);

    if (checkPlace(target, where) === "project") {
      await checkHeld(target, where.work);
    }
  }
}
