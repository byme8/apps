import { lstatSync } from "node:fs";

import { Refused } from "../laws/shell";
import type { Indexed, Sources } from "../types";

const RULE = "[RULE-indexed-file]";

export type Aim = "print" | "change" | "remove" | "search" | "listed";

export class Halted extends Refused {}

const isLink = (path: string) =>
  !path.endsWith("/") && Boolean(lstatSync(path, { throwIfNoEntry: false })?.isSymbolicLink());

function instead(aim: Aim, address: string): string {
  const one = `read with the address ${address}#<name> gives one symbol of it, outline names them`;

  switch (aim) {
    case "print":
      return (
        `Use the symbol tools: ${one}, search and uses find them. ` +
        `In a script, find gives the lines that match.`
      );
    case "change":
      return (
        `Use the symbol tools: ${one}, and edit changes them, ` +
        `with the address and mark that read gave.`
      );
    default:
      return (
        "rm, mv and remove(file) take source files only inside the folder you work in, and mv " +
        "only to a place inside it. Elsewhere use git rm or git mv through sh. " +
        "A file that git does not track yet needs git add first, then git rm -f."
      );
  }
}

function subject({ address, inside }: Indexed): string {
  if (!inside) {
    return `${address} is an indexed source file`;
  }

  return `it holds ${inside} indexed source ${inside === 1 ? "file" : "files"}, such as ${address}`;
}

const DONE: Partial<Record<Aim, string>> = {
  print: "not printed",
  change: "not changed",
  remove: "not removed",
};

export async function checkIndexed(
  aim: Aim,
  paths: string[],
  sources: Sources | undefined,
): Promise<void> {
  const named = aim === "remove" ? paths.filter((path) => !isLink(path)) : paths;

  if (!sources || !named.length) {
    return;
  }

  const found = await sources.indexed(named);

  if (aim === "search" || aim === "listed") {
    const [first] = found;
    const listed = first && { ...first, inside: found.length };
    const folder = aim === "listed" ? listed : found.find(({ inside }) => inside > 0);

    if (folder) {
      throw new Refused(
        `${RULE} This search prints lines of every file in the folder, ` +
          `and ${subject(folder)}. Use find(what, where), or the symbol tools search and uses.`,
      );
    }

    return;
  }

  const hit = found.find(({ inside }) => !inside || aim === "remove");

  if (hit) {
    throw new Halted(
      `${RULE} ${subject(hit)}, so it was ${DONE[aim]} and the run was stopped. ` +
        `${instead(aim, hit.address)}`,
    );
  }
}
