import type { Answer } from "../../../protocol";
import type { Sink } from "../../provider";
import { SubAgentList } from "../../sub-agents";
import type { FrameId, ItemTold } from "../link/types";
import { ofThread } from "../link/types";
import { type Notices, REQUEST_RESOLVED } from "../session/notices";
import type { Caller } from "../symbols/caller";
import type { Rows } from "../tools/rows";
import { Child, type ChildDesk } from "./child";
import { Early } from "./early";
import { type Named, childrenTold } from "./told";

type Party = Caller & { readonly notices: Notices };

type Desk = Omit<ChildDesk, "list" | "item" | "isStopping" | "nextRequest"> & {
  thread: () => string;
  main: () => Party;
  isOver: () => boolean;
};

const CLOSED = "thread/closed";
const UNNAMED = "a sub-agent";

export class Children {
  private readonly children = new Map<string, Child>();
  private readonly early = new Early();
  private readonly list: SubAgentList;
  private isStopping = false;
  private lastRequest = 0;

  constructor(private readonly desk: Desk) {
    const sink: Sink = (update) => {
      desk.sink(update);

      if (update.event === "subAgents") {
        const isWorking = update.data.list.some(({ state }) => state === "working");

        desk.background.set("children", isWorking);
      }
    };

    this.list = new SubAgentList(sink);
  }

  readonly noticed = (method: string, params: unknown): void => {
    if (method === REQUEST_RESOLVED) {
      this.parties().forEach(({ notices }) => {
        notices.take(method, params);
      });

      return;
    }

    const thread = ofThread.safeParse(params).data?.threadId;
    const main = this.desk.thread();

    if (thread === undefined || thread === main) {
      this.desk.main().notices.take(method, params);

      return;
    }

    const child = this.children.get(thread);

    if (child && method === CLOSED) {
      child.closed();
    } else if (child) {
      child.notices.take(method, params);
    } else if (main) {
      this.early.keep(thread, { method, params });
    }
  };

  readonly asked = (frame: FrameId, method: string, params: unknown): boolean => {
    const thread = ofThread.safeParse(params).data?.threadId ?? "";
    const { requests } = this.children.get(thread) ?? this.desk.main();

    return requests.take(frame, method, params);
  };

  callerOf(agent: string | undefined): Caller | undefined {
    return agent === undefined ? this.desk.main() : this.children.get(agent);
  }

  item(rows: Rows, item: ItemTold, isDone: boolean): boolean {
    const told = childrenTold(item, isDone, (id) => this.children.get(id)?.name);

    if (!told) {
      return false;
    }

    if (told.row) {
      rows.show(told.row);
    }

    told.named.forEach((named) => {
      this.named(named);
    });

    return true;
  }

  answer(request: number, choice: string): void {
    for (const { requests } of this.parties()) {
      requests.answer(request, choice);
    }
  }

  reply(request: number, answers: Answer[] | null): void {
    for (const { requests } of this.parties()) {
      requests.questions.reply(request, answers);
    }
  }

  nextRequest(): number {
    this.lastRequest += 1;

    return this.lastRequest;
  }

  goOn(): void {
    this.isStopping = false;
    this.list.forgetEnded();
  }

  async stop(): Promise<void> {
    this.isStopping = true;

    const working = [...this.children.values()].filter(({ id }) => this.list.isWorking(id));

    await Promise.all(working.map((child) => child.stop()));
  }

  showAgain(): void {
    for (const { requests } of this.children.values()) {
      requests.showAgain();
    }
  }

  lost(): void {
    for (const { requests } of this.parties()) {
      requests.forget();
    }

    this.list.stopAll();
  }

  private parties(): Party[] {
    return [this.desk.main(), ...this.children.values()];
  }

  private named({ id, name = UNNAMED, isNew }: Named): void {
    if (id === this.desk.thread() || this.children.has(id)) {
      return;
    }

    const child = new Child(id, name, {
      ...this.desk,
      list: this.list,
      item: (rows, item, isDone) => this.item(rows, item, isDone),
      nextRequest: () => this.nextRequest(),
      isStopping: () => this.isStopping || this.desk.isOver(),
    });

    this.children.set(id, child);

    if (isNew) {
      child.begin();
    }

    for (const { method, params } of this.early.take(id)) {
      this.noticed(method, params);
    }
  }
}
