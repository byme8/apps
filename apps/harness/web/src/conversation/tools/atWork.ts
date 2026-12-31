import type { Seen } from "../../link/apply";

export function isAtWork({ scope, standing, details }: Seen): boolean {
  const id = scope?.subAgent ?? null;

  if (id === null) {
    return standing.inTurn;
  }

  return details?.subAgents.find((one) => one.id === id)?.state === "working";
}
