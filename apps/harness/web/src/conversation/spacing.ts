import type { Row } from "../link/types";

export const FIRST = 24;
export const TURN = 44;
const BETWEEN = 8;
const TEXT = 2;

function isOfUser(row: Row): boolean {
  return row.kind === "text" && row.voice === "user";
}

function padOf(row: Row): number {
  return row.kind === "text" && !isOfUser(row) ? TEXT : 0;
}

export function spaceAboveLine(before: Row | undefined): number {
  return before ? (isOfUser(before) ? TURN : BETWEEN) + padOf(before) : FIRST;
}

export function spaceAbove(before: Row | undefined, row: Row): number {
  if (!before) {
    return FIRST;
  }

  const gap = isOfUser(before) || isOfUser(row) ? TURN : BETWEEN;

  return gap + padOf(before) + padOf(row);
}
