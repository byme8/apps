import type { FakeRun, Scenario } from "../../script/step";
import { say, use } from "../../script/steps";
import { card } from "./workers";

const ANSWERS_AFTER_MS = 1_500;

const PROGRAM = `
import { spawn } from "node:child_process";
const [, file, mark, part = "main"] = process.argv;
const start = (next, detached = false) =>
  spawn(process.execPath, [file, mark, next], { detached, stdio: "ignore" }).unref();
if (part === "main") {
  ["child", "stubborn"].forEach((next) => start(next));
  ["apart", "between"].forEach((next) => start(next, true));
  let done = 0;
  setInterval(() => console.log(++done + " compared"), 1000);
} else if (part === "between") {
  start("apart-of-apart", true);
} else {
  if (part !== "child") process.on("SIGTERM", () => {});
  setInterval(() => {}, 1000);
}
`;

function comparing(what: string): FakeRun {
  const mark = `compares-${what}`;

  return {
    id: `fake-${mark}`,
    name: `Compare the ${what}`,
    script: `
      const program = path.join(dir, "compare.mjs");

      await write(program, ${JSON.stringify(PROGRAM)});
      await step("compare", () => sh(\`node \${program} ${mark}\`));
    `,
    groups: [],
    realAfter: ANSWERS_AFTER_MS,
  };
}

const both = [comparing("pictures"), comparing("sounds")];

export const withProcesses: Scenario = {
  name: "worker-processes",
  about: "Runs two workers with real processes, which go on until they are stopped",
  steps: [
    ...both.map((run) => use(card(run, { report: "" }))),
    say("Both comparisons go on. I tell you when they are done."),
  ],
};
