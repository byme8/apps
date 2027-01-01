import { z } from "zod";

import type { ToolContent } from "../../../protocol";
import type { McpItem } from "./types";

const block = z.looseObject({
  type: z.string(),
  text: z.string().optional(),
  data: z.string().optional(),
});

type Result = { content: ToolContent[]; images: string[] };

export function said(text: string | null | undefined): ToolContent[] {
  return text?.trim() ? [{ kind: "text", value: text }] : [];
}

export function resultOf({ result, error }: McpItem): Result {
  const shown: Result = { content: said(error?.message), images: [] };

  for (const given of result?.content ?? []) {
    const { type, text, data } = block.safeParse(given).data ?? { type: "other content" };

    if (type === "text") {
      shown.content.push(...said(text));
    } else if (type === "image" && data !== undefined) {
      shown.images.push(data);
    } else {
      shown.content.push({ kind: "other", value: type.replaceAll("_", " ") });
    }
  }

  return shown;
}
