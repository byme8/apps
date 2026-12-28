import type { Group, ScenarioRow } from "../../../src/link/types";

const LONG_THREAD =
  "Try: in a thread longer than 64,000 characters, play gone, restart Harness and send a " +
  "message. Then open the note below it.";

const STEER =
  "Try: steer a message into it. Begin the message with late to have it read as the next turn, " +
  "or with drop to have it left unread.";

function rows(group: Group, named: [name: string, about: string, tryThis?: string][]) {
  return named.map(([name, about, tryThis = null]): ScenarioRow => {
    return { name, about, group, tryThis };
  });
}

export const SCENARIOS: ScenarioRow[] = [
  ...rows("replies", [
    ["reply", "Every kind of Markdown: headings, lists, quotes, code with long lines, a table"],
    ["thinking", "Thoughts before, between and after replies"],
    ["background", "Updates that arrive after the turn has ended"],
    ["page", "A reply with a live chart in the middle"],
    ["page-blocked", "A page that asks for hosts that are not allowed"],
  ]),
  ...rows("tools", [
    ["edit", "Reads a file, then asks to change it"],
    ["create", "Asks to write a new file"],
    ["command", "Asks to run a command with a long output"],
    ["failure", "A command that fails, after which the turn goes on"],
    ["plan", "A list of steps that are done one after the other"],
    ["tools", "One card of every kind, without asking"],
  ]),
  ...rows("requests", [
    ["permissions", "Two requests that are open at the same time"],
    ["question", "One question with one answer"],
  ]),
  ...rows("failures", [
    ["limit", "The reply is cut off at the token limit"],
    ["crash", "The agent's process dies, and the session with it"],
  ]),
  ...rows("threads", [
    ["steps", "Eight commands with a pause after each: send a message while it runs", STEER],
    [
      "commands",
      "Adds the command /deploy to the list",
      "Try: type / in Harness before and after it.",
    ],
    ["small-answer", "A small model names the topics", LONG_THREAD],
    ["threads", "Lists the threads"],
  ]),
];

export const SAVED: ScenarioRow[] = [
  ...SCENARIOS,
  ...rows("saved", [["my-turn", "Says that the heights are kept too long"]]),
];
