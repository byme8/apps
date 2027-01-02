export const LONGEST_NAME = 60;

const SIGNS: [RegExp, string][] = [
  [/^\s*(?:(?:>|#{1,6}|[-*+]|\d+[.)])\s+)+(?:\[[ xX]\]\s+)?/, ""],
  [/!?\[([^\]]*)\]\([^)]*\)/g, "$1"],
  [/\*{1,3}|~~|`+/g, ""],
  [/(^|\W)_{1,3}(?=\S)|(?<=\S)_{1,3}(?=\W|$)/g, "$1"],
  [/\s*\|\s*/g, " "],
];

const CODE = /^ *(`{3,}|~{3,})[^]*?^ *\1/gm;

const NO_WORDS = /^\s*(?:`{3}|~{3}|[-*_|:=\s]+$)/;

function plain(line: string): string {
  return SIGNS.reduce((left, [sign, kept]) => left.replace(sign, kept), line).trim();
}

function firstIn(text: string): string | undefined {
  const lines = text.split("\n").filter((line) => !NO_WORDS.test(line));

  return lines.map(plain).find((line) => line !== "");
}

export function firstLine(text: string): string {
  const first = firstIn(text.replace(CODE, "")) ?? firstIn(text) ?? "";

  return [...first].slice(0, LONGEST_NAME).join("").trim();
}
