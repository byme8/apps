import { command } from "../../script/cards";
import type { Scenario } from "../../script/step";
import { afterTheTurn, say, use, wait } from "../../script/steps";

const BUILD = command(
  "cargo build --release",
  "Build the release in the background",
  "Running in the background with the id build-1.",
);

export const background: Scenario = {
  name: "background",
  about: "Updates that arrive after the turn has ended",
  steps: [
    use(BUILD),
    say("The build runs in the background. I tell you when it is done."),
    afterTheTurn(
      wait(3000),
      use(command("tail -1 build-1.log", "Read the result", "Finished in 2.84s")),
      say("The build in the background is done, **without warnings**."),
    ),
  ],
};
