import type { Fields } from "../fields";

export { type Fields, fieldsOf, text } from "../fields";

export type ToolUse = { id: string; tool: string; input: Fields };
