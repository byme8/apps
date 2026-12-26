import type { Scene } from "../../../../tools/snapshot";
import type { Sender } from "./seed";
import { type Kept, type Shown, scene } from "./together";

type Thread = Kept["threads"][number];

const CAN_TAKE_STEPS = process.platform !== "win32";
const WHOLE_LIST = "1300x1100";
const WHOLE_ANSWER = "1300x2900";

const PLAN: Thread = { id: 1, used: { minutes: 3 }, title: "Plan the release" };
const LOGIN: Thread = { id: 2, used: { hours: 4 }, title: "Fix the login page" };
const PLANNER: Sender = { thread: PLAN.id, title: PLAN.title };

const EXPORTER: Thread = {
  id: 3,
  used: { minutes: 2 },
  title: "Exporter",
  parent: PLAN.id,
  creator: PLANNER,
};

const REPORT = { text: "Done, 3 files", from: { thread: EXPORTER.id, title: EXPORTER.title } };

const TWO: Kept = { threads: [PLAN, LOGIN] };

const HALTED: Kept = {
  threads: [
    { ...PLAN, halted: true, unsent: { text: "Now write the notes", queue: [REPORT] } },
    EXPORTER,
    LOGIN,
  ],
};

const BEHIND: Kept = {
  threads: [
    { ...PLAN, unsent: { queue: [{ text: "Then run the tests again" }, REPORT] } },
    EXPORTER,
    LOGIN,
  ],
};

const ASKED: Kept = { threads: [PLAN, LOGIN], open: LOGIN.id };

const WOKEN = { kept: TWO, message: "start-answering", size: WHOLE_ANSWER };

const AWAY = 'hover text field "Message" = ""';

const WRITE_FROM_PLAN = [
  'press thread "Plan the release, Fake agent"',
  'press text field "Message" = ""',
  "type write-other",
  "key enter",
  'press thread "Fix the login page, Fake agent, Waiting for you"',
  AWAY,
];

const SHOWN: Shown[] = [
  { name: "messages-woken", ...WOKEN },
  { name: "messages-woken-dark", ...WOKEN, isDark: true },
  {
    name: "messages-wrote",
    kept: TWO,
    message: "start-answering",
    steps: ['press thread "Exporter, Fake agent, Finished"', AWAY],
  },
  { name: "messages-halted", kept: HALTED },
  { name: "messages-halted-dark", kept: HALTED, isDark: true },
  { name: "messages-behind", kept: BEHIND },
  { name: "messages-asked", kept: ASKED, message: "permissions", steps: WRITE_FROM_PLAN },
  {
    name: "messages-list",
    kept: { ...HALTED, open: LOGIN.id },
    message: "list-threads",
    steps: ['press pressable "List the threads"'],
    size: WHOLE_LIST,
  },
  { name: "messages-read", kept: TWO, message: "read-other" },
  {
    name: "messages-wrong",
    kept: TWO,
    message: "write-wrong",
    steps: ['press pressable "Write to thread 99"'],
  },
  { name: "messages-sub-agents", kept: TWO, message: "sub-agents real" },
];

export const messageScenes: Scene[] = SHOWN.filter(({ steps }) => CAN_TAKE_STEPS || !steps).map(
  scene,
);
