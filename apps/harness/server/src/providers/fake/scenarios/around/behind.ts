import { command } from "../../script/cards";
import type { Scenario, Step } from "../../script/step";
import { say, shells, use } from "../../script/steps";

const PICTURES = "sleep 903; echo 'pictures'";
const SERVER = "nohup sleep 904 > /dev/null 2>&1 & disown 2>/dev/null; echo started";
const WATCHED = "tail -f build.log";
const MINUTES_MS = 60_000;

const MAC_SESSION = "perl -MPOSIX -e 'fork and exit; POSIX::setsid(); exec @ARGV'";
const OWN_SESSION = process.platform === "darwin" ? MAC_SESSION : "setsid";

const DETACHED = [
  "(sleep 911 &)",
  "nohup sleep 912 > /dev/null 2>&1 &",
  `${OWN_SESSION} sleep 913 &`,
  "sh -c 'sleep 914 & sleep 915 & wait' &",
  "sleep 1; echo started",
].join("\n");

function inShell(line: string, about: string, output: string): Step[] {
  return [use(command(line, about, output)), shells((all) => all.run(line))];
}

const started: Step[] = [
  use(command("cargo test --workspace", "Run every test", "Running in the background.")),
  shells((all) =>
    all.begin(
      { id: "task-1", kind: "command", name: "Run every test", command: "cargo test --workspace" },
      "sleep 901",
    ),
  ),
  use(command(WATCHED, "Watch the build log", "Watching.")),
  shells((all) =>
    all.begin(
      {
        id: "task-2",
        kind: "monitor",
        name: "Errors in the build log",
        command: WATCHED,
        longestMs: 30 * MINUTES_MS,
      },
      "sleep 902",
    ),
  ),
  shells((all) =>
    all.begin(
      {
        id: "task-3",
        kind: "monitor",
        name: "Messages of the preview server",
        command: "ws://localhost:4173/events",
        agent: "Look at the preview",
        longestMs: 5 * MINUTES_MS,
      },
      "sleep 905",
    ),
  ),
];

export const behind: Scenario[] = [
  {
    name: "behind",
    about: "A command, two monitors and a process that left its command run on",
    steps: [
      say("I start the tests, watch the log and take the pictures."),
      ...started,
      ...inShell(`(${PICTURES}) &\nsleep 1; echo started`, "Take the pictures", "started"),
      say("All of it runs on while I wait for you."),
    ],
  },
  {
    name: "behind-detached",
    about: "Processes that left their command in every way",
    steps: [
      ...inShell(DETACHED, "Start five processes and let go of them", "started"),
      ...inShell(SERVER, "Start a server and let go of it", "started"),
      say("Every one of them runs on."),
    ],
  },
  {
    name: "behind-ending",
    about: "A command, a monitor and a process that end, and one that fails",
    steps: [
      shells((all) => {
        all.begin({ id: "ends-1", kind: "command", name: "Build", command: "sleep 2" });
        all.begin({ id: "ends-2", kind: "command", name: "Test", command: "sleep 3; exit 1" });
        all.begin({ id: "ends-3", kind: "monitor", name: "Watch", command: "sleep 4" });
      }),
      ...inShell("sleep 6 &", "Let go of a process", ""),
      say("They end one after the other."),
    ],
  },
];
