import { useSeen } from "../../link/store";
import type { BoardCard } from "../../link/types";
import { CardList, CELL, type Standing, TakesCards } from "../Column";
import { COLUMNS } from "../words";
import { Lane } from "./Lane";
import { countsOf } from "./rows";

const NAME = [
  "flex min-w-0 items-baseline justify-between gap-2 px-2.5 py-1.5",
  "font-medium text-small",
].join(" ");

const GRID = "grid grid-cols-[repeat(5,minmax(112px,1fr))] gap-1.5";

function Cells({ cards, board, name, ...standing }: Standing & { board: string; name: string }) {
  return (
    <div className={GRID}>
      {COLUMNS.map(({ column, name: columnName }) => {
        const own = cards.filter((card) => card.column === column);

        return (
          <TakesCards board={board} column={column} key={column}>
            <section
              aria-label={`${name}, ${columnName}`}
              className={`${CELL} min-h-9 pt-1`}
              data-column={column}
            >
              <CardList {...standing} cards={own} />
            </section>
          </TakesCards>
        );
      })}
    </div>
  );
}

function Names({ cards }: { cards: BoardCard[] }) {
  return (
    <div className={`${GRID} sticky top-0 z-20 bg-background pb-1`}>
      {COLUMNS.map(({ column, name }) => (
        <h2 className={NAME} data-names={column} key={column}>
          <span className="truncate">{name}</span>{" "}
          <span className="text-muted-foreground tabular-nums">
            {cards.filter((card) => card.column === column).length}
          </span>
        </h2>
      ))}
    </div>
  );
}

export function Lanes({ cards, current, home }: Standing) {
  const { lanes } = useSeen((seen) => seen.boardLanes);

  return (
    <div className="flex shrink-0 flex-col">
      <Names cards={cards} />
      <div className="flex flex-col gap-1.5">
        {lanes.map((lane) => {
          const own = cards.filter((card) => card.board === lane.board);

          return (
            <Lane counts={countsOf(own)} home={home} key={lane.board} lane={lane} part="all">
              <Cells
                board={lane.board}
                cards={own}
                current={current}
                home={home}
                name={lane.name}
              />
            </Lane>
          );
        })}
      </div>
    </div>
  );
}
