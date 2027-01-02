import { cn } from "@nobs/ui-kit-web/cn";

import { useSeen } from "../../link/store";
import type { BoardColumn } from "../../link/types";
import { SIGNS } from "../../sidebar/StateSlot";
import { showBoard } from "../acts";

const ROW = [
  "flex h-8 w-full cursor-pointer items-center gap-2 rounded-lg border border-border px-2.5",
  "text-left text-small outline-none hover:bg-accent",
  "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset",
].join(" ");

function useCounts(): string {
  const cards = useSeen((seen) => seen.board);
  const countOf = (wanted: BoardColumn) => cards.filter(({ column }) => column === wanted).length;
  const needing = countOf("needsYou");
  const need = needing === 1 ? "needs" : "need";

  return `${needing} ${need} you, ${countOf("ready")} ready, ${countOf("working")} working`;
}

function Strip() {
  const counts = useCounts();
  const isMainAsking = useSeen(({ leading }) => leading?.needsUser ?? false);

  return (
    <div className="column shrink-0 pt-1 pb-1.5">
      <button className={ROW} data-testid="board-strip" onClick={showBoard} type="button">
        {isMainAsking && (
          <span className={cn("shrink-0 font-medium", SIGNS.asking.color)}>
            Main agent needs you
          </span>
        )}
        <span className="min-w-0 flex-1 truncate">{counts}</span>
        <span className="shrink-0 text-muted-foreground max-sm:sr-only">Open board</span>
      </button>
    </div>
  );
}

export function BoardStrip() {
  return useSeen(({ apparatus }) => apparatus.isOn) && <Strip />;
}
