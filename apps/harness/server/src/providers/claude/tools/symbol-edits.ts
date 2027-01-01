import type { Ask, Called, FileDiff } from "../../../protocol";
import type { SymbolChange } from "../../../symbols";
import { EDIT, EDIT_SERVER, symbolEdit } from "../../tools/symbols/edit";
import { nameIn, serversOf } from "./harness-tools";
import { callId } from "./symbols";

export const EDIT_TOOL = nameIn(EDIT_SERVER, EDIT);

const NOT_PLANNED: Called = {
  text: "Nothing was written: this is not the edit that Harness has checked. Call edit again.",
  failed: true,
};

export type PlannedEdit = {
  folder: string;
  changes: SymbolChange[];
  files: FileDiff[];
  offersAlways: boolean;
};

type Kept = PlannedEdit & { isStarted: boolean; written: FileDiff[] };

export class SymbolEdits {
  private readonly kept = new Map<string, Kept>();

  plan(id: string, edit: PlannedEdit): void {
    this.kept.set(id, { ...edit, isStarted: false, written: [] });
  }

  planned(id: string): PlannedEdit | undefined {
    return this.kept.get(id);
  }

  start(id: string, changes: SymbolChange[]): PlannedEdit | undefined {
    const edit = this.kept.get(id);

    const isApproved =
      edit && !edit.isStarted && JSON.stringify(edit.changes) === JSON.stringify(changes);

    if (!isApproved) {
      return undefined;
    }

    edit.isStarted = true;

    return edit;
  }

  wrote(id: string, files: FileDiff[]): void {
    const edit = this.kept.get(id);

    if (edit) {
      edit.written = files;
    }
  }

  take(id: string): FileDiff[] | undefined {
    const edit = this.kept.get(id);

    this.kept.delete(id);

    return edit?.isStarted ? edit.written : undefined;
  }

  clear(): void {
    this.kept.clear();
  }
}

export function symbolEditServers(ask: Ask, edits: SymbolEdits) {
  const server = symbolEdit(async (changes, { call }) => {
    const edit = call === undefined ? undefined : edits.start(call, changes);

    if (call === undefined || !edit) {
      return NOT_PLANNED;
    }

    const { folder, files } = edit;
    const approved = files.map(({ path }) => path);
    const answer = await ask.call({ kind: "editSymbols", folder, changes: edit.changes, approved });

    edits.wrote(call, answer.files ?? []);

    return answer;
  });

  return serversOf(server, (extra) => {
    const call = callId(extra);

    return call === undefined ? {} : { call };
  });
}
