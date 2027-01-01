import { Counts } from "@nobs/ui-kit-web/counts";
import { LogRow } from "@nobs/ui-kit-web/log-row";

import { intend, useSeen } from "../../link/store";
import { toggle, useFold } from "../folds";
import { SeenImages } from "../images/SeenImages";
import { OpenPage } from "../pages/OpenPage";
import { isAtWork } from "./atWork";
import { Glyph } from "./Glyph";
import { Label } from "./Label";
import { State } from "./State";
import { ToolBody } from "./ToolBody";
import { nameOf, type ToolRow as Row, wordOf } from "./words";
import { WorkerRow } from "./worker/WorkerRow";

type ToolRowProps = { entry: number; row: Row };

function CallRow({ entry, row }: ToolRowProps) {
  const isOpen = useFold(entry);
  const inTurn = useSeen(isAtWork);
  const { thread, asks, outcome } = row;

  return (
    <>
      <LogRow
        icon={<Glyph isFailed={outcome === "failed"} tool={row.tool} />}
        isOpen={thread === null ? isOpen : undefined}
        label={<Label row={row} />}
        name={nameOf(row, inTurn)}
        onPress={() => {
          if (thread === null) {
            toggle(entry);
          } else {
            intend({ kind: "open", thread });
          }
        }}
        trailing={
          <>
            {row.counts && <Counts counts={row.counts} />}
            {row.opens !== null && <OpenPage path={row.opens} />}
            <State
              asks={asks}
              isBad={outcome === "failed"}
              isBusy={outcome === "running"}
              word={wordOf(row, inTurn)}
            />
          </>
        }
      >
        <div className="ms-1 mt-0.5 pb-3.5">
          <ToolBody entry={entry} room="row" />
        </div>
      </LogRow>
      {row.images && <SeenImages images={row.images} />}
    </>
  );
}

export function ToolRow({ entry, row }: ToolRowProps) {
  const { run } = row;

  return run ? (
    <WorkerRow entry={entry} row={row} run={run} />
  ) : (
    <CallRow entry={entry} row={row} />
  );
}
