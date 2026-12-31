import { cn } from "@nobs/ui-kit-web/cn";
import { BracesIcon, CircleCheckIcon, CornerUpRightIcon, FolderIcon, ListIcon } from "lucide-react";

import { intend, intendHere } from "../link/store";
import type { Details, NotesOf, StartedBy } from "../link/types";
import { closeOver, goOnAfterSwitch } from "../shell/over";
import { Row } from "./Row";
import { ASIDE, PRESSED, ROW, SECTION } from "./rows";

function openThread(thread: number): void {
  closeOver();
  intend({ kind: "open", thread });
  goOnAfterSwitch();
}

function FolderRow({ path }: { path: string }) {
  return (
    <button
      aria-label={`Open the folder ${path}`}
      className={cn(ROW, PRESSED)}
      data-tip={path}
      onClick={() => intendHere((thread) => ({ kind: "openFolder", thread }))}
      type="button"
    >
      <FolderIcon />
      <span className="min-w-0 flex-1 truncate text-left" dir="rtl">
        <bdi dir="ltr">{path}</bdi>
      </span>
    </button>
  );
}

function StartedByRow({ startedBy: { thread, title } }: { startedBy: StartedBy }) {
  return (
    <Row
      icon={<CornerUpRightIcon />}
      onPress={thread === null ? undefined : () => openThread(thread)}
    >
      {`Started by “${title}”`}
    </Row>
  );
}

function SettledRow() {
  return (
    <Row
      aside={<span className={ASIDE}>Bring back</span>}
      icon={<CircleCheckIcon />}
      label="Settled. Bring back"
      onPress={() => intendHere((thread) => ({ kind: "bringBack", thread }))}
    >
      Settled
    </Row>
  );
}

function NotesRow({ notes: { group, name, hasNotes } }: { notes: NotesOf }) {
  return (
    <Row
      aside={!hasNotes && <span className={ASIDE}>None</span>}
      icon={<ListIcon />}
      onPress={() => intend({ kind: "openNotes", group })}
    >
      {`Notes of “${name}”`}
    </Row>
  );
}

function SymbolsRow({ isOn }: { isOn: boolean }) {
  return (
    <Row aside={<span className={ASIDE}>{isOn ? "On" : "Off"}</span>} icon={<BracesIcon />}>
      Symbol tools
    </Row>
  );
}

export function About({ details }: { details: Details }) {
  const { path, startedBy, isSettled, notes, hasSymbols } = details;

  return (
    <div className={SECTION}>
      <FolderRow path={path} />
      {startedBy && <StartedByRow startedBy={startedBy} />}
      {isSettled && <SettledRow />}
      {notes && <NotesRow notes={notes} />}
      <SymbolsRow isOn={hasSymbols} />
    </div>
  );
}
