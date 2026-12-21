import type { Pace } from "./pace";
import type { Stage } from "./stage";

const PART_MS = 40;

type Said = { event: "text" | "thought"; text: string };

export async function stream(stage: Stage, pace: Pace, { event, text }: Said): Promise<void> {
  await pace.step();

  const messageId = stage.nextId();

  for (const part of pace.partsOf(text)) {
    stage.sink({ event, data: { messageId, text: part } });
    await pace.pause(PART_MS);
  }
}
