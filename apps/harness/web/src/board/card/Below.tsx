import { Button } from "@nobs/ui-kit-web/button";
import { useId, useState } from "react";

import type { BoardBelow, BoardCard } from "../../link/types";
import { openCard } from "../acts";
import { placeOf } from "../words";
import { SMALL_BUTTON } from "./looks";

const ROW = [
  "flex w-full cursor-pointer flex-col rounded-sm px-1.5 py-1 text-left text-small outline-none",
  "hover:bg-accent focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring",
].join(" ");

const LIST = "max-h-60 overflow-y-auto border-border border-t p-1";

type ListProps = { id: string; below: BoardBelow[]; tabIndex: number };

function countOf(below: BoardBelow[]): string {
  return below.length === 1 ? "1 thread" : `${below.length} threads`;
}

export function useBelow({ below, title }: BoardCard, tabIndex: number) {
  const [isOpen, setOpen] = useState(false);
  const id = useId();

  if (below.length === 0) {
    return { count: null, list: null };
  }

  const count = (
    <Button
      aria-controls={isOpen ? id : undefined}
      aria-expanded={isOpen}
      aria-label={`${countOf(below)} under ${title}`}
      className={SMALL_BUTTON}
      data-pressed={isOpen ? "" : undefined}
      onClick={() => setOpen(!isOpen)}
      tabIndex={tabIndex}
    >
      {countOf(below)}
    </Button>
  );

  return { count, list: isOpen ? <List below={below} id={id} tabIndex={tabIndex} /> : null };
}

function List({ id, below, tabIndex }: ListProps) {
  return (
    <ul className={LIST} id={id}>
      {below.map((one) => (
        <li key={one.thread}>
          <button
            className={ROW}
            onClick={() => openCard(one.thread)}
            tabIndex={tabIndex}
            type="button"
          >
            <span className="wrap-anywhere line-clamp-2">{one.title}</span>
            <span className="text-muted-foreground">{placeOf(one)}</span>
          </button>
        </li>
      ))}
    </ul>
  );
}
