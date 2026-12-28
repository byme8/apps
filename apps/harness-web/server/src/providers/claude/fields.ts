export type Fields = Record<string, unknown>;

export type ToolUse = { id: string; tool: string; input: Fields };

export function text(value: unknown): string | undefined {
  return typeof value === "string" ? value : undefined;
}

export function fieldsOf(value: unknown): Fields {
  return typeof value === "object" && value !== null ? (value as Fields) : {};
}
