import { command, failing } from "../../script/cards";
import type { Scenario } from "../../script/step";
import { ask, say } from "../../script/steps";

const OUTPUT = `
  Exit code 101
  error[E0308]: mismatched types
    --> src/list/scroll.rs:27:22
     |
  27 |         self.width = width;
     |         ----------   ^^^^^ expected \`Pixels\`, found \`f32\`
     |         |
     |         expected due to the type of this binding

  error: could not compile \`list\` (lib) due to 1 previous error
`;

export const failure: Scenario = {
  name: "failure",
  about: "A command that fails, after which the turn goes on",
  steps: [
    ask(failing(command("cargo check -p list", "Check the list", OUTPUT)), {
      yes: [say("It does not compile: `width` has to be `Pixels` now. I correct that next.")],
    }),
  ],
};
