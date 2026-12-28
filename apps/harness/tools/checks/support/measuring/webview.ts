import { makeRoom, removeRoom } from "../../app";
import { type Hidden, inHidden } from "../hidden";
import { memoryOf, processesNow, viewsSince } from "../memory";
import { until } from "../threads";
import type { Line } from "./marks";

const LIMIT_MB = 500;
const ENTRIES = 2_000;
const TURNS_IN_AN_HOUR = 90;
const REPLIES_IN_A_TURN = 200;
const REST_MS = 5_000;
const SEND = `document.querySelector('button[aria-label="Send"]')`;
const IS_IDLE = `!document.querySelector('button[aria-label="Stop"]')`;

const LAST = `Math.max(0, ...[...document.querySelectorAll("[data-entry]")]
  .map((entry) => Number(entry.dataset.entry)))`;

async function play(app: Hidden, scenario: string, entries: number): Promise<void> {
  const before = Number(await app.ask(LAST));

  await app.type(scenario);
  await app.untilTrue(`!!${SEND} && !${SEND}.disabled`);
  await app.ask(`${SEND}.click()`);
  await until(async () => Number(await app.ask(LAST)) >= before + entries, scenario);
  await app.untilTrue(IS_IDLE);
}

async function anHour(app: Hidden): Promise<string> {
  const start = Date.now();

  for (let turn = 0; turn < TURNS_IN_AN_HOUR; turn += 1) {
    await play(app, "long fast", REPLIES_IN_A_TURN);
  }

  const seconds = Math.round((Date.now() - start) / 1_000);

  return `${TURNS_IN_AN_HOUR} turns, ${await app.ask(LAST)} entries, in ${seconds} s`;
}

export async function memoryInTheWindow(): Promise<Line[]> {
  const room = makeRoom();
  const before = processesNow();
  const lines: Line[] = [];

  try {
    await inHidden(room, async (app) => {
      await app.untilTrue(`!!document.querySelector('textarea[aria-label="Message"]')`);

      const views = viewsSince(before);

      const note = (what: string): void => {
        const { real, charged } = memoryOf(app.pid, views);
        const found = `${charged} MB as Activity Monitor counts, ${real} MB resident`;

        lines.push({
          what: `memory ${what}`,
          limit: `${LIMIT_MB} MB`,
          found,
          isMet: charged <= LIMIT_MB,
        });
      };

      await play(app, "history-tools", ENTRIES);
      note("right after 2,002 entries came");
      await Bun.sleep(REST_MS);
      note("5 s later");
      note(`right after ${await anHour(app)}`);
      await Bun.sleep(REST_MS);
      note("5 s later");

      return [];
    });
  } finally {
    removeRoom(room);
  }

  return lines;
}
