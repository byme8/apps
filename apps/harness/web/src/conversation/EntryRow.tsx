import { cn } from "@nobs/ui-kit-web/cn";
import { type ReactNode, type RefObject, useLayoutEffect, useRef } from "react";

import { SentCards } from "../cite/SentCards";
import { useRow, useSeen } from "../link/store";
import type { Row } from "../link/types";
import { PageFrame } from "../page/PageFrame";
import { AgentMessage } from "./agents/AgentMessage";
import { CompactionRow } from "./CompactionRow";
import { ContextRow } from "./context/ContextRow";
import { toggleRun, useIsRunOpen } from "./folds";
import { Divider } from "./Divider";
import { pushedDown } from "./following";
import { SeenInRun } from "./images/SeenImages";
import { SentImages } from "./images/SentImages";
import { NotesRow } from "./notes/NotesRow";
import { PinReply } from "./marks/PinReply";
import { Plan } from "./Plan";
import { placesOf } from "./runs";
import { spaceAbove } from "./spacing";
import { CopyReply } from "./text/CopyReply";
import { Markdown } from "./text/Markdown";
import { MessageFoot } from "./text/MessageFoot";
import { Posted } from "./text/Posted";
import { Thought } from "./Thought";
import { RunRow } from "./tools/RunRow";
import { ToolRow } from "./tools/ToolRow";

const NOTE = "readable px-1 whitespace-pre-wrap wrap-anywhere text-muted-foreground text-small";

const BUBBLE = [
  "readable max-w-[85%] whitespace-pre-wrap wrap-anywhere rounded-composer bg-secondary px-3.5",
  "py-2 text-reading",
].join(" ");

type TextRow = Extract<Row, { kind: "text" }>;
type EntryProps = { entry: number; before?: number | undefined };

function Reply({ entry, row: { text, at } }: { entry: number; row: TextRow }) {
  const endsTurn = useSeen(({ order, shape }) => placesOf(order, shape).ends.has(entry));

  return (
    <div className="group/reply">
      <div className="markdown readable px-1" data-reply="">
        <Markdown text={text} />
      </div>
      {endsTurn && (
        <div className="mt-1 -ms-0.5 flex items-center">
          <CopyReply text={text.trim()} what="Copy the response" />
          {at !== undefined && <Posted at={at} />}
          <PinReply entry={entry} text={text} />
        </div>
      )}
    </div>
  );
}

function OwnMessage({ row }: { row: TextRow }) {
  const { text, from, images, cited } = row;

  if (from) {
    return <AgentMessage from={from} row={row} />;
  }

  return (
    <div className="flex flex-col items-end gap-1">
      {images.length > 0 && <SentImages images={images} />}
      {(text !== "" || cited.length > 0 || images.length === 0) && (
        <div className={cn(BUBBLE, cited.length > 0 && "flex flex-col gap-2 px-3 py-3")}>
          {cited.length > 0 && <SentCards citations={cited} />}
          {text !== "" && <div className="readable">{text}</div>}
        </div>
      )}
      <MessageFoot row={row} />
    </div>
  );
}

function Said({ entry, row }: { entry: number; row: TextRow }) {
  const { voice, text } = row;

  switch (voice) {
    case "user":
      return <OwnMessage row={row} />;
    case "agent":
      return <Reply entry={entry} row={row} />;
    case "thought":
      return <Thought text={text} />;
    case "note":
      return <p className={NOTE}>{text.trimEnd()}</p>;
    case "fork":
      return <Divider of={voice} text={text} />;
  }
}

function Content({ entry, row }: { entry: number; row: Row }) {
  switch (row.kind) {
    case "text":
      return <Said entry={entry} row={row} />;
    case "tool":
      return <ToolRow entry={entry} row={row} />;
    case "notes":
      return <NotesRow entry={entry} row={row} />;
    case "compaction":
      return <CompactionRow entry={entry} row={row} />;
    case "context":
      return <ContextRow entry={entry} row={row} />;
    case "plan":
      return <Plan steps={row.steps} />;
    case "page":
      return <PageFrame entry={entry} page={row} />;
  }
}

type InRunProps = { entry: number; children: ReactNode };

function useHeadHeld(isHead: boolean, isOpen: boolean): RefObject<HTMLDivElement | null> {
  const head = useRef<HTMLDivElement>(null);
  const wasHead = useRef(isHead);

  useLayoutEffect(() => {
    const row = head.current?.closest("[data-entry]");

    if (isHead && isOpen && !wasHead.current && head.current && row) {
      pushedDown(row, head.current.offsetHeight);
    }

    wasHead.current = isHead;
  }, [isHead, isOpen]);

  return head;
}

function InRun({ entry, children }: InRunProps) {
  const run = useSeen(({ order, shape }) => placesOf(order, shape).runs.get(entry));
  const isOpen = useIsRunOpen(run);
  const isFirst = entry === run?.first;
  const head = useHeadHeld(isFirst, isOpen);

  return (
    <>
      {run && isFirst && (
        <div ref={head}>
          <RunRow isOpen={isOpen} onToggle={() => toggleRun(run)} run={run} />
          {!isOpen && <SeenInRun run={run} />}
        </div>
      )}
      {(!run || isOpen) && <div className={run && "ps-4"}>{children}</div>}
    </>
  );
}

function useSpace(entry: number, before: number | undefined): number {
  return useSeen(({ order, shape, rows }) => {
    const { runs } = placesOf(order, shape);
    const row = rows.get(entry);
    const run = runs.get(entry);
    const last = before === undefined ? undefined : rows.get(before);

    return !row || (run && run.first !== entry) ? 0 : spaceAbove(last, row);
  });
}

export function EntryRow({ entry, before }: EntryProps) {
  const row = useRow(entry);
  const space = useSpace(entry, before);

  return row ? (
    <div className="column" data-entry={entry} data-kind={row.kind} style={{ paddingTop: space }}>
      <InRun entry={entry}>
        <Content entry={entry} row={row} />
      </InRun>
    </div>
  ) : null;
}
