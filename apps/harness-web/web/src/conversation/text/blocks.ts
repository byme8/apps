import { lexer } from "marked";

const REFERENCE = /^ {0,3}\[[^\]]+\]:/m;

export function blocksOf(text: string): string[] {
  if (REFERENCE.test(text)) {
    return [text];
  }

  return lexer(text)
    .filter(({ type }) => type !== "space")
    .map(({ raw }) => raw);
}
