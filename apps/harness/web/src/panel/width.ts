export const LEAST = 320;
export const USUAL = 448;

const LEFT_BESIDE = 360;

export const LEAST_BESIDE = 896;

export function fitted(width: number, room: number): number {
  const most = room >= LEAST_BESIDE ? room - LEFT_BESIDE : room;

  return Math.round(Math.min(Math.max(width, LEAST), most));
}
