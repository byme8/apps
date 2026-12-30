import {
  type FileDiffMetadata,
  parseDiffFromFile,
  processFile,
  setLanguageOverride,
} from "@pierre/diffs";

import { languageOf } from "./languages";

export type DiffFile = FileDiffMetadata;

type Sides = { old: string | null; new: string };
type Patch = { path: string; patch: string; sides: Sides | null };
type Texts = { path: string; before: string; after: string };

const COMPARING = { context: 3, timeout: 2_000 };

function hashOf(text: string): number {
  let hash = 0;

  for (let at = 0; at < text.length; at += 1) {
    hash = (Math.imul(hash, 31) + text.charCodeAt(at)) | 0;
  }

  return hash;
}

function placeOf({ path, patch, sides }: Patch): string {
  const lengths = [patch.length, sides?.old?.length ?? -1, sides?.new.length ?? -1];

  return [path, hashOf(patch), ...lengths].join("\n");
}

function inLanguage(file: DiffFile, path: string): DiffFile {
  return setLanguageOverride(file, languageOf(path) ?? "text");
}

export function fileOfPatch(change: Patch): DiffFile | undefined {
  const { path, patch, sides } = change;

  const files = sides && {
    oldFile: { name: path, contents: sides.old ?? "" },
    newFile: { name: path, contents: sides.new },
  };

  const file = processFile(patch, { cacheKey: placeOf(change), ...files });

  return file && inLanguage(file, path);
}

export function fileOfTexts({ path, before, after }: Texts): DiffFile | undefined {
  const sideOf = (contents: string) => ({
    name: path,
    contents,
    cacheKey: [path, hashOf(contents), contents.length].join("\n"),
  });

  try {
    const file = parseDiffFromFile(sideOf(before), sideOf(after), COMPARING);

    return inLanguage(file, path);
  } catch {
    return undefined;
  }
}

export function rowsOf({ hunks }: DiffFile): number {
  return hunks.reduce((rows, { unifiedLineCount }) => rows + unifiedLineCount + 1, 1);
}

export function countsOf({ hunks }: DiffFile): { added: number; removed: number } {
  return {
    added: hunks.reduce((sum, { additionLines }) => sum + additionLines, 0),
    removed: hunks.reduce((sum, { deletionLines }) => sum + deletionLines, 0),
  };
}
