import { create } from "../../script/cards";
import type { Scenario } from "../../script/step";
import { ask, say } from "../../script/steps";
import { NOTES, NOTES_PATH } from "./files";

export const createFile: Scenario = {
  name: "create",
  about: "Asks to write a new file",
  steps: [
    say("The list has no description yet. I write a short one."),
    ask(create(NOTES_PATH, NOTES), {
      yes: [say("The description is in `docs/list.md`.")],
      no: [say("All right, I write no description.")],
    }),
  ],
};
