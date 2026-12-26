import { fieldsOf, text } from "../fields";

const STARTED = "Async agent launched successfully";
const IN_BACKGROUND = "Started in the background.";
const FRAME = "[Subagent hand-back]";
const FRAME_END = "The report follows:\n";
const NOTES = /<([\w-]+)>[\s\S]*?<\/\1>/g;
const INDENT = "  ";
const AFTER_REPORT = /\n?^agentId: \S+ \([^\n]*SendMessage[\s\S]*$/m;
const USAGE = /\n?<usage>[^<]*<\/usage>\s*$/;

function joined(content: unknown): string {
  if (typeof content === "string") {
    return content;
  }

  const blocks: unknown[] = Array.isArray(content) ? content : [];

  return blocks.map((block) => text(fieldsOf(block).text) ?? "").join("\n");
}

function framed(said: string): string | undefined {
  const frame = said.indexOf(FRAME);
  const end = said.indexOf(FRAME_END, frame);

  const isFirst = said.slice(0, frame).replace(NOTES, "").trim() === "";

  if (frame < 0 || end < 0 || !isFirst) {
    return undefined;
  }

  const lines = said.slice(end + FRAME_END.length).split("\n");
  const isOutside = (line: string): boolean => line.trim() !== "" && !line.startsWith(INDENT);
  const after = lines.findIndex(isOutside);
  const report = after < 0 ? lines : lines.slice(0, after);

  return report
    .map((line) => line.slice(INDENT.length))
    .join("\n")
    .trim();
}

export function agentReport(tool: string, content: unknown, result: unknown): string | undefined {
  if (tool !== "Agent") {
    return undefined;
  }

  const said = joined(content);

  if (fieldsOf(result).status === "async_launched" || said.startsWith(STARTED)) {
    return IN_BACKGROUND;
  }

  return framed(said) ?? said.replace(AFTER_REPORT, "").replace(USAGE, "").trim();
}
