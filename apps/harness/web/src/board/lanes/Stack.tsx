import { useSeen } from "../../link/store";
import { CardList, Column, type Standing, TakesCards } from "../Column";
import { STACK } from "../words";
import { Lane } from "./Lane";

type InsideProps = Standing & { column: (typeof STACK)[number]["column"] };

function Inside({ column, cards, current, home }: InsideProps) {
  const { by, lanes } = useSeen((seen) => seen.boardLanes);

  if (by === "none") {
    return <CardList cards={cards} current={current} home={home} />;
  }

  const shown = lanes.filter((lane) => cards.some((card) => card.board === lane.board));
  const boards = shown.map((lane) => lane.board);

  return shown.map((lane) => {
    const own = cards.filter((card) => card.board === lane.board);
    const row = { counts: String(own.length), home, lane, part: column, shown: boards };

    return (
      <Lane key={lane.board} {...row}>
        <CardList cards={own} current={current} home={home} />
      </Lane>
    );
  });
}

export function Stack({ cards, current, home }: Standing) {
  return (
    <div className="flex shrink-0 flex-col gap-2">
      {STACK.map(({ column, name }) => {
        const own = cards.filter((card) => card.column === column);

        return (
          <TakesCards board={null} column={column} key={column}>
            <Column column={column} count={own.length} name={name}>
              <Inside cards={own} column={column} current={current} home={home} />
            </Column>
          </TakesCards>
        );
      })}
    </div>
  );
}
