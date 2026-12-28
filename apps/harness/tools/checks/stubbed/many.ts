import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import {
  differs,
  goTo,
  type Played,
  playStubbed,
  rowNamed,
  SMALLEST,
  stateOf,
  turn,
} from "../support/together/acting";
import type { Core } from "../support/together/core";
import type { State } from "../support/together/listed";

const THREADS = 1_000;
const GROUPS = 10;
const FRAME_MS = 16;
const LONGEST_FRAME_MS = 50;
const LONGEST_START_MS = 120;
const LONGEST_LETTER_MS = 100;
const NEW = 9_000;

function many(): State {
  const groups = Array.from({ length: GROUPS }, (_, at) => {
    return { id: at + 1, name: `Group ${at + 1}`, notes: "" };
  });

  const threads = Array.from({ length: THREADS }, (_, at) => {
    const id = at + 1;

    return {
      id,
      title: `Row ${id}`,
      group: at < THREADS / 2 ? (Math.floor(at / 25) % GROUPS) + 1 : null,
      parent: at % 5 === 0 ? null : id - 1,
    };
  });

  return stateOf(threads, { groups });
}

function watchFrames(): void {
  const watched = window as unknown as { longest: number; frames: number };
  let last = performance.now();

  watched.longest = 0;
  watched.frames = 0;

  const look = (now: number): void => {
    watched.longest = Math.max(watched.longest, now - last);
    watched.frames += 1;
    last = now;
    requestAnimationFrame(look);
  };

  requestAnimationFrame(look);
}

type Watched = { what: string; most?: number; act: () => Promise<void> };

async function framesOf(page: Page, watched: Watched): Promise<string[]> {
  const { what, most = LONGEST_FRAME_MS, act } = watched;

  await page.evaluate(() => {
    Object.assign(window, { longest: 0, frames: 0 });
  });

  await act();

  const { longest, frames } = await page.evaluate(() => {
    const seen = window as unknown as { longest: number; frames: number };

    return { longest: seen.longest, frames: seen.frames };
  });

  if (process.env.HARNESS_CHECK_TIMES) {
    console.log(`${what}: ${frames} frames, the longest took ${longest.toFixed(0)} ms`);
  }

  return longest <= most ? [] : [`${what}: a frame took ${longest.toFixed(0)} ms`];
}

async function wheel(page: Page): Promise<void> {
  for (let turned = 0; turned < 40; turned += 1) {
    await page.mouse.wheel(0, 200);
    await page.waitForTimeout(FRAME_MS);
  }
}

async function smooth(page: Page): Promise<string[]> {
  await page.evaluate(watchFrames);

  const tree = page.getByRole("tree");
  const box = await tree.boundingBox();

  if (!box) {
    return ["no list"];
  }

  await page.mouse.move(box.x + 60, box.y + 60);

  const start = async (): Promise<void> => {
    await page.mouse.down();
    await page.mouse.move(box.x + 70, box.y + 70);
    await turn(page);
  };

  const move = async (): Promise<void> => {
    for (let moved = 0; moved < 60; moved += 1) {
      await page.mouse.move(box.x + 70, box.y + 80 + ((moved * 9) % (box.height - 160)));
      await page.waitForTimeout(FRAME_MS);
    }
  };

  const faults = [
    ...(await framesOf(page, { what: "scrolling", act: () => wheel(page) })),
    ...(await framesOf(page, { what: "starting a drag", most: LONGEST_START_MS, act: start })),
    ...(await framesOf(page, { what: "dragging", act: move })),
  ];

  await page.keyboard.press("Escape");
  await page.mouse.up();

  return faults;
}

async function letters(page: Page): Promise<string[]> {
  await page.getByLabel("Search threads").click();

  const times: number[] = [];

  for (const [letter, typed] of [
    ["4", "4"],
    ["9", "49"],
  ] as const) {
    const start = performance.now();

    await page.keyboard.press(letter);

    await page.waitForFunction((wanted) => {
      const rows = [...document.querySelectorAll('[data-row^="t:"]')];

      return rows.length > 0 && rows.every(({ textContent }) => textContent.includes(wanted));
    }, typed);

    times.push(performance.now() - start);
  }

  const longest = Math.max(...times);

  if (process.env.HARNESS_CHECK_TIMES) {
    console.log(`letters: ${times.map((time) => time.toFixed(0)).join(", ")} ms`);
  }

  return longest <= LONGEST_LETTER_MS ? [] : [`a letter took ${longest.toFixed(0)} ms`];
}

async function firstShown(page: Page): Promise<{ key: string; top: number }> {
  return page.getByRole("tree").evaluate((tree) => {
    const start = tree.getBoundingClientRect().top;
    const rows = [...tree.querySelectorAll<HTMLElement>("[data-row]")];
    const row = rows.find((one) => one.getBoundingClientRect().bottom > start + 1);

    return { key: row?.dataset.row ?? "", top: (row?.getBoundingClientRect().top ?? 0) - start };
  });
}

type Changes = Record<string, (core: Core, first: number) => void>;

const CHANGES: Changes = {
  "threads come above": ({ state }) => {
    const [one] = state.threads;

    for (let more = 0; one && more < 3; more += 1) {
      state.threads.unshift({ ...one, id: NEW + more, title: `New ${more}`, parent: null });
    }
  },
  "a thread above goes": ({ state }) => {
    state.threads = state.threads.filter(({ id }) => id !== 5);
  },
  "a tree above is folded": ({ state }) => {
    state.threads = state.threads.map((one) => (one.id === 6 ? { ...one, isFolded: true } : one));
  },
  "a group above is closed": ({ state }) => {
    state.closed = ["g:1"];
  },
  "threads below go": ({ state }) => {
    state.threads = state.threads.slice(0, THREADS - 20);
  },
};

async function stays(page: Page, core: Core, isInList = false): Promise<string[]> {
  const faults: string[] = [];
  const scroll = page.getByRole("tree");

  if (isInList) {
    await goTo(page, "Row 1");
  }

  await scroll.evaluate((tree) => (tree.scrollTop = 3_333));
  await turn(page);

  for (const [name, change] of Object.entries(CHANGES)) {
    const before = await firstShown(page);

    change(core, Number(before.key.slice(2)));
    core.tellList();
    await turn(page);

    const after = await firstShown(page);
    const isSame = after.key === before.key && Math.abs(after.top - before.top) <= 1;

    faults.push(...(isSame ? [] : differs(name, after, before)));
  }

  return faults;
}

async function staysOver(page: Page, core: Core): Promise<string[]> {
  await page.getByRole("button", { name: "Threads", exact: true }).click();
  await rowNamed(page, "Row 1").waitFor();

  return stays(page, core, true);
}

const CASES: Played[] = [
  { name: "1,000 threads", state: many(), play: smooth },
  { name: "a search in 1,000 threads", state: many(), play: letters },
  { name: "the list keeps its place", state: many(), play: (page, core) => stays(page, core) },
  { name: "the list with the focus", state: many(), play: (page, core) => stays(page, core, true) },
  { name: "the smallest window", state: many(), look: SMALLEST, play: staysOver },
];

export function check(browser: Browser): Promise<string[]> {
  return playStubbed(browser, CASES);
}
