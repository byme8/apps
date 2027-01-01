import type { About, Ask, HarnessCall } from "../../../protocol";
import { HARNESS_SERVER, KIND_OF, SHOW_PAGE, aboutIn, harnessTools } from "../../tools/harness";
import { fieldsOf, text } from "../fields";
import { nameIn, serversOf } from "./harness-tools";

const PREFIX = nameIn(HARNESS_SERVER, "");

export const HARNESS_TOOLS = Object.keys(KIND_OF).map((name) => nameIn(HARNESS_SERVER, name));

export const SHOW_PAGE_TOOL = nameIn(HARNESS_SERVER, SHOW_PAGE);

export function harnessKind(tool: string): HarnessCall["kind"] | undefined {
  return tool.startsWith(PREFIX) ? KIND_OF[tool.slice(PREFIX.length)] : undefined;
}

export function isHarnessTool(tool: string): boolean {
  return HARNESS_TOOLS.includes(tool);
}

function firstText(content: unknown): string {
  if (!Array.isArray(content)) {
    return text(content) ?? "";
  }

  const block = content.map(fieldsOf).find((item) => item.type === "text");

  return text(block?.text) ?? "";
}

export function aboutAnswer(content: unknown): About | undefined {
  return aboutIn(firstText(content));
}

export function harnessServers(ask: Ask) {
  return serversOf(harnessTools(ask));
}
