import { logError } from "../../../log";
import { RequestError } from "../../../protocol";
import type { Sink } from "../../provider";
import type { TaskEnd, TaskList } from "../../tasks";
import type { Link } from "../link/link";
import { type ItemTold, terminalStopped, terminalsListed } from "../link/types";
import { type ItemStatus, commandItem } from "../tools/types";
import { withoutShell } from "../tools/words";
import { type Ending, commandEnding } from "./told";

type Party = { thread: string; agent?: string | undefined };

type Result = { exitCode?: number | null | undefined; output?: string | null | undefined };

type Command = Party & {
  id: string;
  process: string;
  command: string;
  started: number;
  isBehind: boolean;
  isStopping: boolean;
  wasMissing: boolean;
};

type Desk = {
  sink: Sink;
  link: () => Link;
  list: TaskList;
  ended: (ending: Ending) => void;
};

const TERMINATE = "thread/backgroundTerminals/terminate";
const LIST = "thread/backgroundTerminals/list";
const LOOK_MS = 5_000;

const ENDS: Record<ItemStatus, TaskEnd> = {
  completed: "done",
  failed: "failed",
  declined: "stopped",
  inProgress: "ended",
};

export class BackgroundCommands {
  private readonly running = new Map<string, Command>();
  private readonly list: TaskList;
  private look: NodeJS.Timeout | undefined;

  constructor(private readonly desk: Desk) {
    this.list = desk.list;
  }

  started(party: Party, item: ItemTold): void {
    const { id, command, processId: process } = commandItem.parse(item);

    if (process) {
      this.running.set(id, {
        ...party,
        id,
        process,
        command: withoutShell(command),
        started: Date.now(),
        isBehind: false,
        isStopping: false,
        wasMissing: false,
      });
    }
  }

  completed(item: ItemTold, isTold: boolean): void {
    const { id, status, exitCode, aggregatedOutput } = commandItem.parse(item);
    const known = this.running.get(id);

    if (known && isTold) {
      const state = known.isStopping ? "stopped" : ENDS[status];

      this.end(known, state, { exitCode, output: aggregatedOutput });

      if (known.isStopping && !known.agent) {
        this.desk.sink({ event: "tool", data: { id, status: "completed" } });
      }
    } else {
      this.running.delete(id);
      this.list.ended(id, ENDS[status]);
    }
  }

  threadClosed(thread: string): void {
    for (const command of [...this.running.values()]) {
      if (command.thread === thread) {
        this.end(command, "ended", {});
      }
    }
  }

  turnEnded(thread: string): string[] {
    const left = [...this.running.values()].filter((command) => {
      return command.thread === thread && !command.isBehind;
    });

    for (const command of left) {
      const { id, command: name, agent, started } = command;

      command.isBehind = true;
      this.list.add({ id, kind: "command", name, agent, started });
    }

    this.lookLater();

    return left.map(({ id }) => id);
  }

  async stop(task: string): Promise<void> {
    const command = this.running.get(task);

    if (!command?.isBehind) {
      throw new RequestError("badRequest", "Codex has no such task.");
    }

    command.isStopping = true;

    const { thread: threadId, process: processId } = command;
    const params = { threadId, processId };
    const told = await this.desk.link().request(TERMINATE, params, terminalStopped);

    if (!told.terminated && (await this.runningIn(threadId)).has(task)) {
      command.isStopping = false;
      throw new RequestError("badRequest", "Codex could not stop this command.");
    }
  }

  lost(): void {
    clearTimeout(this.look);
    this.running.clear();
  }

  private end(known: Command, state: TaskEnd, { exitCode, output }: Result): void {
    const { id, command, agent } = known;

    this.running.delete(id);
    this.list.ended(id, state);

    this.desk.ended(
      commandEnding({
        command,
        agent,
        state,
        exitCode: exitCode ?? undefined,
        output: output ?? undefined,
      }),
    );
  }

  private lookLater(): void {
    clearTimeout(this.look);

    if (this.behind().length > 0) {
      this.look = setTimeout(() => void this.compare(), LOOK_MS);
    }
  }

  private async compare(): Promise<void> {
    try {
      for (const thread of new Set(this.behind().map((command) => command.thread))) {
        await this.compareIn(thread);
      }
    } catch (error) {
      logError("codex: the list of background commands", error);
    }

    this.lookLater();
  }

  private async compareIn(thread: string): Promise<void> {
    const asked = this.behind().filter((command) => command.thread === thread);
    const running = await this.runningIn(thread);

    for (const command of asked) {
      const isMissing = !running.has(command.id) && this.running.has(command.id);

      if (isMissing && command.wasMissing) {
        this.end(command, command.isStopping ? "stopped" : "ended", {});
      }

      command.wasMissing = isMissing;
    }
  }

  private async runningIn(threadId: string): Promise<Set<string>> {
    const link = this.desk.link();
    const ids = new Set<string>();
    let cursor: string | null | undefined;

    do {
      const params = { threadId, ...(cursor ? { cursor } : {}) };

      const { data, nextCursor } = await link.request(LIST, params, terminalsListed);

      for (const { itemId } of data) {
        ids.add(itemId);
      }

      cursor = nextCursor;
    } while (cursor);

    return ids;
  }

  private behind(): Command[] {
    return [...this.running.values()].filter(({ isBehind }) => isBehind);
  }
}
