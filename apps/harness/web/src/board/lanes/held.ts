import { useSeen } from "../../link/store";
import type { BoardPlace } from "../../link/types";
import { nameOfColumn, PLACES } from "../words";

type Dragged = { data: { current?: Record<string, unknown> | undefined } } | null;

export type Held =
  | { kind: "card"; thread: number; name: string }
  | { kind: "lane"; board: string; name: string }
  | { kind: "place"; place: BoardPlace; name: string };

export function heldOf(dragged: Dragged): Held | null {
  const { kind, thread, board, name, place } = dragged?.data.current ?? {};

  if (kind === "lane" && typeof board === "string" && typeof name === "string") {
    return { kind, board, name };
  }

  if (kind === "card" && typeof thread === "number") {
    const card = useSeen.getState().board.find((known) => known.thread === thread);

    return { kind, thread, name: card?.title ?? "" };
  }

  const wanted = PLACES.find((known) => known === place);

  return wanted ? { kind: "place", place: wanted, name: nameOfColumn(wanted) } : null;
}
