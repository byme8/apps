export const LEAST = 120;
export const LEFT_ABOVE = 160;
export const USUAL_SHARE = 0.35;

export function fitted(height: number, room: number): number {
  return Math.round(Math.max(LEAST, Math.min(height, room - LEFT_ABOVE)));
}

export function basisOf(height: number | null): string {
  const wanted = height === null ? `${USUAL_SHARE * 100}%` : `${height}px`;

  return `clamp(${LEAST}px, ${wanted}, max(${LEAST}px, 100% - ${LEFT_ABOVE}px))`;
}
