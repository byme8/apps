import { cn } from "@nobs/ui-kit-web/cn";
import { focusOn } from "@nobs/ui-kit-web/place";
import { type ReactNode, useRef } from "react";

import { Markdown } from "../conversation/text/Markdown";
import { useSeen } from "../link/store";
import type { SidePanel as Panel, SideShown } from "../link/types";
import { type OnHosts, useBlocked } from "../page/large/blocked";
import { useEscape } from "../page/large/escape";
import { Notice, Notices, WARNS } from "../page/large/Notices";
import { Waiting } from "../page/large/Waiting";
import { usePanelFocus } from "./focus";
import { Head } from "./Head";
import { Lines } from "./Lines";
import { close, useSidePanel } from "./open";
import { PageStep } from "./PageStep";
import { useKeptScroll } from "./scroll";
import { SidePanel } from "./SidePanel";

const CONTENT = "flex min-h-0 flex-1 flex-col outline-none";

const SCROLLING = [
  "overflow-auto overscroll-contain",
  "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset",
].join(" ");

const OVER_FRAME = [
  "relative overflow-hidden after:pointer-events-none after:absolute after:inset-0",
  "focus-visible:after:ring-2 focus-visible:after:ring-ring focus-visible:after:ring-inset",
].join(" ");

function nameOf(shown: SideShown): string {
  switch (shown.kind) {
    case "file":
      return `File ${shown.parts.at(-1)}`;
    case "page":
      return `Page ${shown.name}`;
    case "note":
      return `Note ${shown.name}`;
    case "context":
      return "Compacted context";
  }
}

type ContentProps = { panel: Panel; text: string | null; onHosts: OnHosts };

function Content({ panel: { shown, view, step }, text, onHosts }: ContentProps) {
  if (view.kind === "document" && shown.kind === "page") {
    const { address } = view;

    return (
      <PageStep address={address} key={step} name={shown.name} onHosts={onHosts} step={step} />
    );
  }

  if (view.kind === "waiting") {
    return (
      <div className="comes-late flex flex-1">
        <Waiting text={view.text} />
      </div>
    );
  }

  if (view.kind === "refused") {
    return (
      <p
        className="readable wrap-anywhere m-auto px-6 py-4 text-center text-muted-foreground"
        role="status"
      >
        {view.text}
      </p>
    );
  }

  if (shown.kind === "file") {
    return <Lines key={step} path={shown.path} text={text ?? ""} />;
  }

  return (
    <div className="markdown readable p-4" key={step}>
      <Markdown text={text ?? ""} />
    </div>
  );
}

function Shown({ panel }: { panel: Panel }) {
  const { thread, step, shown, view } = panel;
  const text = useSeen((seen) => seen.sidePanelText);
  const root = useRef<HTMLElement>(null);
  const content = useRef<HTMLDivElement>(null);
  const keepScroll = useKeptScroll(content, step, view.kind === "text");
  const page = view.kind === "document" ? view : null;
  const [hosts, setHosts] = useBlocked(page?.address ?? null);
  const name = nameOf(shown);

  usePanelFocus(root, content, { thread, step });
  useEscape(root, close);

  return (
    <SidePanel label={name} root={root}>
      <Head onUnpinned={() => focusOn(content.current)} panel={panel} text={text} />
      <Notices hosts={hosts} note={page?.note ?? null} />
      {view.kind === "text" &&
        view.notes.map((note) => (
          <Notice className={WARNS} key={note}>
            {note}
          </Notice>
        ))}
      <div
        aria-label={`Content of ${name}`}
        className={cn(CONTENT, page ? OVER_FRAME : SCROLLING)}
        onScroll={keepScroll}
        ref={content}
        role="region"
        tabIndex={0}
      >
        <Content onHosts={setHosts} panel={panel} text={text} />
      </div>
    </SidePanel>
  );
}

export function BesidePanel({ children }: { children: ReactNode }) {
  const panel = useSidePanel();

  return (
    <div className="@container flex min-h-0 flex-1 flex-col">
      <div className="relative flex min-h-0 flex-1">
        <div className="flex min-w-0 flex-1 flex-col">{children}</div>
        {panel && <Shown key={panel.thread} panel={panel} />}
      </div>
    </div>
  );
}
