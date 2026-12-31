import { tmpdir } from "node:os";
import { join } from "node:path";

import { logError } from "../../log";
import { startRun } from "../../workers/run";
import { prepare } from "../../workers/script";
import type { Happening, Run, RunPatch, RunState } from "../../workers/types";
import type { TaskEnd } from "../tasks";
import type { FakeRun, GoingOn, RunGroup } from "./script/step";
import type { Pace } from "./session/pace";
import type { Stage } from "./session/stage";

export const IN_FOLDER = "<folder>";

const ENDS: Partial<Record<RunState, TaskEnd>> = { ok: "done", stopped: "stopped" };

type Asked = { id: string; run: FakeRun; stage: Stage; pace: Pace };
type Played = Asked & { started: number };

export function aboutRun({ id, name, script }: FakeRun): RunPatch {
  return { id, name, script };
}

function placed(event: Happening, stage: Stage): Happening {
  if (event.type === "changed") {
    const files = event.files.map((file) => ({ ...file, path: stage.placed(file.path) }));

    return { ...event, files };
  }

  if (event.type === "refused") {
    return { ...event, what: event.what.replace(IN_FOLDER, stage.placed(".")) };
  }

  return event;
}

async function playGroups({ id, stage, pace }: Played, groups: RunGroup[]): Promise<void> {
  for (const { after, events } of groups) {
    await pace.pause(after);

    const at = Date.now();
    const run = { events: events.map((event) => ({ at, ...placed(event, stage) })) };

    stage.sink({ event: "tool", data: { id, run } });
  }
}

async function handOver({ id, run, stage }: Played, report: string): Promise<void> {
  if (!stage.living.aborted) {
    await stage.ask.call({ kind: "runEnded", run: id, name: run.name, report });
  }
}

async function playBehind(played: Played, { after, report }: GoingOn): Promise<void> {
  const { id, run, stage, started } = played;
  const stopping = new AbortController();

  stage.shells.beginRun({ id, name: run.name, started }, () => stopping.abort());

  try {
    const pace = played.pace.outliving(AbortSignal.any([stage.living, stopping.signal]));

    await playGroups({ ...played, pace }, run.groups.slice(after));
    stage.shells.endRun(id, "done");
    await handOver(played, report);
  } catch (error) {
    if (stopping.signal.aborted || stage.living.aborted) {
      const end = { type: "end", state: "stopped", ms: Date.now() - started } as const;

      stage.sink({ event: "tool", data: { id, run: { events: [{ at: Date.now(), ...end }] } } });
      stage.shells.endRun(id, "stopped");
    } else {
      logError("a run that went on", error);
    }
  } finally {
    stage.countRun(-1);
  }
}

async function runBehind(played: Played, real: Run): Promise<void> {
  const { id, run, stage, started } = played;

  stage.shells.beginRun({ id, name: run.name, started }, () => void real.stop());

  const { state, report } = await real.ended;

  stage.shells.endRun(id, ENDS[state] ?? "failed");

  if (state !== "stopped") {
    await handOver(played, report);
  }

  stage.countRun(-1);
}

async function playReal(played: Played, after: number): Promise<string> {
  const { id, run, stage, pace } = played;
  const cwd = stage.placed(".");
  const policy = { ruleFiles: [], ownFolders: [], closed: [], fileRules: {} };

  const real = startRun(await prepare(run.script), {
    id,
    cwd,
    files: join(tmpdir(), "harness-fake-runs", String(process.pid), id),
    policy,
    onEvents: (events) => stage.sink({ event: "tool", data: { id, run: { events } } }),
    onShells: (shells) => stage.sink({ event: "runShells", data: { shells } }),
  });

  const stop = () => void real.stop();

  pace.signal.addEventListener("abort", stop, { once: true });

  const waited = new Promise<undefined>((resolve) => {
    setTimeout(() => resolve(undefined), after);
  });

  const ended = await Promise.race([real.ended, waited]);
  const going = ended ? undefined : real.goOn();

  pace.signal.removeEventListener("abort", stop);

  if (going === undefined) {
    return (await real.ended).report;
  }

  stage.countRun(1);
  void runBehind(played, real);

  return going;
}

export async function playCall(asked: Asked): Promise<string | undefined> {
  const played = { ...asked, started: Date.now() };
  const { run, stage } = played;
  const { goesOn, realAfter } = run;

  if (realAfter !== undefined) {
    return playReal(played, realAfter);
  }

  await playGroups(played, run.groups.slice(0, goesOn?.after));

  if (goesOn) {
    stage.countRun(1);
    void playBehind(played, goesOn);
  }

  return goesOn?.said;
}
