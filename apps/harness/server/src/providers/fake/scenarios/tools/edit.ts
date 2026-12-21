import { edit, read } from "../../script/cards";
import type { Scenario } from "../../script/step";
import { ask, say, use } from "../../script/steps";
import { FIXED_LIST, LIST, LIST_PATH } from "./files";

export const editFile: Scenario = {
  name: "edit",
  about: "Reads a file, then asks to change it",
  steps: [
    say("I look at the list first."),
    use(read(LIST_PATH, LIST)),
    say("`resize` keeps the old heights. I measure the rows again when the width changes."),
    ask(edit(LIST_PATH, LIST, FIXED_LIST), {
      yes: [say("Done. The list no longer jumps after a resize.")],
      no: [say("All right, `scroll.rs` stays as it was. Shall I solve it another way?")],
    }),
  ],
};
