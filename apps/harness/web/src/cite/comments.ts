import { create } from "zustand";

import { isLeaving } from "../link/leaving";
import { beforeIntent, intend, useSeen } from "../link/store";
import type { Citation, Intent } from "../link/types";

type Written = { thread: number; text: string; isSent: boolean };

export const LONGEST_UNSENT_MS = 300;

const useWritten = create<{ all: ReadonlyMap<number, Written> }>()(() => ({ all: new Map() }));

let waiting: ReturnType<typeof setTimeout> | undefined;

export function sendComments(): void {
  const { all } = useWritten.getState();

  clearTimeout(waiting);
  waiting = undefined;

  const unsent = [...all].filter(([, { isSent }]) => !isSent);

  if (unsent.length > 0) {
    const sent = unsent.map(([id, one]) => [id, { ...one, isSent: true }] as const);

    useWritten.setState({ all: new Map([...all, ...sent]) });

    for (const [citation, { thread, text }] of unsent) {
      intend({ kind: "comment", thread, citation, text });
    }
  }
}

export function writeComment(thread: number, id: number, text: string): void {
  const all = new Map(useWritten.getState().all);

  all.set(id, { thread, text, isSent: false });
  useWritten.setState({ all });
  waiting ??= setTimeout(sendComments, LONGEST_UNSENT_MS);
}

export function forgetComment(id: number): void {
  const all = new Map(useWritten.getState().all);

  all.delete(id);
  useWritten.setState({ all });
}

function heed(citations: readonly Citation[]): void {
  const { all } = useWritten.getState();
  const known = new Map(citations.map(({ id, comment }) => [id, comment]));

  const left = [...all].filter(([id, { text, isSent }]) => {
    return !isSent || (known.has(id) && known.get(id) !== text);
  });

  if (left.length !== all.size) {
    useWritten.setState({ all: new Map(left) });
  }
}

function goBefore(intent: Intent): void {
  if (intent.kind === "send" || intent.kind === "flushed" || isLeaving(intent)) {
    sendComments();
  }
}

export function followComments(): () => void {
  const forgetIntents = beforeIntent(goBefore);

  const forgetSeen = useSeen.subscribe(({ citations, newTask }, before) => {
    if (citations !== before.citations || newTask !== before.newTask) {
      heed([...citations, ...(newTask?.citations ?? [])]);
    }
  });

  window.addEventListener("blur", sendComments);
  window.addEventListener("pagehide", sendComments);

  return () => {
    sendComments();
    forgetIntents();
    forgetSeen();
    window.removeEventListener("blur", sendComments);
    window.removeEventListener("pagehide", sendComments);
  };
}

export function useComment({ id, comment }: Citation): string {
  return useWritten(({ all }) => all.get(id)?.text ?? comment);
}
