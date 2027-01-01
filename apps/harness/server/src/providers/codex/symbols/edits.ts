import { logError } from "../../../log";
import type { Ask, Called, FileDiff, ToolContent } from "../../../protocol";
import type { Level } from "../../../protocol/agents";
import type { SymbolChange } from "../../../symbols";
import { type CheckedEdit, UNCHECKED_EDIT, checkedEdit } from "../../permissions/edit-check";
import type { Origin, ToolServer } from "../../tools/shared";
import { symbolEdit } from "../../tools/symbols/edit";
import { editLook } from "../tools/source-looks";
import type { Caller, CallerOf } from "./caller";

type Desk = { ask: Ask; session: string; callerOf: CallerOf };

const MODE_OF: Record<Level, string> = {
  plan: "plan",
  asks: "default",
  edits: "acceptEdits",
  reviewed: "auto",
  free: "bypassPermissions",
};

const IN_PLAN =
  "Nothing was written: no file is changed in Plan. Describe the change in your plan; the user " +
  "changes the mode when it is to be made.";

const NO_CALLER =
  "Nothing was written: Harness does not know which agent made this call, or in which folder.";

const REFUSED =
  "Nothing was written: the user refused this edit. Do not try another way; ask what to do " +
  "instead.";

const STOPPED = "Nothing was written: the user stopped the turn.";

const failed = (text: string): Called => ({ text, failed: true });

function diffsOf(files: FileDiff[]): ToolContent[] {
  return files.map((value) => ({ kind: "diff", value }));
}

function writtenLook(files: FileDiff[]) {
  return { paths: files.map(({ path }) => path), input: [], content: diffsOf(files) };
}

function mustAsk(level: Level, { answer }: CheckedEdit): boolean {
  return answer === "ask" || level === "asks";
}

type Planned = Exclude<CheckedEdit, { answer: "deny" }>;

type Wanted = {
  call: string;
  folder: string;
  level: Level;
  changes: SymbolChange[];
  signal: AbortSignal | undefined;
};

async function problemOf(
  { rows, requests }: Caller,
  checked: Planned,
  { call, folder, level, changes, signal }: Wanted,
): Promise<string | undefined> {
  if (!mustAsk(level, checked)) {
    return requests.signal.aborted ? STOPPED : undefined;
  }

  const paths = checked.files.map(({ path }) => path);
  const content = diffsOf(checked.files);
  const look = { id: call, ...editLook(changes, folder), paths, content };
  const said = await requests.askOwn(look, signal);

  if (said === "yes") {
    return undefined;
  }

  rows.endsAs(call, { status: said === "no" ? "rejected" : "withdrawn", input: [], content });

  return said === "no" ? REFUSED : STOPPED;
}

async function edit(
  { ask, session, callerOf }: Desk,
  changes: SymbolChange[],
  { call, agent, folder, signal }: Origin,
): Promise<Called> {
  const caller = callerOf(agent);

  if (call === undefined || folder === undefined || !caller) {
    return failed(NO_CALLER);
  }

  const level = caller.level();

  if (level === "plan") {
    return failed(IN_PLAN);
  }

  const checked = await checkedEdit({ ask, session, folder, mode: MODE_OF[level] }, changes);

  if (checked.answer === "deny") {
    return failed(checked.reason ?? UNCHECKED_EDIT);
  }

  const problem = await problemOf(caller, checked, { call, folder, level, changes, signal });

  if (problem !== undefined) {
    return failed(problem);
  }

  const approved = checked.files.map(({ path }) => path);
  const answer = await ask.call({ kind: "editSymbols", folder, changes, approved });

  if (!answer.failed) {
    caller.rows.endsAs(call, writtenLook(answer.files ?? []));
  }

  return answer;
}

export function editServer(desk: Desk): ToolServer {
  return symbolEdit(async (changes, origin) => {
    try {
      return await edit(desk, changes, origin);
    } catch (error) {
      logError("codex: a symbol edit", error);

      return failed(UNCHECKED_EDIT);
    }
  });
}
