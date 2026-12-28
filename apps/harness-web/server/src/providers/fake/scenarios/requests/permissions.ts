import { command, edit } from "../../script/cards";
import type { Scenario } from "../../script/step";
import { ask, say, together } from "../../script/steps";
import { FIXED_LIST, LIST, LIST_PATH } from "../tools/files";

const STATUS = command(
  "git log --oneline --decorate --graph --all --since=2026-01-01 -- src/list docs/list.md",
  "Show what has changed in the list this year",
  "* 743fcc1 Measure rows once\n* 90477e7 Add the list",
);

export const permissions: Scenario = {
  name: "permissions",
  about: "Two requests that are open at the same time",
  steps: [
    say("I need two things from you."),
    together(ask(edit(LIST_PATH, LIST, FIXED_LIST), { no: [] }), ask(STATUS, { no: [] })),
    say("Thank you, both are answered."),
  ],
};
