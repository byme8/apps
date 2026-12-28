export const PICKER = "message-picker";

export function rowId(at: number): string {
  return `${PICKER}-${String(at)}`;
}
