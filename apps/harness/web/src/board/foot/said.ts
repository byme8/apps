import type { Leading } from "../../link/types";
import { LABELS } from "../words";

type Said = { state: string | null; line: string; isTrouble: boolean };

function joined(...texts: (string | null)[]): string {
  return texts.filter(Boolean).join(" ");
}

function waitingIn({ waiting }: Leading): string | null {
  const messages = waiting === 1 ? "message waits" : "messages wait";

  return waiting > 0 ? `${waiting} ${messages}.` : null;
}

export function saidBy(leading: Leading): Said {
  const { column, label, line, written, needsUser, isBack } = leading;

  if (isBack) {
    const why = label === "failed" ? line : null;

    return { state: "Not sent", line: joined(written, why && `(${why})`), isTrouble: true };
  }

  if (column === "working") {
    const sent = joined(written || line, waitingIn(leading));

    return { state: "Working", line: sent, isTrouble: false };
  }

  if (needsUser && label) {
    const isTrouble = label === "failed";

    return { state: LABELS[label], line: joined(line, waitingIn(leading)), isTrouble };
  }

  return { state: null, line, isTrouble: false };
}
