import type { SDKUserMessage } from "@anthropic-ai/claude-agent-sdk";

import type { ToolContent, ToolPatch, ToolStatus } from "../../../protocol";
import { startOf } from "../../../text";
import type { Sink } from "../../provider";
import { aboutPatch } from "../../threads";
import type { Fields, ToolUse } from "../fields";
import { described } from "./describe";
import { applied } from "./diffs";
import { SHOW_PAGE_TOOL, aboutIn, harnessKind } from "./harness";
import { Plan } from "./plan";
import { askedContent, isDeclined } from "./questions";
import { STOPPED, imagesIn, isRejected, isStopped, resultContent } from "./result";

type Call = { tool: string; input: Fields; diff?: ToolContent; isWithdrawn?: boolean };

type ResultBlock = {
  type: "tool_result";
  tool_use_id: string;
  content?: unknown;
  is_error?: boolean;
};

const REFUSED_TITLE = 200;

function failedStatus({ tool, isWithdrawn }: Call, said: ToolContent[]): ToolStatus {
  if (isWithdrawn) {
    return "withdrawn";
  }

  if (isDeclined(tool, said)) {
    return "declined";
  }

  return isRejected(said) ? "rejected" : "failed";
}

function failed(call: Call, block: ResultBlock, result: unknown): ToolPatch {
  const said = resultContent(call.tool, block.content, result);
  const wanted = call.diff ?? askedContent(call.tool, call.input);

  if (isStopped(said)) {
    const stopped: ToolContent = { kind: "text", value: STOPPED };

    return {
      id: block.tool_use_id,
      status: "withdrawn",
      content: wanted ? [wanted, stopped] : [stopped],
    };
  }

  return {
    id: block.tool_use_id,
    status: failedStatus(call, said),
    content: wanted ? [wanted, ...said] : said,
  };
}

function completed(call: Call, block: ResultBlock, result: unknown): ToolPatch {
  const written = applied(call.tool, result);
  const diff: ToolContent | undefined = written ? { kind: "diff", value: written } : call.diff;

  const kind = harnessKind(call.tool);
  const about = kind ? aboutIn(block.content) : undefined;
  const images = imagesIn(block.content);

  return {
    id: block.tool_use_id,
    status: "completed",
    content: diff ? [diff] : resultContent(call.tool, block.content, result),
    ...(images.length > 0 ? { images } : {}),
    ...(kind && about ? aboutPatch(kind, about) : {}),
  };
}

function keepsBack(tool: string): boolean {
  return Plan.keeps(tool) || tool === SHOW_PAGE_TOOL;
}

export class ToolCalls {
  private readonly openCalls = new Map<string, Call>();
  private readonly plan = new Plan();

  constructor(
    private readonly folder: string,
    private readonly sink: Sink,
  ) {}

  describe(use: ToolUse): ToolPatch {
    const patch = described(use, this.folder);
    const diff = patch.content?.find((content) => content.kind === "diff");

    this.openCalls.set(use.id, { tool: use.tool, input: use.input, ...(diff ? { diff } : {}) });

    return patch;
  }

  begin(use: ToolUse): void {
    if (keepsBack(use.tool)) {
      this.openCalls.set(use.id, { tool: use.tool, input: use.input });

      return;
    }

    const isShown = this.openCalls.has(use.id);

    if (!isShown) {
      this.sink({ event: "tool", data: this.describe(use) });
    }
  }

  refuse({ id, title = "", ...patch }: ToolPatch, reason: string): void {
    this.sink({
      event: "tool",
      data: {
        id,
        title: startOf(title, REFUSED_TITLE),
        kind: patch.kind ?? "other",
        status: "failed",
        content: [{ kind: "text", value: reason }],
      },
    });
  }

  withdraw(id: string): void {
    const call = this.openCalls.get(id);

    if (call && !keepsBack(call.tool)) {
      call.isWithdrawn = true;
      this.sink({ event: "tool", data: { id, status: "withdrawn" } });
    }
  }

  finish({ message, tool_use_result }: SDKUserMessage): void {
    if (typeof message.content === "string") {
      return;
    }

    const results = message.content.filter((block) => block.type === "tool_result");
    const blocks = results as ResultBlock[];
    const result = blocks.length === 1 ? tool_use_result : undefined;

    for (const block of blocks) {
      this.finishOne(block, result);
    }
  }

  private finishOne(block: ResultBlock, result: unknown): void {
    const call = this.openCalls.get(block.tool_use_id);

    if (!call) {
      return;
    }

    this.openCalls.delete(block.tool_use_id);

    if (!keepsBack(call.tool)) {
      const patch = block.is_error ? failed(call, block, result) : completed(call, block, result);

      this.sink({ event: "tool", data: patch });
    } else if (!block.is_error) {
      this.updatePlan(call, block.content, result);
    }
  }

  private updatePlan({ tool, input }: Call, content: unknown, result: unknown): void {
    if (this.plan.finished({ tool, input, content, result })) {
      this.sink({ event: "plan", data: this.plan.steps() });
    }
  }
}
