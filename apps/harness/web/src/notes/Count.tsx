import { COUNTED_FROM, lengthOf, LONGEST_NOTES } from "./typing";

const grouped = new Intl.NumberFormat("en-US");

export function countOf(length: number): string | null {
  if (length < COUNTED_FROM) {
    return null;
  }

  const count = `${grouped.format(length)} of ${grouped.format(LONGEST_NOTES)} characters`;

  return length > LONGEST_NOTES ? `${count}. Shorten the text to save it.` : count;
}

export function Count({ text }: { text: string }) {
  const length = lengthOf(text);
  const count = countOf(length);
  const color = length > LONGEST_NOTES ? "text-destructive-foreground" : "text-muted-foreground";

  return count !== null && <p className={`text-end text-small ${color}`}>{count}</p>;
}
