import type { Ask } from "../../../protocol";
import { LOOK_UP_SERVER, READ, SEARCH, lookUpTools } from "../../tools/lookup";
import { nameIn, serversOf } from "./harness-tools";

export const SEARCH_TOOL = nameIn(LOOK_UP_SERVER, SEARCH);
export const READ_TOOL = nameIn(LOOK_UP_SERVER, READ);
export const LOOK_UP_TOOLS = [SEARCH_TOOL, READ_TOOL];

export function lookUpServers(ask: Ask) {
  return serversOf(lookUpTools(ask));
}
