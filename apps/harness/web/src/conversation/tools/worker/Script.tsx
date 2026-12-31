import { LogDetails } from "@nobs/ui-kit-web/log-row";
import type { ReactNode } from "react";

import { CodeText } from "../../../code/CodeText";
import type { Room } from "../ToolBody";
import { MoreBelow } from "./MoreBelow";

const CODE = "readable px-3 py-2 font-mono text-small whitespace-pre-wrap wrap-anywhere";
const HEAD = "flex justify-between gap-2 bg-foreground/5 px-3 py-1 text-muted-foreground";

type FramedProps = { title: string; aside?: string; children: ReactNode };

function Framed({ title, aside, children }: FramedProps) {
  return (
    <div className="overflow-clip rounded-lg border border-border bg-popover text-small">
      <div className={HEAD}>
        <span>{title}</span>
        {aside && <span className="tabular-nums">{aside}</span>}
      </div>
      {children}
    </div>
  );
}

function linesIn(text: string): string {
  const count = text.split("\n").length;

  return `${count} ${count === 1 ? "line" : "lines"}`;
}

export function Script({ text, room }: { text: string; room: Room }) {
  const script = text.trimEnd();
  const code = <CodeText language="typescript" text={script} />;

  return (
    <Framed aside={linesIn(script)} title="Script">
      {room === "panel" ? (
        <>
          <div className={CODE}>{code}</div>
          <MoreBelow />
        </>
      ) : (
        <LogDetails className={CODE} label="Script">
          {code}
        </LogDetails>
      )}
    </Framed>
  );
}

export function Report({ children }: { children: ReactNode }) {
  return (
    <Framed title="Report to the agent">
      <div className="flex flex-col gap-2 px-3 py-2">{children}</div>
    </Framed>
  );
}
