import { useEffect, useId } from "react";

import type { DiffPart } from "../../code/files";

export type Side = "old" | "new";

const START = "\uE0F0";
const STOP = "\uE0F1";
const END = "\uE0F2";
const WHOLE = new RegExp(`${START}([^${STOP}]+)${STOP}[^]*?${END}\\1${STOP}\\n?`, "g");
const LOOSE = new RegExp(`[${START}${END}][^${STOP}]*${STOP}?`, "g");

const shown = new Map<string, DiffPart>();

export function useMarks(part: DiffPart): { id: string; start: string; end: string } {
  const id = useId();

  useEffect(() => {
    shown.set(id, part);

    return () => {
      shown.delete(id);
    };
  }, [id, part]);

  return { id, start: `${START}${id}${STOP}`, end: `${END}${id}${STOP}` };
}

export function partOf(id: string): DiffPart | undefined {
  return shown.get(id);
}

function hunksOf(patch: string): string {
  const first = patch.search(/^@@/m);

  return first < 0 ? "" : patch.slice(first);
}

export function textOfSide({ sides, patch }: DiffPart, side: Side): string {
  if (sides) {
    return side === "old" ? (sides.old ?? "") : sides.new;
  }

  const other = side === "old" ? "+" : "-";

  return hunksOf(patch ?? "")
    .split("\n")
    .filter((line) => line !== "" && !/^[@\\]/.test(line) && !line.startsWith(other))
    .map((line) => line.slice(1))
    .join("\n");
}

export function withPatches(text: string): string {
  return text
    .replace(WHOLE, (_, id: string) => `${hunksOf(shown.get(id)?.patch ?? "").trimEnd()}\n`)
    .replace(LOOSE, "");
}
