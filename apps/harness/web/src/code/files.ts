import { type DiffFile, fileOfPatch } from "@nobs/ui-kit-web/diff-file";

import type { Part } from "../link/types";

export type DiffPart = Extract<Part, { kind: "diff" }>;

export function fileOf({ path, patch, sides }: DiffPart): DiffFile | undefined {
  return patch === null ? undefined : fileOfPatch({ path, patch, sides });
}
