import type { Span } from "./spans";

const MOST_CHARACTERS = 2_000_000;

const known = new Map<string, Span[][]>();
let characters = 0;

function placeOf(text: string, language: string): string {
  return `${language}\n${text}`;
}

export function forget(text: string, language: string): void {
  const place = placeOf(text, language);

  if (known.delete(place)) {
    characters -= place.length;
  }
}

export function knownOf(text: string, language: string): Span[][] | undefined {
  return known.get(placeOf(text, language));
}

export function keep(text: string, language: string, lines: Span[][]): void {
  forget(text, language);

  const place = placeOf(text, language);

  known.set(place, lines);
  characters += place.length;

  for (const oldest of known.keys()) {
    if (characters <= MOST_CHARACTERS || oldest === place) {
      break;
    }

    known.delete(oldest);
    characters -= oldest.length;
  }
}
