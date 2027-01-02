import type { BoardCard } from "../../link/types";
import { useDays } from "./days";

const ROW = [
  "flex w-full flex-wrap items-baseline justify-between gap-x-2 text-muted-foreground text-small",
].join(" ");

export function Meta({ card: { progress, folder, used } }: { card: BoardCard }) {
  const days = useDays(used);

  return (
    <span className={ROW}>
      <span className="wrap-anywhere">{progress}</span>
      <span className="ms-auto flex min-w-0 max-w-full gap-1">
        {folder !== "" && <span className="truncate">{folder}</span>}
        {days !== null && (
          <span className="shrink-0 whitespace-nowrap">
            {folder !== "" && "· "}
            {days}
          </span>
        )}
      </span>
    </span>
  );
}
