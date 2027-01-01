import type { FileDiff } from "../../../protocol";
import type { FileChange } from "./types";

const HUNK = /^@@ .*$/m;
const MOVED = "\n\nMoved to: ";
const NO_NEWLINE = "\\";

function side(lines: string[], leftOut: string): string {
  return lines
    .map((line, index) => {
      const isLeftOut = line.startsWith(leftOut) || line.startsWith(NO_NEWLINE);
      const end = lines[index + 1]?.startsWith(NO_NEWLINE) ? "" : "\n";

      return isLeftOut ? "" : line.slice(1) + end;
    })
    .join("");
}

function hunkOf(path: string, hunk: string): FileDiff {
  const lines = hunk.replace(/^\n/, "").replace(/\n$/, "").split("\n");

  return { path, old: side(lines, "+"), new: side(lines, "-") };
}

function withoutMove(diff: string, movedTo: string | null | undefined): string {
  const ending = `${MOVED}${movedTo}`;

  return movedTo && diff.endsWith(ending) ? diff.slice(0, -ending.length) : diff;
}

export function diffsOf({ path, diff, kind }: FileChange): FileDiff[] {
  switch (kind.type) {
    case "add":
      return [{ path, new: diff }];
    case "delete":
      return [{ path, old: diff, new: "" }];
    case "update":
      return withoutMove(diff, kind.move_path)
        .split(HUNK)
        .slice(1)
        .map((hunk) => hunkOf(kind.move_path ?? path, hunk));
  }
}
