import type { Choice, ToolPatch } from "../../../protocol";

export type Offer = Choice & { reply: object };
export type Ask = { tool: ToolPatch; offers: Offer[]; stop: object };

export const YES = { id: "allow", name: "Yes", allows: true };
export const FOR_SESSION = { id: "session", name: "Yes, for this session", allows: true };
export const NO = { id: "deny", name: "No", allows: false };

const NO_AND_STOP = { id: "stop", name: "No, and stop", allows: false };

const TOO_LARGE = "This request was too large to show, so it was refused.";

const DECISIONS = {
  accept: YES,
  acceptForSession: FOR_SESSION,
  decline: NO,
  cancel: NO_AND_STOP,
} as const;

type Decision = keyof typeof DECISIONS;

export const STOP = { decision: "cancel" };
export const FOR_FILES: Decision[] = ["accept", "acceptForSession", "decline"];

export function tooLargeRow(id: string): ToolPatch {
  return {
    id,
    title: "A request that is too large",
    status: "failed",
    content: [{ kind: "text", value: TOO_LARGE }],
  };
}

function isKnown(decision: unknown): decision is Decision {
  return typeof decision === "string" && Object.hasOwn(DECISIONS, decision);
}

export function decisionOffers(available: unknown[] | null | undefined): Offer[] {
  const known = (available ?? ["accept", "decline"]).filter(isKnown);
  const refusal = known.includes("cancel") && !known.includes("decline") ? "cancel" : "decline";
  const allowing = known.filter((decision) => DECISIONS[decision].allows);

  return [...allowing, refusal].map((decision) => ({
    ...DECISIONS[decision as Decision],
    reply: { decision },
  }));
}
