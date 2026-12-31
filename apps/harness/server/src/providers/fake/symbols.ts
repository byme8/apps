import { resolve } from "node:path";

import type { Ask, Called } from "../../protocol";
import { isSymbolCall } from "../../symbols";
import type { Host } from "../provider";
import type { Card } from "./script/step";
import { said } from "./script/text";

const OFF: Called = {
  text: "This thread has no symbol tools: they were off for its folder when it started.",
  failed: true,
};

export function withSymbols({ folder, ask, symbols }: Host): Ask {
  return {
    ...ask,
    call: async (what) => {
      if (!isSymbolCall(what)) {
        return ask.call(what);
      }

      return symbols ? ask.call({ ...what, folder: resolve(folder, what.folder) }) : OFF;
    },
  };
}

export async function carriedOut(card: Card, ask: Ask): Promise<Card> {
  if (!card.edits) {
    return card;
  }

  const { text, failed, files = [] } = await ask.call(card.edits);
  const written = files.map((value) => ({ kind: "diff" as const, value }));

  if (failed) {
    return { ...card, outcome: "failed", after: [...written, said(text)] };
  }

  return { ...card, after: written };
}
