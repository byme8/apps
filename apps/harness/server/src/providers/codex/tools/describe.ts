import { resolve } from "node:path";

import type { ToolContent, ToolKind, ToolPatch, ToolStatus } from "../../../protocol";
import type { ItemTold } from "../link/types";
import { diffsOf } from "./diffs";
import { commandLook, mcpLook, shortened } from "./looks";
import { type OwnServers, ownEnd, ownLook } from "./own";
import { resultOf, said } from "./results";
import {
  type FileChange,
  type ItemStatus,
  type SearchItem,
  changeItem,
  commandItem,
  imageItem,
  mcpItem,
  searchItem,
} from "./types";

type Place = { folder: string; isDone: boolean; own: OwnServers };

const STATUSES: Record<ItemStatus, ToolStatus> = {
  inProgress: "inProgress",
  completed: "completed",
  failed: "failed",
  declined: "rejected",
};

const VERBS = { add: "Write", delete: "Delete", update: "Edit" };

function commandPatch(item: ItemTold, { folder }: Place): ToolPatch {
  const { id, command, cwd, status, aggregatedOutput, exitCode } = commandItem.parse(item);
  const code = exitCode ? said(`Exit code ${exitCode}`) : [];

  return {
    id,
    ...commandLook({ command, cwd }, folder),
    status: STATUSES[status],
    ...(status === "inProgress" ? {} : { content: [...code, ...said(aggregatedOutput)] }),
  };
}

function kindOf(changes: FileChange[]): ToolKind {
  if (changes.length > 0 && changes.every(({ kind }) => kind.type === "delete")) {
    return "delete";
  }

  return "edit";
}

function changeTitle(changes: FileChange[], folder: string): string {
  const [first] = changes;

  if (!first || changes.length > 1) {
    return `Change ${changes.length} files`;
  }

  const { path, kind } = first;
  const from = shortened(resolve(folder, path), folder);

  if (kind.move_path) {
    return `Move ${from} to ${shortened(resolve(folder, kind.move_path), folder)}`;
  }

  return `${VERBS[kind.type]} ${from}`;
}

function changeContent(change: FileChange, folder: string): ToolContent[] {
  const { path, kind } = change;

  const from = shortened(resolve(folder, path), folder);
  const to = kind.move_path && shortened(resolve(folder, kind.move_path), folder);
  const move = to ? said(`Moved ${from} to ${to}`) : [];

  const diffs = diffsOf(change).map((diff): ToolContent => {
    return { kind: "diff", value: { ...diff, path: resolve(folder, diff.path) } };
  });

  return [...move, ...diffs];
}

function changePatch(item: ItemTold, { folder }: Place): ToolPatch {
  const { id, status, changes } = changeItem.parse(item);

  return {
    id,
    title: changeTitle(changes, folder),
    kind: kindOf(changes),
    status: STATUSES[status],
    paths: changes.map(({ path, kind }) => resolve(folder, kind.move_path ?? path)),
    content: changes.flatMap((change) => changeContent(change, folder)),
  };
}

function mcpPatch(item: ItemTold, place: Place): ToolPatch {
  const call = mcpItem.parse(item);
  const { content, images } = resultOf(call);

  return {
    id: call.id,
    ...(ownLook(call, place) ?? mcpLook(call.server, call.tool, call.arguments)),
    ...ownEnd(call, place.own),
    status: STATUSES[call.status],
    ...(content.length > 0 ? { content } : {}),
    ...(images.length > 0 ? { images } : {}),
  };
}

function searchTitle({ query, action }: SearchItem): string {
  if (action?.pattern && action.url) {
    return `Search for \u201C${action.pattern}\u201D in ${action.url}`;
  }

  if (action?.url) {
    return `Fetch ${action.url}`;
  }

  return query ? `Search the web for \u201C${query}\u201D` : "Search the web";
}

function searchPatch(item: ItemTold, { isDone }: Place): ToolPatch {
  const search = searchItem.parse(item);

  return {
    id: search.id,
    title: searchTitle(search),
    kind: "fetch",
    status: isDone ? "completed" : "inProgress",
  };
}

function imagePatch(item: ItemTold, { folder, isDone }: Place): ToolPatch {
  const { id, path } = imageItem.parse(item);
  const whole = resolve(folder, path);

  return {
    id,
    title: `View ${shortened(whole, folder)}`,
    kind: "read",
    status: isDone ? "completed" : "inProgress",
    paths: [whole],
  };
}

export function described(item: ItemTold, place: Place): ToolPatch | undefined {
  switch (item.type) {
    case "commandExecution":
      return commandPatch(item, place);
    case "fileChange":
      return changePatch(item, place);
    case "mcpToolCall":
      return mcpPatch(item, place);
    case "webSearch":
      return searchPatch(item, place);
    case "imageView":
      return imagePatch(item, place);
    default:
      return undefined;
  }
}
