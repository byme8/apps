import type { FileDiff } from "../../../../protocol";
import type { SymbolChange } from "../../../../symbols";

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
