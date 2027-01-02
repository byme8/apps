import { useSeen } from "../../link/store";
import type { BoardCard } from "../../link/types";
import { Done, Settle } from "../CardActs";
import { Ask } from "../card/Ask";
import { Go } from "../card/Go";
import { SMALL_BUTTON } from "../card/looks";
import { MoveTo } from "../card/MoveTo";
import { StartNow } from "../card/StartNow";
import { placeOf } from "../words";

const AREA = "column flex shrink-0 flex-col gap-1.5 px-4 py-1.5";

function Acts({ card }: { card: BoardCard }) {
  const isOn = useSeen(({ apparatus }) => apparatus.isOn);
  const { thread, title, go, label, progress, column, canMove, canStart } = card;
  const more = label === "waiting" ? card.line : progress;
  const place = [placeOf(card), more].filter(Boolean).join(" · ");

  return (
    <section aria-label="On the board" className={AREA}>
      <Ask card={card} />
      <div className="flex items-center gap-1.5">
        <span className="min-w-0 flex-1 truncate text-muted-foreground text-small">{place}</span>
        {go !== null && <Go tabIndex={0} thread={thread} title={title} />}
        {canStart && <StartNow tabIndex={0} thread={thread} title={title} />}
        {canMove && (label === "check" || !isOn) && <Done card={card} tabIndex={0} />}
        {isOn && column === "done" && <Settle card={card} tabIndex={0} />}
        {isOn && canMove && (
          <MoveTo card={card} className={SMALL_BUTTON} size="sm" tabIndex={0}>
            Move to
          </MoveTo>
        )}
      </div>
    </section>
  );
}

export function CardFoot() {
  const card = useSeen(({ boardHere }) => boardHere);
  const isOn = useSeen(({ apparatus }) => apparatus.isOn);
  const canAct = card?.canMove && (isOn || card.column !== "done");
  const isOffered = card?.label === "waiting" || canAct;

  return isOffered ? <Acts card={card} key={card.thread} /> : null;
}
