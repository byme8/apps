import { setTimeout as sleep } from "node:timers/promises";

import { type CodexRoom, withCodex } from "./room";

const LONGER_THAN_A_WAKE_MS = 250;
const WAKE = "runEnded";

export type Wake = { kind: string; run?: string; name: string; report: string };

export function inBackground(body: (room: CodexRoom) => Promise<void>): Promise<void> {
  return withCodex(body, { hurried: true });
}

export function command(id: string, more: object = {}): object {
  const common = {
    type: "commandExecution",
    id,
    command: `./${id}`,
    cwd: "/",
    processId: `p-${id}`,
  };

  return { ...common, status: "inProgress", ...more };
}

export function starts({ codex }: CodexRoom, ...ids: string[]): void {
  for (const id of ids) {
    codex.item(command(id), false);
  }
}

export function ends({ codex }: CodexRoom, ...ids: string[]): void {
  for (const id of ids) {
    const end = { status: "completed", exitCode: 0, aggregatedOutput: `${id} is ready` };

    codex.item(command(id, end));
  }
}

export async function leaveRunning(room: CodexRoom, ...ids: string[]): Promise<void> {
  await room.say();
  starts(room, ...ids);
  room.codex.endTurn();
  await room.next("turnEnded");
}

export async function wake(room: CodexRoom): Promise<Wake> {
  const { call, what } = await room.next("harnessCall");

  await room.call("called", { call, text: "Told.", failed: false });

  return what as Wake;
}

export async function wakesAfterAWhile(room: CodexRoom): Promise<Wake[]> {
  await room.settled();
  await sleep(LONGER_THAN_A_WAKE_MS);

  const calls = room.all("harnessCall").map(({ what }) => what as Wake);

  return calls.filter(({ kind }) => kind === WAKE);
}

export async function saidWith(room: CodexRoom, text: string): Promise<string> {
  const at = room.codex.requests("turn/start").length;

  await room.say(text);

  const { input } = await room.codex.request("turn/start", at);

  return (input as { text?: string }[]).map((part) => part.text ?? "").join("\n");
}

export function respond({ codex }: CodexRoom, times = 1): void {
  for (let time = 0; time < times; time += 1) {
    codex.tell("thread/tokenUsage/updated", {
      tokenUsage: { last: { totalTokens: 100 + time }, modelContextWindow: 1000 },
    });
  }
}
