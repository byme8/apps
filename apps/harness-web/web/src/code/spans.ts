export type Span = { text: string; color: string | undefined };
export type Asked = { id: number; text: string; language: string };
export type Answer = { id: number; lines: Span[][] | undefined };

export function linesOf(text: string): string[] {
  return text.replaceAll("\r\n", "\n").split("\n");
}

export function keptFor(text: string, old: string, colored: Span[][]): (Span[] | undefined)[] {
  const before = linesOf(old);

  return linesOf(text).map((line, at) => (before[at] === line ? colored[at] : undefined));
}
