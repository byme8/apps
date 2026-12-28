import { setImmediate as yielded } from "node:timers/promises";

import type { Stage } from "../session/stage";

const SENTENCES = [
  "The row is measured before it is drawn.",
  "`measure` is called once for each row and keeps its height.",
  "The height changes when the window becomes narrower, so it is **measured again** then.",
];

const BETWEEN_YIELDS = 100;

export async function emitLongHistory(stage: Stage, messages: number): Promise<void> {
  for (let at = 1; at <= messages; at += 1) {
    const sentence = SENTENCES[at % SENTENCES.length] ?? "";

    stage.sink({
      event: "text",
      data: { messageId: stage.nextId(), text: `**Answer ${at}**\n\n${sentence}` },
    });

    stage.sink({
      event: "tool",
      data: { id: stage.nextId(), title: `Read row ${at}`, kind: "read", status: "completed" },
    });

    if (at % BETWEEN_YIELDS === 0) {
      await yielded();
    }
  }
}
