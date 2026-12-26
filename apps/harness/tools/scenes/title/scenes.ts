import type { Scene } from "../../../../../tools/snapshot";
import type { Sender } from "../seed";
import { type Kept, type Shown, scene } from "../together";

type Thread = Kept["threads"][number];

const CAN_TAKE_STEPS = process.platform !== "win32";
const SHOP = "/tmp/harness-shop";
const SMALLEST = "480x360";

const LOGIN: Thread = {
  id: 1,
  used: { minutes: 3 },
  title: "Fix the login page",
  has_given_title: true,
};

const PLAN: Thread = { id: 2, used: { hours: 4 }, title: "Plan the release" };
const PRICES: Thread = { id: 3, used: { hours: 6 }, title: "Round the prices", folder: SHOP };

const ROWS: Thread = {
  id: 4,
  used: { minutes: 8 },
  title: "Measure the rows again after the change of the font",
};

const DRAFT: Thread = {
  id: 5,
  used: { minutes: 1 },
  title: "",
  folder: SHOP,
  unsent: { text: "Which prices are rounded twice?" },
  started: false,
};

const EXPORTER: Thread = { id: 6, used: { minutes: 20 }, title: "CSV exporter" };
const AS_IT_WAS: Sender = { thread: EXPORTER.id, title: "Exporter" };

const COLUMNS: Thread = {
  id: 7,
  used: { minutes: 5 },
  title: "Check the columns",
  creator: AS_IT_WAS,
  unsent: { queue: [{ text: "Round the widths too", from: AS_IT_WAS }] },
};

const THREE: Kept = { threads: [LOGIN, PLAN, PRICES], open: LOGIN.id };
const WITH_DRAFT: Kept = { threads: [LOGIN, PLAN, PRICES, DRAFT], open: DRAFT.id };

const WITH_SETTLED: Kept = {
  threads: [{ ...LOGIN, aside: true }, PLAN, PRICES],
  open: LOGIN.id,
};

const SENT: Kept = { threads: [COLUMNS, EXPORTER, PLAN], open: COLUMNS.id };

const SAME_FOLDERS: Kept = {
  threads: [
    { ...LOGIN, folder: "/tmp/harness-demo/app" },
    { ...PRICES, folder: "/tmp/harness-shop/app" },
  ],
  open: LOGIN.id,
};

const LONG: Kept = { threads: [ROWS, PLAN], open: ROWS.id };

const titleOf = (title: string) => `pressable "Actions for “${title}”"`;
const TITLE = titleOf(LOGIN.title);
const OPEN_MENU = [`press ${TITLE}`];
const TO_RENAME = ["key down", "key down", "key enter"];
const RENAME = [...OPEN_MENU, ...TO_RENAME];
const LONG_MENU = [`press ${titleOf(ROWS.title)}`];
const ONLY_SHOP = ['press icon button "U+E268"', "type shop", "key enter", "key escape"];

function both(shown: Shown): Shown[] {
  return [shown, { ...shown, name: `${shown.name}-dark`, isDark: true }];
}

const SHOWN: Shown[] = [
  ...both({ name: "title", kept: THREE }),
  ...both({ name: "title-hover", kept: THREE, steps: [`hover ${TITLE}`] }),
  ...both({ name: "title-menu", kept: THREE, steps: OPEN_MENU }),
  ...both({ name: "title-rename", kept: THREE, steps: RENAME }),
  {
    name: "title-rename-empty",
    kept: THREE,
    steps: [...RENAME, "key backspace", "key enter"],
  },
  { name: "title-renamed", kept: THREE, steps: [...RENAME, "type Login", "key enter"] },
  {
    name: "title-draft-menu",
    kept: WITH_DRAFT,
    steps: [`press ${titleOf("New thread")}`],
  },
  { name: "title-settled-menu", kept: WITH_SETTLED, steps: OPEN_MENU },
  { name: "title-filtered-menu", kept: THREE, steps: [...ONLY_SHOP, ...OPEN_MENU] },
  { name: "title-sender", kept: SENT },
  { name: "title-same-folders", kept: SAME_FOLDERS },
  ...both({ name: "title-smallest", kept: LONG, size: SMALLEST }),
  { name: "title-menu-smallest", kept: LONG, steps: LONG_MENU, size: SMALLEST },
  {
    name: "title-rename-smallest",
    kept: LONG,
    steps: [...LONG_MENU, ...TO_RENAME],
    size: SMALLEST,
  },
];

export const titleScenes: Scene[] = SHOWN.filter(({ steps }) => CAN_TAKE_STEPS || !steps).map(
  scene,
);
