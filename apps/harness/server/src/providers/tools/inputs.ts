import { z } from "zod";

import { INPUTS } from "./texts";

export function whole() {
  return z.number().int().min(0).optional();
}

export function thread() {
  return z.number().int().min(0).describe(INPUTS.thread);
}

export function place() {
  return z
    .object({
      under: z.number().int().min(0).optional().describe(INPUTS.under),
      group: z.string().optional().describe(INPUTS.group),
      top: z.boolean().optional().describe(INPUTS.top),
    })
    .describe(INPUTS.place);
}
