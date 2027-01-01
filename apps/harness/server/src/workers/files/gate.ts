import { resolve } from "node:path";

import { checkForbidden } from "../laws/forbidden";
import { checkWrite } from "../laws/guard";
import { checkClosed, checkSweep } from "../laws/laws";
import { isWithin } from "../laws/paths";
import type { FileRequest, Policy, Sources } from "../types";
import { type Aim, checkIndexed } from "./indexed";

export type Use = FileRequest["do"];

export interface FilePlace {
  cwd: string;
  roots: string[];
  policy: Policy;
  sources?: Sources | undefined;
  checkGoing: () => void;
  note: (text: string) => void;
}

const AIMS: Partial<Record<Use, Aim>> = {
  read: "print",
  write: "change",
  replace: "change",
  remove: "remove",
};

export async function admit(use: Use, paths: string[], place: FilePlace): Promise<void> {
  const aim = AIMS[use];

  const isDeep = aim === "remove";

  for (const path of aim ? paths : []) {
    await checkForbidden(aim === "print" ? "read" : "change", path, { ...place, isDeep });
  }

  for (const path of paths) {
    checkClosed(path, place.policy);

    if (use === "write" || use === "replace") {
      checkWrite(path, place.roots, place.policy);
    }
  }

  if (aim) {
    const held = isDeep ? paths.filter((path) => !isWithin(path, place.cwd)) : paths;

    await checkIndexed(aim, held, place.sources);
  }

  place.checkGoing();
}

export function admitFolder(use: Use, folder: string, { policy }: FilePlace): void {
  const path = resolve(folder);

  checkClosed(path, policy);
  checkSweep(use, path);
}
