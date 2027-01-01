import { z } from "zod";

const status = z.enum(["inProgress", "completed", "failed", "declined"]);

export const commandItem = z.object({
  id: z.string(),
  command: z.string(),
  cwd: z.string(),
  processId: z.string().nullish(),
  status,
  aggregatedOutput: z.string().nullish(),
  exitCode: z.number().nullish(),
});

const change = z.object({
  path: z.string(),
  diff: z.string(),
  kind: z.object({ type: z.enum(["add", "delete", "update"]), move_path: z.string().nullish() }),
});

export const changeItem = z.object({ id: z.string(), status, changes: z.array(change) });

export const mcpItem = z.object({
  id: z.string(),
  server: z.string(),
  tool: z.string(),
  status,
  arguments: z.unknown(),
  result: z.object({ content: z.array(z.unknown()) }).nullish(),
  error: z.object({ message: z.string() }).nullish(),
});

export const searchItem = z.object({
  id: z.string(),
  query: z.string(),
  action: z
    .looseObject({
      type: z.string(),
      url: z.string().nullish(),
      pattern: z.string().nullish(),
    })
    .nullish(),
});

export const imageItem = z.object({ id: z.string(), path: z.string() });

export type ItemStatus = z.infer<typeof status>;
export type FileChange = z.infer<typeof change>;
export type McpItem = z.infer<typeof mcpItem>;
export type SearchItem = z.infer<typeof searchItem>;
