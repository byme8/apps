import { type FileDiffMetadata, processFile, setLanguageOverride } from "@pierre/diffs";

import type { Part, Sides } from "../link/types";
import { languageOf } from "./languages";

export type DiffPart = Extract<Part, { kind: "diff" }>;

function hashOf(text: string): number {
  let hash = 0;

  for (let at = 0; at < text.length; at += 1) {
    hash = (Math.imul(hash, 31) + text.charCodeAt(at)) | 0;
  }

  return hash;
}

function placeOf(path: string, patch: string, sides: Sides | null): string {
  const lengths = [patch.length, sides?.old?.length ?? -1, sides?.new.length ?? -1];

  return [path, hashOf(patch), ...lengths].join("\n");
}

export function fileOf({ path, patch, sides }: DiffPart): FileDiffMetadata | undefined {
  if (patch === null) {
    return undefined;
  }

  const files = sides && {
    oldFile: { name: path, contents: sides.old ?? "" },
    newFile: { name: path, contents: sides.new },
  };

  const file = processFile(patch, { cacheKey: placeOf(path, patch, sides), ...files });

  return file && setLanguageOverride(file, languageOf(path) ?? "text");
}

export function rowsOf({ hunks }: FileDiffMetadata): number {
  return hunks.reduce((rows, { unifiedLineCount }) => rows + unifiedLineCount + 1, 1);
}
