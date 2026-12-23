import { DEPLOY } from "../../talk/commands";
import type { Scenario } from "../../script/step";
import { addCommand, say, wait } from "../../script/steps";

export const commands: Scenario = {
  name: "commands",
  about: "Adds the command /deploy to the list during the turn",
  steps: [
    say("I know three commands: `/play`, `/review` and `/clear`."),
    wait(1000),
    addCommand(DEPLOY),
    say("Now I know `/deploy` too."),
  ],
};
