import { EDIT, EDIT_SERVER } from "../../tools/symbols/edit";
import { RUN_WORKER, WORKER_SERVER } from "../../tools/workers/tools";

export const ASKING_TOOLS: Record<string, string> = {
  [EDIT_SERVER]: EDIT,
  [WORKER_SERVER]: RUN_WORKER,
};
