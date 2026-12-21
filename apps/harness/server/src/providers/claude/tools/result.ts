import type { ToolContent } from "../../../protocol";
import { fieldsOf, text } from "../fields";
import { answeredContent } from "./questions";

type Block = { type?: string; text?: string };

export const REJECTED = "The user rejected this action.";

const MAX_BLOCKS = 200;
const ERROR_TAGS = /^<tool_use_error>([\s\S]*)<\/tool_use_error>$/;

function blocksOf(content: unknown): Block[] {
  if (typeof content === "string") {
    return [{ type: "text", text: content }];
  }

  return Array.isArray(content) ? content : [];
}

function shownBlock(block: Block): ToolContent[] {
  if (block.type !== "text") {
    return [{ kind: "other", value: block.type?.replaceAll("_", " ") ?? "other content" }];
  }

  if (!block.text?.trim()) {
    return [];
  }

  return [{ kind: "text", value: block.text.replace(ERROR_TAGS, "$1") }];
}

function firstBlocks(blocks: Block[]): ToolContent[] {
  const shown = blocks.slice(0, MAX_BLOCKS).flatMap(shownBlock);
  const left = blocks.length - MAX_BLOCKS;

  if (left > 0) {
    shown.push({ kind: "text", value: `[Cut here: ${left} more parts are not shown.]` });
  }

  return shown;
}

function fileRead(tool: string, result: unknown): string | undefined {
  if (tool !== "Read") {
    return undefined;
  }

  const { file } = fieldsOf(result);

  return text(fieldsOf(file).content);
}

export function isRejected(said: ToolContent[]): boolean {
  return said.some(({ kind, value }) => kind === "text" && value === REJECTED);
}

export function resultContent(tool: string, content: unknown, result: unknown): ToolContent[] {
  const read = fileRead(tool, result);

  if (read !== undefined) {
    return [{ kind: "text", value: read }];
  }

  const answered = answeredContent(tool, result);

  if (answered) {
    return [answered];
  }

  return firstBlocks(blocksOf(content));
}
