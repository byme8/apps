import { hasPopup } from "@nobs/ui-kit-web/place";
import { useEffect, useRef } from "react";

import { isUsageOpen } from "../limits/open";
import { useSeen } from "../link/store";
import type { BoardCard } from "../link/types";
import { provide } from "../shell/keys";
import { isAnyOver, useNarrow, useOver } from "../shell/over";
import { focusMessage, isNowhere } from "../shell/places";
import { settleCurrent } from "./acts";
import { CardList, Column, type Standing, TakesCards } from "./Column";
import { useCurrent, useHomeRow } from "./current";
import { Dropping } from "./Dropping";
import { BottomRow } from "./foot/BottomRow";
import { walk } from "./keys";
import { GroupBy } from "./lanes/GroupBy";
import { Lanes } from "./lanes/Lanes";
import { keyOfRow } from "./lanes/rows";
import { Stack } from "./lanes/Stack";
import { NoTasks } from "./NoTasks";
import { COLUMNS } from "./words";

const AREA = "flex min-h-0 flex-1 flex-col overflow-auto overscroll-contain px-3 pb-3";
const GRID = "grid shrink-0 grow grid-cols-[repeat(5,minmax(112px,1fr))] gap-1.5";

function isUnderOther(): boolean {
  const { dialog, newTask } = useSeen.getState();

  return dialog !== null || newTask !== null;
}

function isCovered(): boolean {
  return isAnyOver() || isUsageOpen() || hasPopup() || isUnderOther();
}

function placeIn(area: HTMLElement, current: number | null, home: string | null) {
  const rows = [...area.querySelectorAll<HTMLElement>("[data-lane-row]")];
  const row = rows.find(({ dataset }) => dataset.laneRow === home);

  return row ?? area.querySelector(`[data-card="${String(current)}"]`);
}

function useFocus({ cards, current, home }: Standing) {
  const area = useRef<HTMLDivElement>(null);
  const lanes = useSeen((seen) => seen.boardLanes);
  const isNarrow = useNarrow();
  const shown = home === null ? null : lanes;

  useEffect(() => {
    const place = area.current && placeIn(area.current, current, home);

    place?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }, [current, home, shown]);

  useEffect(() => {
    if (isNowhere() && !isCovered()) {
      focusMessage();
    }
  }, [cards, lanes, isNarrow]);

  return area;
}

function useSettleKey(): void {
  const isUnder = useOver(({ isOver }) => isOver);

  useEffect(() => (isUnder ? undefined : provide("settle", settleCurrent)), [isUnder]);
}

function Columns({ cards, ...standing }: Standing) {
  return (
    <div className={GRID}>
      {COLUMNS.map(({ column, name }) => {
        const own = cards.filter((card: BoardCard) => card.column === column);

        return (
          <TakesCards board={null} column={column} key={column}>
            <Column column={column} count={own.length} name={name}>
              <CardList {...standing} cards={own} />
            </Column>
          </TakesCards>
        );
      })}
    </div>
  );
}

function Shape({ isNarrow, ...standing }: Standing & { isNarrow: boolean }) {
  const isGrouped = useSeen(({ boardLanes }) => boardLanes.by !== "none");

  if (isNarrow) {
    return <Stack {...standing} />;
  }

  return isGrouped ? <Lanes {...standing} /> : <Columns {...standing} />;
}

function Cards() {
  const cards = useSeen((seen) => seen.board);
  const isNarrow = useNarrow();
  const current = useCurrent();
  const row = useHomeRow(current);
  const standing = { cards, current, home: row && keyOfRow(row) };
  const area = useFocus(standing);

  useSettleKey();

  if (cards.length === 0) {
    return <NoTasks />;
  }

  return (
    <Dropping>
      <GroupBy />
      <div
        className={AREA}
        data-board=""
        data-flow={isNarrow ? "stack" : "columns"}
        data-testid="board"
        onKeyDown={walk}
        ref={area}
      >
        <Shape isNarrow={isNarrow} {...standing} />
      </div>
    </Dropping>
  );
}

export function Board() {
  return (
    <>
      <Cards />
      <BottomRow />
    </>
  );
}
