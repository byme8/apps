import { read } from "../../script/cards";
import type { Scenario } from "../../script/step";
import { compact, say, use } from "../../script/steps";
import { LIST, LIST_PATH } from "../tools/files";

const SUMMARY = `
  # Compacted conversation

  The earlier conversation was replaced by this text.

  ## Right now

  The list in \`src/list/scroll.rs\` jumps after a resize. The cause is found: \`resize\` keeps the
  old heights of the rows.

  ## Decided

  - The rows are measured again when the **width** changes, not at every draw.
  - The cache of the heights is cleared in the same place.

  ## What the user asked

  > Fix the list, and keep the scroll position.

  ## Next

  1. Change \`resize\`.
  2. Run the tests of the list.
`;

export const compactNow: Scenario = {
  name: "compact",
  about: "The context is compacted and nothing else",
  steps: [compact(167_412, SUMMARY)],
};

export const compacting: Scenario = {
  name: "compacting",
  about: "The context is compacted in the middle of a turn",
  steps: [
    say("I read the list first."),
    use(read(LIST_PATH, LIST)),
    compact(167_412, SUMMARY),
    say("I go on with the summary of what was said before."),
  ],
};
