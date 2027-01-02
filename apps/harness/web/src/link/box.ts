import { createContext, useContext } from "react";

import type { Seen } from "./apply";
import { intend, useSeen } from "./store";
import type { Intent, NewTask } from "./types";

export type BoxSeen = Pick<
  NewTask,
  "messageBox" | "options" | "commands" | "foundFiles" | "citations"
>;

export const InNewTask = createContext(false);

export function boxOf(seen: Seen): BoxSeen {
  return seen.newTask ?? seen;
}

export function threadOf({ newTask, scope }: Pick<Seen, "newTask" | "scope">): number | null {
  return newTask?.thread ?? scope?.thread ?? null;
}

export function useInNewTask(): boolean {
  return useContext(InNewTask);
}

export function useIsUnder(): boolean {
  const isIn = useInNewTask();

  return useSeen(({ newTask }) => newTask !== null) && !isIn;
}

export function useBox<Picked>(pick: (box: BoxSeen) => Picked): Picked {
  const isIn = useInNewTask();

  return useSeen((seen) => pick(isIn ? boxOf(seen) : seen));
}

export function useBoxThread(): number | null {
  const isIn = useInNewTask();

  return useSeen((seen) => (isIn ? threadOf(seen) : (seen.scope?.thread ?? null)));
}

export function intendInBox(make: (thread: number) => Intent): void {
  const thread = threadOf(useSeen.getState());

  if (thread !== null) {
    intend(make(thread));
  }
}
