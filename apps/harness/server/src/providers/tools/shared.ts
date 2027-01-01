import type { z } from "zod";

import type { Called, HarnessCall } from "../../protocol";

export type Origin = { call?: string; agent?: string; folder?: string; signal?: AbortSignal };

export type Answer = {
  content: { type: "text"; text: string }[];
  isError?: boolean;
};

export type Call = (what: HarnessCall) => Promise<Answer>;

export type SharedTool = {
  name: string;
  about: string;
  input: z.ZodRawShape;
  readOnly?: boolean;
  isHidden?: boolean;
  call(given: Record<string, unknown>, origin: Origin): Promise<Answer>;
};

export type ToolServer = { name: string; tools: SharedTool[]; timeout?: number };

type Described<Shape extends z.ZodRawShape> = Pick<SharedTool, "name" | "about"> & {
  input: Shape;
  call: (given: z.infer<z.ZodObject<Shape>>, origin: Origin) => Promise<Answer>;
};

export function readOnly<Shape extends z.ZodRawShape>(tool: Described<Shape>): SharedTool {
  return { ...tool, readOnly: true, call: tool.call as SharedTool["call"] };
}

export function changing<Shape extends z.ZodRawShape>(tool: Described<Shape>): SharedTool {
  return { ...tool, call: tool.call as SharedTool["call"] };
}

export function calledAnswer({ text, failed }: Called): Answer {
  return { ...answerOf(text), isError: failed };
}

export function answerOf(text: string): Answer {
  return { content: [{ type: "text", text }] };
}
