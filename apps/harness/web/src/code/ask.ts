import type { Answer, Asked } from "./spans";

type Heard = (lines: Answer["lines"]) => void;

const waiting = new Map<number, Heard>();
let worker: Worker | null | undefined;
let asked = 0;

function giveUp(why: unknown): void {
  console.error("code stays in one colour", why);
  worker = null;

  const left = [...waiting.values()];

  waiting.clear();
  left.forEach((heard) => heard(undefined));
}

function start(): Worker | null {
  try {
    const started = new Worker(new URL("./colour.worker.ts", import.meta.url), { type: "module" });

    started.addEventListener("error", ({ message }) => giveUp(message));

    started.addEventListener("message", ({ data: { id, lines } }: MessageEvent<Answer>) => {
      const heard = waiting.get(id);

      waiting.delete(id);
      heard?.(lines);
    });

    return started;
  } catch (error) {
    giveUp(error);

    return null;
  }
}

export function askForColours(text: string, language: string, heard: Heard): void {
  worker = worker === undefined ? start() : worker;

  if (!worker) {
    heard(undefined);

    return;
  }

  asked += 1;
  waiting.set(asked, heard);
  worker.postMessage({ id: asked, text, language } satisfies Asked);
}
