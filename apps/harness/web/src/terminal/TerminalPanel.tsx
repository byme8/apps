import { useState } from "react";

import { intend } from "../link/store";
import type { TerminalPanel as Panel } from "../link/types";
import { Handle } from "./Handle";
import { basisOf } from "./height";
import { Screen } from "./Screen";

const PANEL = [
  "relative flex min-h-0 shrink-0 flex-col",
  "border-foreground/17 border-t bg-background",
].join(" ");

export function TerminalPanel({ panel, height }: { panel: Panel; height: number | null }) {
  const [moved, setMoved] = useState<number | null>(null);
  const shown = moved ?? height;

  return (
    <section aria-label="Terminal" className={PANEL} style={{ flexBasis: basisOf(shown) }}>
      <Handle
        height={shown}
        onHeight={(wanted) => {
          setMoved(wanted);
          intend({ kind: "terminalHeight", height: wanted });
        }}
        onMove={setMoved}
      />
      <Screen key={`${panel.thread}-${panel.run}`} thread={panel.thread} />
    </section>
  );
}
