function indentOf(line: string): number {
  return line.length - line.trimStart().length;
}

export function dedent(text: string): string {
  const lines = text.replace(/^\n/, "").trimEnd().split("\n");
  const indents = lines.filter((line) => line.trim() !== "").map(indentOf);
  const shared = indents.length === 0 ? 0 : Math.min(...indents);

  return lines.map((line) => line.slice(shared)).join("\n");
}

export function dedentFile(text: string): string {
  return `${dedent(text)}\n`;
}
