import { isObject } from "./calls";
import { log } from "./log";
import type { Outgoing, ToolPatch } from "./protocol";
import { startOf } from "./text";
import type { RunPatch } from "./workers/types";

const MAX_FRAME_BYTES = 12 * 1024 * 1024;
const ENVELOPE_BYTES = 4 * 1024;
const SHORTEST_TEXT = 1024;
const TEXT_LIMITS = [1024 * 1024, 256 * 1024, 16 * 1024, SHORTEST_TEXT];

const TOO_LARGE = "The agent server had an answer that was too large to send.";
const CONTENT_TOO_LARGE = "The content was too large to show.";

const NOT_ASKED =
  "The agent asked for something that was too large to show. " +
  "Press Retry to start a new conversation.";

function cut(value: string, limit: number): string {
  if (value.length <= limit) {
    return value;
  }

  const start = startOf(value, limit);
  const left = value.length - start.length;

  return `${start}\n\n[Cut here: ${left} more characters are not shown.]`;
}

function largeDiff(part: unknown, limit: number): string | undefined {
  if (!isObject(part) || part.kind !== "diff" || !isObject(part.value)) {
    return undefined;
  }

  const { path, old, new: changed } = part.value;
  const length = String(old ?? "").length + String(changed).length;

  return length > limit ? `The change to ${path} was too large to show.` : undefined;
}

function encoded(message: unknown, limit = Infinity): string {
  return JSON.stringify(message, (key, part: unknown) => {
    if (key === "images" && Array.isArray(part) && limit !== Infinity) {
      return undefined;
    }

    if (typeof part === "string") {
      return cut(part.toWellFormed(), limit);
    }

    const instead = largeDiff(part, limit);

    return instead === undefined ? part : { kind: "text", value: instead };
  });
}

function isShort(frame: string, envelope = 0): boolean {
  return Buffer.byteLength(frame) + envelope <= MAX_FRAME_BYTES;
}

export function fits(data: unknown): boolean {
  return isShort(encoded(data), ENVELOPE_BYTES);
}

function shortened(message: Outgoing): string | undefined {
  for (const limit of TEXT_LIMITS) {
    const frame = encoded(message, limit);

    if (isShort(frame)) {
      return frame;
    }
  }

  return undefined;
}

function withoutSteps({ events = [], ...run }: RunPatch): RunPatch {
  return { ...run, events: events.filter(({ type }) => type === "end") };
}

function withoutContent({ id, title, kind, status, run }: ToolPatch): ToolPatch {
  return {
    id,
    ...(title === undefined ? {} : { title }),
    ...(kind ? { kind } : {}),
    ...(status ? { status } : {}),
    ...(run ? { run: withoutSteps(run) } : {}),
    content: [{ kind: "text", value: CONTENT_TOO_LARGE }],
  };
}

function unsendable(message: Outgoing): string | undefined {
  if ("id" in message) {
    return encoded({ id: message.id, error: { code: "agent", message: TOO_LARGE } });
  }

  log(`an event ${message.event} was too large to send`);

  if (message.event === "tool") {
    return encoded({ ...message, data: withoutContent(message.data) }, SHORTEST_TEXT);
  }

  if (message.event === "subAgentStep" && message.data.step.event === "tool") {
    const step = { event: "tool", data: withoutContent(message.data.step.data) };

    return encoded({ ...message, data: { ...message.data, step } }, SHORTEST_TEXT);
  }

  if (message.event !== "permission" && message.event !== "question") {
    return undefined;
  }

  const data = { kind: "agent", message: NOT_ASKED, detail: "", sessionEnded: true };

  return encoded({ thread: message.thread, event: "failed", data });
}

export function frameOf(message: Outgoing): string | undefined {
  const whole = encoded(message);

  if (isShort(whole)) {
    return whole;
  }

  const isRequest = "event" in message && ["permission", "question"].includes(message.event);

  return (isRequest ? undefined : shortened(message)) ?? unsendable(message);
}
