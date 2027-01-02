import type { Update } from "../protocol";

export const OWN_BEGAN: Update = { event: "ownTurn", data: { how: "began" } };

export function ownEnded(end: Update): Update {
  if (end.event === "failed") {
    return { event: "ownTurn", data: { how: "failed", message: end.data.message } };
  }

  const reason = end.event === "turnEnded" ? end.data.reason : "unknown";

  return { event: "ownTurn", data: { how: "ended", reason } };
}
