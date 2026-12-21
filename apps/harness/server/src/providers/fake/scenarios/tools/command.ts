import { command, lasting } from "../../script/cards";
import type { Scenario } from "../../script/step";
import { ask, say } from "../../script/steps";

const TESTS = 60;

function resultLine(at: number): string {
  return `test list::scroll::case_${String(at + 1).padStart(2, "0")} ... ok`;
}

const OUTPUT = [
  "   Compiling list v0.1.0",
  "    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.92s",
  "",
  `running ${TESTS} tests`,
  ...Array.from({ length: TESTS }, (_, at) => resultLine(at)),
  "",
  `test result: ok. ${TESTS} passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`,
].join("\n");

const RUN_TESTS = command("cargo test -p list -- --test-threads=1", "Run the list's tests", OUTPUT);

export const runCommand: Scenario = {
  name: "command",
  about: "Asks to run a command with a long output",
  steps: [
    ask(lasting(RUN_TESTS, 2000), {
      yes: [say(`All ${TESTS} tests pass.`)],
      no: [say("All right, I do not run the tests.")],
    }),
  ],
};
