import { edit } from "../../script/cards";
import type { Scenario } from "../../script/step";
import { say, use } from "../../script/steps";

const LINES = 400;
const FIRST = 60;
const ADDED = 40;
const LONG_AT = 200;
const LAST = 340;
const REPEATED = 30;

const OLD = Array.from({ length: LINES }, (_, at) => `    keep_line(${at + 1});`);

const ADDED_LINES = Array.from({ length: ADDED }, (_, at) => `    added_line(${at + 1});`);
const LONG_LINE = `    long_line(${"one_more_argument, ".repeat(REPEATED)}the_end);`;

const CHANGED = OLD.flatMap((line, at) => {
  switch (at) {
    case FIRST:
      return [...ADDED_LINES, line];
    case LONG_AT:
      return [LONG_LINE];
    case LAST:
      return [];
    default:
      return [line];
  }
});

function fileOf(lines: string[]): string {
  return `${["fn change() {", ...lines, "}"].join("\n")}\n`;
}

export const longChange: Scenario = {
  name: "change",
  about: "A diff that is higher than its box, with a long line and hidden lines",
  steps: [
    say("I change one long file."),
    use(edit("src/change.rs", fileOf(OLD), fileOf(CHANGED))),
    say("The file is changed."),
  ],
};
