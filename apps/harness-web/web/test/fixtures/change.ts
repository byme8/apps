import type { Part } from "../../src/link/types";

const PATH = "/list/src/list/scroll.rs";
const LINES = Array.from({ length: 40 }, (_, at) => `let row_${at + 1} = ${at + 1};`);

function changed(line: string, at: number): string[] {
  if (at === 2) {
    return ["let third = 3;", "let more = 4;"];
  }

  return at === 29 ? ["let thirtieth = 30;"] : [line];
}

const NEW = LINES.flatMap(changed);

const of = (lines: string[], first: number, last: number): string[] => {
  return lines.slice(first - 1, last).map((line) => ` ${line}`);
};

const PATCH = [
  `--- ${PATH}`,
  `+++ ${PATH}`,
  "@@ -1,6 +1,7 @@",
  ...of(LINES, 1, 2),
  `-${LINES[2]}`,
  "+let third = 3;",
  "+let more = 4;",
  ...of(LINES, 4, 6),
  "@@ -27,7 +28,7 @@",
  ...of(LINES, 27, 29),
  `-${LINES[29]}`,
  "+let thirtieth = 30;",
  ...of(LINES, 31, 33),
  "",
].join("\n");

export const CHANGE: Part = {
  kind: "diff",
  path: PATH,
  counts: { added: 3, removed: 2 },
  patch: PATCH,
  sides: { old: `${LINES.join("\n")}\n`, new: `${NEW.join("\n")}\n` },
  isTooLarge: false,
};
