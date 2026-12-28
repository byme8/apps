import { setImmediate as yielded } from "node:timers/promises";

import { command, edit, plain, read } from "../script/cards";
import type { Card } from "../script/step";
import type { Stage } from "../session/stage";

const BLOCKS = 200;
const SEARCH_EACH = 4;
const LONG_AT = 98;
const LONG = { lines: 20_000, each: 500 };
const SHORT = { lines: 40, each: 13 };
const BETWEEN_YIELDS = 10;
const CARDS_AFTER = [0, 2, 0, 1];
const RESULT = "test result: ok. 60 passed";

const TEXTS = [
  "The row is measured before it is drawn.",
  "`measure` is called once for each row and keeps its height.",
  "The height changes when the window becomes narrower, so it is **measured again** then.",
  "```rust\nfn measure(&self, width: f32) -> f32 {\n    self.text.height(width)\n}\n```",
  "- Rows above the view keep their height.\n- Rows below it are only estimated.",
  "Only the rows in view are drawn, and the scroll bar moves with the sum of the heights.",
  "That is all for this part.",
];

export const MIXED_ENTRIES = BLOCKS * (TEXTS.length + 3);

function numbered(lines: number, changed: (at: number) => boolean): string {
  const all = Array.from({ length: lines }, (_, at) => {
    return `    let row_${at} = ${changed(at) ? "measured" : "kept"}(${at});`;
  });

  return `${all.join("\n")}\n`;
}

function change(at: number): Card {
  const { lines, each } = at === LONG_AT ? LONG : SHORT;
  const old = numbered(lines, () => false);
  const changed = numbered(lines, (line) => line % each === 1);

  return edit(`src/part_${at}.rs`, old, changed);
}

function cardsOf(at: number): Card[] {
  const search = plain(
    { kind: "search", title: `Search for \u201Crow_${at}\u201D`, fields: { pattern: `row_${at}` } },
    `src/part_${at}.rs:1`,
  );

  return [
    read(
      `src/part_${at}.rs`,
      numbered(SHORT.lines, () => false),
    ),
    command(`cargo test -p part-${at}`, "Run the tests", RESULT),
    at % SEARCH_EACH === 0 ? search : change(at),
  ];
}

function show(stage: Stage, card: Card): void {
  stage.sink({
    event: "tool",
    data: {
      id: stage.nextId(),
      title: card.title,
      kind: card.kind,
      status: card.outcome,
      paths: card.path === undefined ? [] : [stage.placed(card.path)],
      content: stage.shown(card.after),
      ...(card.input ? { input: card.input } : {}),
    },
  });
}

export async function emitMixedHistory(stage: Stage): Promise<void> {
  for (let at = 1; at <= BLOCKS; at += 1) {
    const cards = cardsOf(at);

    for (const [place, text] of TEXTS.entries()) {
      const head = place === 0 ? `**Part ${at}**\n\n` : "";

      stage.sink({ event: "text", data: { messageId: stage.nextId(), text: `${head}${text}` } });

      for (const card of cards.splice(0, CARDS_AFTER[place] ?? 0)) {
        show(stage, card);
      }
    }

    if (at % BETWEEN_YIELDS === 0) {
      await yielded();
    }
  }
}
