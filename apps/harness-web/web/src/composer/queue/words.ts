import type { Waiting } from "../../link/types";

export function countOf({ messages, isHeld }: Pick<Waiting, "messages" | "isHeld">): string {
  const waiting = `${String(messages.length)} waiting`;

  return isHeld ? `${waiting}, held` : waiting;
}
