import type { Scene } from "../../../../tools/snapshot";
import { type Kept, type Shown, scene } from "./together";

const CAN_TAKE_STEPS = process.platform !== "win32";
const SMALLEST = "480x360";

const ONE: Kept = {
  threads: [
    { id: 1, used: { minutes: 3 }, title: "Plan the release" },
    { id: 2, used: { hours: 4 }, title: "Fix the login page" },
  ],
};

const STATES = { kept: ONE, message: "sub-agents-states" };
const ASKS = { kept: ONE, message: "sub-agents-asks" };

const openNamed = (name: string) => `press pressable "Open the sub-agent “${name}”"`;

const EXPORTER =
  'sub-agent "Find the exporter, working, 2 hours 5 minutes, Context: 31,207 tokens"';

const OPEN = `press ${EXPORTER}`;
const OPEN_ASKING = openNamed("Find the exporter");
const SHOW_CARD = "key cmd-shift-b";
const ANSWER = 'press pressable "Waiting for your permission. Answer it in the thread."';

function both(shown: Shown): Shown[] {
  return [shown, { ...shown, name: `${shown.name}-dark`, isDark: true }];
}

const SHOWN: Shown[] = [
  { name: "details-sub-agents", ...STATES },
  { name: "details-sub-agents-dark", ...STATES, isDark: true },
  { name: "details-sub-agents-many", kept: ONE, message: "sub-agents-many" },
  ...both({ name: "sub-agent-hover", ...STATES, steps: [`hover ${EXPORTER}`] }),
  ...both({ name: "sub-agent-open", ...STATES, steps: [OPEN] }),
  ...both({ name: "sub-agent-task", ...STATES, steps: [OPEN, "key home"] }),
  {
    name: "sub-agent-failed",
    ...STATES,
    steps: [openNamed("Run the tests of the exporter")],
  },
  {
    name: "sub-agent-stopped",
    ...STATES,
    steps: [openNamed("Write the notes of the release")],
  },
  ...both({ name: "sub-agent-asks", ...ASKS, steps: [OPEN_ASKING] }),
  { name: "sub-agent-answer", ...ASKS, steps: [OPEN_ASKING, ANSWER] },
  { name: "sub-agent-back", ...STATES, steps: [OPEN, "key escape"] },
  ...both({ name: "sub-agent-small", ...STATES, steps: [SHOW_CARD, OPEN], size: SMALLEST }),
  {
    name: "sub-agent-asks-small",
    ...ASKS,
    steps: [SHOW_CARD, OPEN_ASKING],
    size: SMALLEST,
  },
];

export const detailsScenes: Scene[] = SHOWN.filter(({ steps }) => CAN_TAKE_STEPS || !steps).map(
  scene,
);
