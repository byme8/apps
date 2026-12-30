import { type ReactNode, useRef } from "react";

import { Markdown } from "../conversation/text/Markdown";
import { useSeen } from "../link/store";
import type { SidePanel as Panel } from "../link/types";
import { useEscape } from "../page/large/escape";
import { Notice, WARNS } from "../page/large/Notices";
import { Waiting } from "../page/large/Waiting";
import { usePanelFocus } from "./focus";
import { Head } from "./Head";
import { Lines } from "./Lines";
import { close, useSidePanel } from "./open";
import { useKeptScroll } from "./scroll";
import { SidePanel } from "./SidePanel";

const CONTENT = [
  "flex min-h-0 flex-1 flex-col overflow-auto overscroll-contain outline-none",
  "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset",
].join(" ");

function Content({ panel: { shown, view, step }, text }: { panel: Panel; text: string | null }) {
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
  const name = shown.kind === "file" ? `File ${shown.parts.at(-1)}` : "Compacted context";

  usePanelFocus(root, content, { thread, step });
  useEscape(root, close);

  return (
    <SidePanel label={name} root={root}>
      <Head panel={panel} text={text} />
      {view.kind === "text" &&
        view.notes.map((note) => (
          <Notice className={WARNS} key={note}>
            {note}
          </Notice>
        ))}
      <div
        aria-label={`Content of ${name}`}
        className={CONTENT}
        onScroll={keepScroll}
        ref={content}
        role="region"
        tabIndex={0}
      >
        <Content panel={panel} text={text} />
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
