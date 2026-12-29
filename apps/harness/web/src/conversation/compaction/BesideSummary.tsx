import { XIcon } from "lucide-react";
import { type ReactNode, useLayoutEffect, useRef } from "react";

import { useEscape } from "../../page/large/escape";
import { useWayBack } from "../../page/large/opening";
import { Button } from "../../ui/button";
import { focusOn } from "../../ui/place";
import { CopyReply } from "../text/CopyReply";
import { Markdown } from "../text/Markdown";
import { close, useOpenCompaction } from "./open";
import { SidePanel } from "./SidePanel";

const HEAD = "flex h-12 shrink-0 items-center gap-1 border-border border-b pr-2 pl-4";

function Panel({ line, summary }: { line: string; summary: string }) {
  const root = useRef<HTMLElement>(null);

  useWayBack(root);
  useEscape(root, close);

  useLayoutEffect(() => {
    focusOn(root.current?.querySelector<HTMLElement>("[data-back]"));
  }, []);

  return (
    <SidePanel label="Compacted context" root={root}>
      <header className={HEAD}>
        <div className="min-w-0 flex-1">
          <h2 className="truncate font-medium text-reading leading-5">Compacted context</h2>
          <p className="truncate text-muted-foreground text-small">{line}</p>
        </div>
        <CopyReply text={summary} what="Copy the compacted context" />
        <Button
          aria-label="Close the compacted context"
          data-back
          data-tip="Close (Escape)"
          onClick={close}
          size="icon-sm"
          variant="ghost-muted"
        >
          <XIcon />
        </Button>
      </header>
      <div className="min-h-0 flex-1 overflow-y-auto overscroll-contain px-4 py-4">
        <div className="markdown readable">
          <Markdown text={summary} />
        </div>
      </div>
    </SidePanel>
  );
}

export function BesideSummary({ children }: { children: ReactNode }) {
  const row = useOpenCompaction();

  return (
    <div className="@container flex min-h-0 flex-1 flex-col">
      <div className="relative flex min-h-0 flex-1">
        <div className="flex min-w-0 flex-1 flex-col">{children}</div>
        {row?.summary && <Panel line={row.line} summary={row.summary} />}
      </div>
    </div>
  );
}
