import { cn } from "@nobs/ui-kit-web/cn";
import { Counts } from "@nobs/ui-kit-web/counts";
import { LogRow } from "@nobs/ui-kit-web/log-row";
import { CircleQuestionMarkIcon, LoaderIcon, ShieldIcon } from "lucide-react";

import type { Seen } from "../../link/apply";
import { intend, useSeen } from "../../link/store";
import { toggle, useFold } from "../folds";
import { SeenImages } from "../images/SeenImages";
import { OpenPage } from "../pages/OpenPage";
import { FileLink } from "../../panel/FileLink";
import { Glyph } from "./Glyph";
import { ToolBody } from "./ToolBody";
import { nameOf, pathIn, titleOf, type ToolRow as Row, wordOf } from "./words";

const STATE = "flex shrink-0 items-center gap-1.5 text-small text-muted-foreground";

function colorOf({ asks, outcome }: Row): string {
  if (asks) {
    return asks === "permission" ? "text-warning" : "text-asking";
  }

  return outcome === "failed" ? "text-destructive-foreground" : "";
}

function State({ row, inTurn }: { row: Row; inTurn: boolean }) {
  const word = wordOf(row, inTurn);
  const Mark = row.asks === "permission" ? ShieldIcon : CircleQuestionMarkIcon;

  if (word === undefined) {
    return row.outcome === "running" ? (
      <LoaderIcon aria-hidden className="size-3.5 shrink-0 animate-spin text-muted-foreground" />
    ) : null;
  }

  return (
    <span className={cn(STATE, colorOf(row))}>
      {row.asks && <Mark aria-hidden className="size-3.5" />}
      {word}
    </span>
  );
}

function Title({ row: { title, path, file } }: { row: Row }) {
  const place = path === null && file !== null ? pathIn(title, file) : null;

  if (!place || file === null) {
    return title;
  }

  return (
    <>
      {title.slice(0, place.start)}
      <FileLink path={file}>{title.slice(place.start, place.end)}</FileLink>
      {title.slice(place.end)}
    </>
  );
}

function Label({ row }: { row: Row }) {
  const { path, file } = row;

  return (
    <span className="readable cursor-pointer">
      <Title row={{ ...row, title: titleOf(row) }} />
      {path !== null && (
        <span className="ms-2">
          {file === null ? path : <FileLink path={file}>{path}</FileLink>}
        </span>
      )}
    </span>
  );
}

function isAtWork({ scope, standing, details }: Seen): boolean {
  const id = scope?.subAgent ?? null;

  if (id === null) {
    return standing.inTurn;
  }

  return details?.subAgents.find((one) => one.id === id)?.state === "working";
}

export function ToolRow({ entry, row }: { entry: number; row: Row }) {
  const isOpen = useFold(entry);
  const inTurn = useSeen(isAtWork);
  const { thread } = row;

  return (
    <>
      <LogRow
        icon={<Glyph isFailed={row.outcome === "failed"} tool={row.tool} />}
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
            <State inTurn={inTurn} row={row} />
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
