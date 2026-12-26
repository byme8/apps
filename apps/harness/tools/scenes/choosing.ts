import type { Scene } from "../../../../tools/snapshot";
import { type Kept, type Shown, WHOLE_REPLY, scene } from "./together";

type Thread = Kept["threads"][number];

const CAN_TAKE_STEPS = process.platform !== "win32";
const OTHER_FOLDER = "/tmp/harness-demo-other";

const PLAN: Thread = {
  id: 1,
  used: { minutes: 3 },
  title: "Plan the release",
  picks: { fake: { mode: "bypassPermissions" } },
};

const LOGIN: Thread = { id: 2, used: { hours: 4 }, title: "Fix the login page" };
const TWO: Kept = { threads: [PLAN, LOGIN] };
const TWO_FOLDERS: Kept = { threads: [PLAN, { ...LOGIN, folder: OTHER_FOLDER }] };

const RELEASE = { id: 8, name: "Release" };
const LATER = { id: 9, name: "Later" };

const GROUPED: Kept = {
  groups: [RELEASE, LATER],
  threads: [
    { ...PLAN, group: RELEASE.id },
    LOGIN,
    { id: 3, used: { hours: 5 }, title: "Exporter", parent: LOGIN.id },
    { id: 4, used: { hours: 21 }, title: "Compare the totals" },
  ],
};

const OPEN_STARTED = 'press pressable "Started “Exporter”"';
const OPEN_OPTIONS = 'press select "Second Small"';
const OPEN_AGENTS = 'press pressable "List the agents"';
const OPEN_REFUSED = 'press pressable "Start a thread “Exporter”"';
const OPEN_NOTHING = 'press pressable "Stop thread 2"';

const OTHER = {
  kept: TWO,
  message: "start-other",
  steps: [OPEN_STARTED, OPEN_OPTIONS],
  hasSecond: true,
};

const ORGANISED = {
  kept: GROUPED,
  message: "organise",
  steps: ['press pressable "Used 2 tools"', 'press pressable "Move 3 threads to “checkout”"'],
};

const IN_AUTO: Kept = { threads: [{ ...PLAN, picks: { fake: { mode: "auto" } } }, LOGIN] };

const WITHOUT_AUTO = {
  message: "start-small",
  steps: [OPEN_STARTED, 'press select "Fake Small"'],
  size: WHOLE_REPLY,
};

function startingIn(mode: string): Omit<Shown, "name"> {
  return { ...WITHOUT_AUTO, kept: { ...IN_AUTO, defaultModes: { fake: mode } } };
}

const STOPPED = { kept: TWO, message: "start-stop real" };

const SHOWN: Shown[] = [
  { name: "choose-other", ...OTHER },
  { name: "choose-other-dark", ...OTHER, isDark: true },
  { name: "choose-model", kept: TWO, message: "start-small", steps: [OPEN_STARTED] },
  {
    name: "choose-elsewhere",
    kept: TWO_FOLDERS,
    message: "start-elsewhere",
    steps: [OPEN_STARTED],
  },
  { name: "choose-default", ...startingIn("bypassPermissions") },
  { name: "choose-default-dark", ...startingIn("bypassPermissions"), isDark: true },
  { name: "choose-default-none", ...WITHOUT_AUTO, kept: IN_AUTO },
  { name: "choose-default-lacks", ...startingIn("auto") },
  { name: "choose-stopped", ...STOPPED },
  { name: "choose-stopped-dark", ...STOPPED, isDark: true },
  { name: "choose-stopped-thread", ...STOPPED, steps: [OPEN_STARTED] },
  {
    name: "choose-agents",
    kept: TWO_FOLDERS,
    message: "list-agents",
    steps: [OPEN_AGENTS],
    hasSecond: true,
  },
  { name: "choose-wrong", kept: TWO, message: "start-wrong-model", steps: [OPEN_REFUSED] },
  { name: "choose-nothing", kept: TWO, message: "stop-other", steps: [OPEN_NOTHING] },
  { name: "organise", ...ORGANISED },
  { name: "organise-dark", ...ORGANISED, isDark: true },
  {
    name: "organise-wrong",
    kept: GROUPED,
    message: "organise-wrong",
    steps: ['press pressable "Move 3 threads to “Release”"'],
  },
  {
    name: "organise-circle",
    kept: GROUPED,
    message: "organise-circle",
    steps: ['press pressable "Move 2 threads under thread 3"'],
  },
  { name: "start-in-group", kept: GROUPED, message: "start-in-group" },
];

export const choosingScenes: Scene[] = SHOWN.filter(({ steps }) => CAN_TAKE_STEPS || !steps).map(
  scene,
);
