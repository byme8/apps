import { LogRow } from "@nobs/ui-kit-web/log-row";
import { useMemo } from "react";

import { useNow } from "../../../details/clock";
import { useBody, useSeen } from "../../../link/store";
import type { Body, WorkerRun } from "../../../link/types";
import { toggle, useFold } from "../../folds";
import { isAtWork } from "../atWork";
import { Glyph } from "../Glyph";
import { State } from "../State";
import { ToolBody } from "../ToolBody";
import { titleOf, type ToolRow } from "../words";
import { ChangedFiles } from "./ChangedFiles";
import { Time } from "./Line";
import { Meter } from "./Meter";
import { Fault, Gathered } from "./Notes";
import { Steps } from "./Steps";
import { type Tree, treeOf } from "./tree";
import {
  type Asked,
  changedIn,
  detailOf,
  endsAt,
  endWord,
  isBad,
  refusedIn,
  spokenName,
} from "./words";

const UNDER_LABEL = "ps-8 pe-6";

type RunProps = {
  run: WorkerRun;
  tree: Tree;
  isWhole: boolean;
  until: number | null;
  report: string | null;
};

function reportIn(body: Body | undefined): string | null {
  const texts = body?.parts.map((part) => (part.kind === "text" ? part.text : ""));

  return texts?.join("\n") ?? null;
}

function Inside({ run: { leftOut }, tree: { nodes, error }, ...look }: RunProps) {
  return (
    <div className={UNDER_LABEL}>
      {leftOut > 0 && <Gathered text={`${leftOut} earlier entries were not kept`} />}
      {nodes.length > 0 && <Steps {...look} nodes={nodes} />}
      {error !== null && <Fault text={error} />}
    </div>
  );
}

function Label({ row, detail }: { row: ToolRow; detail: string }) {
  return (
    <span className="readable cursor-pointer">
      {titleOf(row)}
      {detail !== "" && <span className="ms-2 opacity-80">{detail}</span>}
    </span>
  );
}

type OutcomeProps = { asked: Asked; isBad: boolean; until: number | null };

function Outcome({ asked, isBad, until }: OutcomeProps) {
  const { row, run } = asked;
  const isRunning = run.state === "running";
  const refused = refusedIn(run);
  const changed = changedIn(run);
  const passed = until === null || run.started === null ? null : Math.max(until - run.started, 0);

  return (
    <>
      {isRunning && run.progress && <Meter progress={run.progress} />}
      {refused !== null && (
        <span className="shrink-0 text-destructive-foreground text-small">{refused}</span>
      )}
      {changed !== null && (
        <span className="shrink-0 text-muted-foreground text-small">{changed}</span>
      )}
      <State
        asks={row.asks}
        isBad={isBad}
        isBusy={isRunning || (run.state === "asked" && row.outcome === "running")}
        word={endWord(asked)}
      />
      <Time isRunning={isRunning} ms={passed} />
    </>
  );
}

type WorkerRowProps = { entry: number; row: ToolRow; run: WorkerRun };

export function WorkerRow({ entry, row, run }: WorkerRowProps) {
  const isOpen = useFold(entry);
  const inTurn = useSeen(isAtWork);
  const isRunning = run.state === "running";
  const now = useNow(isRunning);
  const report = reportIn(useBody(entry));
  const tree = useMemo(() => treeOf(run), [run]);
  const until = endsAt(run, now);
  const asked = { row, run, inTurn };
  const detail = detailOf(row, run, tree);
  const bad = isBad(row, run);
  const listed = useMemo(() => new Set(run.changes?.files.map(({ path }) => path)), [run]);

  return (
    <>
      <LogRow
        icon={<Glyph isFailed={bad} tool={row.tool} />}
        isOpen={isOpen}
        label={<Label detail={detail} row={row} />}
        name={spokenName(asked, detail)}
        onPress={() => toggle(entry)}
        trailing={<Outcome asked={asked} isBad={bad} until={until} />}
      >
        <Inside isWhole report={report} run={run} tree={tree} until={until} />
        {run.changes && (
          <div className={UNDER_LABEL}>
            <ChangedFiles changes={run.changes} entry={entry} />
          </div>
        )}
        <div className="ms-1 mt-1.5 pb-3.5">
          <ToolBody entry={entry} listed={listed} room="row" />
        </div>
      </LogRow>
      {!isOpen && run.state !== "ok" && (
        <Inside isWhole={false} report={report} run={run} tree={tree} until={until} />
      )}
    </>
  );
}
