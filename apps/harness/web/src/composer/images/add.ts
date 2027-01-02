import { create } from "zustand";

import { boxOf, threadOf, useBoxThread } from "../../link/box";
import { carrier } from "../../link/carrier";
import { intend, useSeen } from "../../link/store";
import type { Intent } from "../../link/types";

type Picture = { thread: number; number: number; file: File };
type Failed = { thread: number; why: string } | null;

const MOST_READ = 64 * 1024 * 1024 + 1;

const useFailed = create<{ failed: Failed }>()(() => ({ failed: null }));
const last = new Map<number, number>();
let sent = Promise.resolve();

function numberIn(thread: number, settled: number): number {
  const number = Math.max(last.get(thread) ?? 0, settled) + 1;

  last.set(thread, number);

  return number;
}

function sentence(problem: unknown): string {
  const why = problem instanceof Error ? problem.message : String(problem);

  return `The image could not be added. ${why}`;
}

async function send({ thread, number, file }: Picture): Promise<void> {
  try {
    const bytes = await file.slice(0, MOST_READ).arrayBuffer();

    await carrier.upload({ thread, number, bytes });
  } catch (problem) {
    useFailed.setState({ failed: { thread, why: sentence(problem) } });
    intend({ kind: "compose", thread, act: { kind: "giveUpUpload", number } });
  }
}

function announced(thread: number, settled: number, file: File): Picture {
  const number = numberIn(thread, settled);

  intend({ kind: "compose", thread, act: { kind: "upload", number } });

  return { thread, number, file };
}

export function addPictures(files: readonly File[]): Promise<void> {
  const seen = useSeen.getState();
  const thread = threadOf(seen);

  if (thread !== null) {
    const { messageBox } = boxOf(seen);
    const pictures = files.map((file) => announced(thread, messageBox.settled, file));

    forgetFailed();

    for (const picture of pictures) {
      sent = sent.then(() => send(picture));
    }
  }

  return sent;
}

export function forgetFailed(): void {
  useFailed.setState({ failed: null });
}

export function forgetWhenSent({ kind }: Intent): void {
  if (kind === "send") {
    forgetFailed();
  }
}

export function useFailure(): string | null {
  const thread = useBoxThread();

  return useFailed(({ failed }) => (failed?.thread === thread ? (failed?.why ?? null) : null));
}
