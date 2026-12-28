import { config } from "../../cargo-args";
import { environment, type Room } from "../app";
import { readLines } from "./words/lines";
import { until } from "./threads";

const LONGEST_ANSWER_MS = 3_000;
const LONGEST_LEAVE_MS = 20_000;
const FIELD = `document.querySelector('textarea[aria-label="Message"]')`;

export type Hidden = {
  pid: number;
  ended: Promise<number>;
  order: (line: string) => void;
  hear: (start: string) => Promise<string>;
  ask: (script: string) => Promise<string>;
  untilTrue: (script: string) => Promise<void>;
  type: (text: string) => Promise<void>;
};

function speakTo(app: ReturnType<typeof spawnHidden>): Hidden {
  const { hear } = readLines(app.stdout);
  let asked = 0;

  const order = (line: string): void => {
    app.stdin.write(`${line}\n`);
    app.stdin.flush();
  };

  const ask = async (script: string): Promise<string> => {
    asked += 1;

    const start = `eval "${asked} `;

    order(`eval "${asked} " + String((${script.replaceAll("\n", " ")}))`);

    return JSON.parse(`"${await hear(start, LONGEST_ANSWER_MS)}`) as string;
  };

  const untilTrue = (script: string): Promise<void> => {
    return until(
      () =>
        ask(script).then(
          (said) => said === "true",
          () => false,
        ),
      script,
    );
  };

  const type = async (text: string): Promise<void> => {
    await untilTrue(`!!${FIELD} && !${FIELD}.disabled`);
    await ask(`(${FIELD}.focus(), document.execCommand("insertText", false, "${text}"))`);
  };

  return { pid: app.pid, ended: app.exited, order, hear, ask, untilTrue, type };
}

function spawnHidden(room: Room) {
  const args = ["--fake", "--no-console", "--hidden", "--folder", room.folder];

  return Bun.spawn([config.exe, ...args], {
    stdin: "pipe",
    stdout: "pipe",
    stderr: "ignore",
    env: environment({}, room),
  });
}

export async function inHidden(
  room: Room,
  play: (app: Hidden) => Promise<string[]>,
): Promise<string[]> {
  const app = spawnHidden(room);
  const late = setTimeout(() => app.kill("SIGKILL"), 120_000);

  try {
    return await play(speakTo(app));
  } finally {
    clearTimeout(late);
    app.stdin.end();

    const last = setTimeout(() => app.kill("SIGKILL"), LONGEST_LEAVE_MS);

    await app.exited;
    clearTimeout(last);
  }
}

export function fieldText(app: Hidden): Promise<string> {
  return app.ask(`${FIELD}?.value ?? ""`);
}
