import { create } from "zustand";

export const WIDTH = 280;
export const GAP = 12;
export const CLEARANCE = 32;

const GUTTER = 20;
const LEAST_FOR_CONVERSATION = 640;

export const TAKEN = WIDTH + GAP + CLEARANCE - GUTTER;

export const useRoomOfCard = create<{ room: number }>()(() => ({ room: 0 }));

export type Place = "hidden" | "beside" | "over";

export function fits(room: number): boolean {
  return room - GUTTER - CLEARANCE - WIDTH - GAP >= LEAST_FOR_CONVERSATION;
}

export function placeOf(room: number, isHidden: boolean, isOver: boolean): Place {
  if (fits(room)) {
    return isHidden ? "hidden" : "beside";
  }

  return isOver ? "over" : "hidden";
}
