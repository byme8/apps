import type { Row } from "../link/types";

export const FIRST = 24;
export const TURN = 44;
const BETWEEN = 8;
const TEXT = 2;

function isOfUser(row: Row): boolean {
  return row.kind === "text" && row.voice === "user";
}

function isDivider(row: Row): boolean {
  return row.kind === "compaction" || (row.kind === "text" && row.voice === "fork");
}

function standsApart(row: Row): boolean {
  return isOfUser(row) || isDivider(row);
}

function padOf(row: Row): number {
  return row.kind === "text" && !standsApart(row) ? TEXT : 0;
}

export function spaceAboveLine(before: Row | undefined): number {
  return before ? (isOfUser(before) ? TURN : BETWEEN) + padOf(before) : FIRST;
}

export function spaceAbove(before: Row | undefined, row: Row): number {
  if (!before) {
    return FIRST;
  }

  const gap = standsApart(before) || standsApart(row) ? TURN : BETWEEN;

  return gap + padOf(before) + padOf(row);
}
