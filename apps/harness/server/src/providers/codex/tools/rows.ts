import { log } from "../../../log";
import type { ToolContent, ToolPatch } from "../../../protocol";
import type { Sink } from "../../provider";
import type { ItemTold } from "../link/types";
import { described } from "./describe";
import { type OwnServers, isShowPage } from "./own";
import { said } from "./results";

type Live = { patch: ToolPatch; server: unknown; tool: unknown };
const GOES_ON = "It goes on in the background.";

type Ending = Pick<ToolPatch, "status" | "content" | "paths" | "input">;
type Place = { folder: string; sink: Sink };

export class Rows {
  own: OwnServers = new Map();
  private readonly live = new Map<string, Live>();
  private readonly notes = new Map<string, ToolContent[]>();
  private readonly endings = new Map<string, Ending>();
  private readonly ended = new Set<string>();

  constructor(private readonly place: Place) {}

  get folder(): string {
    return this.place.folder;
  }

  item(item: ItemTold, isDone: boolean): boolean {
    if (item.type === "mcpToolCall" && isShowPage(item, this.own)) {
      return true;
    }

    const told = described(item, { folder: this.folder, isDone, own: this.own });

    if (!told) {
      return false;
    }

    const patch = { ...told, ...(isDone ? this.endings.get(told.id) : {}) };

    const notes = this.notes.get(patch.id) ?? [];
    const content = [...notes, ...(patch.content ?? [])];

    this.show(content.length > 0 ? { ...patch, content } : patch);

    if (isDone) {
      this.live.delete(patch.id);
      this.notes.delete(patch.id);
      this.endings.delete(patch.id);
      this.ended.add(patch.id);
    } else {
      this.live.set(patch.id, { patch, server: item.server, tool: item.tool });
    }

    return true;
  }

  show(patch: ToolPatch): void {
    this.place.sink({ event: "tool", data: patch });
  }

  find(id: string): ToolPatch | undefined {
    return this.live.get(id)?.patch;
  }

  ofCall(server: string, tool: string): ToolPatch | undefined {
    const calls = [...this.live.values()].filter((row) => {
      return row.server === server && row.tool === tool;
    });

    return calls.length === 1 ? calls[0]?.patch : undefined;
  }

  note(patch: ToolPatch, notes: ToolContent[]): void {
    if (this.ended.has(patch.id)) {
      log("codex: a review of a finished item was skipped");

      return;
    }

    const live = this.find(patch.id);

    this.notes.set(patch.id, notes);

    if (live) {
      this.show({ id: patch.id, content: [...notes, ...(live.content ?? [])] });
    } else {
      this.show({ ...patch, content: notes });
    }
  }

  endsAs(id: string, ending: Ending): void {
    this.endings.set(id, ending);
  }

  settle(id: string, isAllowed: boolean): void {
    if (!isAllowed) {
      this.show({ id, status: "rejected" });
    } else if (!this.live.has(id)) {
      this.show({ id, status: "completed" });
    }
  }

  goOn(ids: string[]): void {
    for (const id of ids.filter((going) => this.live.has(going))) {
      this.show({ id, status: "completed", content: said(GOES_ON) });
      this.live.delete(id);
    }
  }

  withdraw(): void {
    for (const id of this.live.keys()) {
      this.show({ id, status: "withdrawn" });
    }

    this.clear();
  }

  clear(): void {
    this.live.clear();
    this.notes.clear();
    this.endings.clear();
    this.ended.clear();
  }
}
