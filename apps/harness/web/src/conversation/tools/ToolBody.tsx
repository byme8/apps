import { lazy, type ReactNode, Suspense } from "react";

import { useRoomOfCard } from "../../details/place";
import { useBody } from "../../link/store";
import type { Body, Part } from "../../link/types";
import { LEAST_BESIDE } from "../../panel/width";
import { Command } from "./Command";
import { FileFrame, FilePath, FileText } from "./FileText";

export type Room = "row" | "panel";
type DiffPart = Extract<Part, { kind: "diff" }>;

const Diff = lazy(async () => ({ default: (await import("./Diff")).Diff }));
const QUIET = "readable text-detail text-muted-foreground font-mono";

type ChangedProps = { part: DiffPart; room: Room; isLink: boolean };

function Changed({ part, room, isLink }: ChangedProps) {
  return (
    <div className="flex flex-col gap-1">
      <FilePath isLink={isLink} path={part.path} />
      {part.isTooLarge ? (
        <p className={QUIET}>The change to {part.path} was too large to show.</p>
      ) : (
        <Suspense fallback={null}>
          <Diff part={part} room={room} />
        </Suspense>
      )}
    </div>
  );
}

function Said({ part }: { part: Exclude<Part, DiffPart> }) {
  if (part.kind === "hidden") {
    return <p className={QUIET}>Not shown here: {part.what}</p>;
  }

  const { text, language, isCut } = part;

  return <FileText language={isCut || language === null ? undefined : language} text={text} />;
}

function framed({ command, paths }: Body, inside: ReactNode[], areLinks: boolean): ReactNode {
  const children = inside.length > 0 ? inside : undefined;
  const named = paths.map((path) => <FilePath isLink={areLinks} key={path} path={path} />);

  if (command !== null) {
    const all = [...named, ...inside];

    return <Command command={command}>{all.length > 0 ? all : undefined}</Command>;
  }

  if (paths.length === 0) {
    return children;
  }

  return (
    <FileFrame areLinks={areLinks} paths={paths}>
      {children}
    </FileFrame>
  );
}

function isEmpty({ command, paths, fields, parts }: Body): boolean {
  return command === null && paths.length === 0 && fields === null && parts.length === 0;
}

export function ToolBody({ entry, room }: { entry: number; room: Room }) {
  const body = useBody(entry);
  const areLinks = useRoomOfCard((card) => room === "row" || card.room >= LEAST_BESIDE);

  if (!body) {
    return null;
  }

  if (isEmpty(body)) {
    return <p className={QUIET}>No details</p>;
  }

  const inside: ReactNode[] = [];
  const changed: ReactNode[] = [];

  body.parts.forEach((part, at) => {
    if (part.kind === "diff") {
      changed.push(<Changed isLink={areLinks} key={at} part={part} room={room} />);
    } else {
      inside.push(<Said key={at} part={part} />);
    }
  });

  return (
    <div className="flex min-w-0 flex-col gap-2">
      {framed(body, inside, areLinks)}
      {body.fields !== null && <FileText label="Details" text={body.fields} />}
      {changed}
    </div>
  );
}
