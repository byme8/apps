import type { ToolContent } from "../../../protocol";
import { fieldsOf, text } from "../fields";
import { agentReport } from "./agent-report";
import { answeredContent } from "./questions";

type Block = { type?: string; text?: string; source?: unknown };

export const REJECTED = "The user rejected this action.";
export const STOPPED = "The user stopped the turn.";

const SAID_OF_STOPPED = [
  STOPPED,
  "The user doesn't want to proceed with this tool use",
  "The user doesn't want to take this action right now",
  "[Request interrupted by user",
];

const LINE_NUMBER = /^\s*\d+[\t\u2192]/;
const MAX_BLOCKS = 200;
const MOST_IN_IMAGES = 9 * 1024 * 1024;
const ERROR_TAGS = /^<tool_use_error>([\s\S]*)<\/tool_use_error>$/;

function blocksOf(content: unknown): Block[] {
  if (typeof content === "string") {
    return [{ type: "text", text: content }];
  }

  return Array.isArray(content) ? content.filter((block) => block !== null) : [];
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

function withoutNumbers(content: unknown): string | undefined {
  const lines = text(content)?.split("\n");

  if (!lines?.every((line) => LINE_NUMBER.test(line))) {
    return undefined;
  }

  return lines.map((line) => line.replace(LINE_NUMBER, "")).join("\n");
}

function fileRead(tool: string, content: unknown, result: unknown): string | undefined {
  if (tool !== "Read") {
    return undefined;
  }

  const { file } = fieldsOf(result);

  return text(fieldsOf(file).content) ?? withoutNumbers(content);
}

export function imagesIn(content: unknown): string[] {
  const images: string[] = [];
  let left = MOST_IN_IMAGES;

  for (const { type, source } of blocksOf(content)) {
    const data = type === "image" ? text(fieldsOf(source).data) : undefined;

    if (data !== undefined && data.length <= left) {
      left -= data.length;
      images.push(data);
    }
  }

  return images;
}

export function isRejected(said: ToolContent[]): boolean {
  return said.some(({ kind, value }) => kind === "text" && value === REJECTED);
}

export function isStopped(said: ToolContent[]): boolean {
  const isOfStopped = (value: string): boolean =>
    SAID_OF_STOPPED.some((start) => value.startsWith(start));

  return said.some(({ kind, value }) => kind === "text" && isOfStopped(value));
}

export function resultContent(tool: string, content: unknown, result: unknown): ToolContent[] {
  const read = fileRead(tool, content, result);

  if (read !== undefined) {
    return [{ kind: "text", value: read }];
  }

  const report = agentReport(tool, content, result);

  if (report !== undefined) {
    return firstBlocks(blocksOf(report));
  }

  const answered = answeredContent(tool, result);

  if (answered) {
    return [answered];
  }

  return firstBlocks(blocksOf(content));
}
