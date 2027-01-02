import { hasPopup } from "@nobs/ui-kit-web/place";
import { useEffect, useRef } from "react";

import { isUsageOpen } from "../limits/open";
import { useSeen } from "../link/store";
import type { BoardCard } from "../link/types";
import { provide } from "../shell/keys";
import { isAnyOver, useOver } from "../shell/over";
import { focusMessage, isNowhere } from "../shell/places";
import { settleCurrent } from "./acts";
import { Column, TakesCards } from "./Column";
import { useCurrent } from "./current";
import { Dropping } from "./Dropping";
import { walk } from "./keys";
import { NoTasks } from "./NoTasks";
import { COLUMNS } from "./words";

const AREA = "flex min-h-0 flex-1 flex-col overflow-auto overscroll-contain px-3 pb-3";
const GRID = "grid shrink-0 grow grid-cols-[repeat(5,minmax(112px,1fr))] gap-1.5";

function isCovered(): boolean {
  return isAnyOver() || isUsageOpen() || hasPopup() || useSeen.getState().dialog !== null;
}

function useFocus(cards: BoardCard[], current: number | null) {
  const area = useRef<HTMLDivElement>(null);

  useEffect(() => {
    area.current
      ?.querySelector(`[data-card="${String(current)}"]`)
      ?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }, [current]);

  useEffect(() => {
    if (isNowhere() && !isCovered()) {
      focusMessage();
    }
  }, [cards]);

  return area;
}

function useSettleKey(): void {
  const isUnder = useOver(({ isOver }) => isOver);

  useEffect(() => (isUnder ? undefined : provide("settle", settleCurrent)), [isUnder]);
}

export function Board() {
  const cards = useSeen((seen) => seen.board);
  const current = useCurrent();
  const area = useFocus(cards, current);

  useSettleKey();

  if (cards.length === 0) {
    return <NoTasks />;
  }

  return (
    <Dropping>
      <div className={AREA} data-board="" data-testid="board" onKeyDown={walk} ref={area}>
        <div className={GRID}>
          {COLUMNS.map(({ column, name }) => {
            const own = cards.filter((card) => card.column === column);

            const drawn = (
              <Column cards={own} column={column} current={current} key={column} name={name} />
            );

            return column === "working" ? (
              drawn
            ) : (
              <TakesCards column={column} key={column}>
                {drawn}
              </TakesCards>
            );
          })}
        </div>
      </div>
    </Dropping>
  );
}
