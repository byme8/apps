import type { Ask, Update } from "../../../protocol";
import type { Level } from "../../../protocol/agents";
import { RUN_ID } from "../../../workers/keeping";
import type { RunSettings } from "../../../workers/types";
import { type Fields, text } from "../../fields";
import type { Sink } from "../../provider";
import { type Answer, type Origin, type ToolServer, answerOf } from "../../tools/shared";
import { Behind } from "../../tools/workers/behind";
import { Workers, scriptProblem } from "../../tools/workers/runs";
import { RUN_WORKER, workerServer } from "../../tools/workers/tools";
import type { Background } from "../background/background";
import { TURN_ENDED } from "../permissions/requests";
import { workerLook } from "../tools/source-looks";
import type { Caller, CallerOf } from "./caller";

type Desk = {
  ask: Ask;
  session: string;
  sink: Sink;
  callerOf: CallerOf;
  background: () => Background;
  runs: RunSettings;
};

const ASKED: readonly Level[] = ["plan", "asks", "edits"];

const NO_CALLER =
  "Nothing was run: Harness does not know which agent made this call, or in which folder.";

const REFUSED =
  "Nothing was run: the user refused this script. Do not try another way; ask what to do " +
  "instead.";

const STOPPED = "Nothing was run: the user stopped the turn.";

function endsOf({ requests }: Caller, call: AbortSignal | undefined) {
  const { signal } = requests;
  const stopped = new AbortController();
  const sooner = new AbortController();

  const end = () => {
    const isOnlyOver = signal.reason === TURN_ENDED;

    (isOnlyOver ? sooner : stopped).abort();
  };

  if (signal.aborted) {
    end();
  } else {
    signal.addEventListener("abort", end, { once: true });
  }

  return {
    signal: AbortSignal.any([stopped.signal, ...(call ? [call] : [])]),
    sooner: sooner.signal,
  };
}

const failed = (reason: string): Answer => ({ ...answerOf(reason), isError: true });

export class CodexWorkers {
  private readonly callers = new Map<string, Caller>();
  private readonly going = new Set<string>();
  private readonly workers: Workers;
  private readonly behind: Behind;

  constructor(private readonly desk: Desk) {
    const { ask, session, sink, background, runs } = desk;

    this.behind = new Behind({
      began: (run) => {
        this.going.add(run.id);
        background().tasks.add(run);
      },
      ended: (id, state) => {
        this.going.delete(id);
        this.callers.delete(id);
        background().tasks.ended(id, state);
      },
      counted: (count) => {
        background().set("runs", count > 0);
      },
      leave: (shells) => {
        sink({ event: "runShells", data: { shells } });
      },
    });

    this.workers = new Workers(session, runs, {
      ask,
      behind: this.behind,
      sink: this.told,
      symbols: true,
      tell: (reported) => background().runTold(reported),
    });
  }

  server(): ToolServer {
    const server = workerServer(this.workers);

    const tools = server.tools.map((tool) =>
      tool.name === RUN_WORKER ? { ...tool, call: this.run } : tool,
    );

    return { ...server, tools };
  }

  stopRun(id: string): boolean {
    return this.behind.stop(id);
  }

  stop(): void {
    this.workers.stop();
  }

  private readonly told = (update: Update): void => {
    if (update.event === "tool") {
      this.callers.get(update.data.id)?.rows.show(update.data);
    }
  };

  private readonly run = async (given: Fields, origin: Origin): Promise<Answer> => {
    const { call, agent, folder } = origin;
    const caller = this.desk.callerOf(agent);

    if (call === undefined || !RUN_ID.test(call) || folder === undefined || !caller) {
      return failed(NO_CALLER);
    }

    const asked = { name: text(given.name) ?? "", script: text(given.script) ?? "" };
    const problem = await scriptProblem(asked.script);

    if (problem !== undefined) {
      return failed(problem);
    }

    const { requests, rows } = caller;

    if (ASKED.includes(caller.level())) {
      const look = { id: call, ...workerLook(call, given) };
      const said = await requests.askOwn(look, origin.signal);

      if (said !== "yes") {
        rows.endsAs(call, { status: said === "no" ? "rejected" : "withdrawn" });

        return failed(said === "no" ? REFUSED : STOPPED);
      }
    }

    this.callers.set(call, caller);

    try {
      const { signal, sooner } = endsOf(caller, origin.signal);

      return await this.workers.run(asked, { ...origin, signal }, sooner);
    } finally {
      if (!this.going.has(call)) {
        this.callers.delete(call);
      }
    }
  };
}
