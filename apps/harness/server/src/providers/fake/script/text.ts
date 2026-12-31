import type { ToolContent } from "../../../protocol";

export const REJECTED = "The user rejected this action.";
export const DECLINED = "The user declined to answer.";
export const WITHDRAWN = "The agent no longer needs this.";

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

export function said(value: string): ToolContent {
  return { kind: "text", value };
}

export function diffsOf(content: ToolContent[]): ToolContent[] {
  return content.filter(({ kind }) => kind === "diff");
}
