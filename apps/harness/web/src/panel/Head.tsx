import { Button } from "@nobs/ui-kit-web/button";
import { ArrowLeftIcon, ArrowRightIcon, XIcon } from "lucide-react";
import type { ReactNode } from "react";

import { CopyReply } from "../conversation/text/CopyReply";
import type { SidePanel } from "../link/types";
import { close, goBack, goForward } from "./open";
import { PathBar } from "./PathBar";

const HEAD = "flex h-12 shrink-0 items-center gap-1 border-border border-b px-2";

type ArrowProps = { name: string; isUsable: boolean; onPress: () => void; children: ReactNode };

function Arrow({ name, isUsable, onPress, children }: ArrowProps) {
  return (
    <Button
      aria-label={name}
      data-tip={name}
      disabled={!isUsable}
      onClick={onPress}
      size="icon-sm"
      variant="ghost-muted"
    >
      {children}
    </Button>
  );
}

function Named({ shown }: Pick<SidePanel, "shown">) {
  if (shown.kind === "file") {
    return <PathBar parts={shown.parts} path={shown.path} />;
  }

  if (shown.kind === "page") {
    return <h2 className="min-w-0 flex-1 truncate px-1 font-medium text-reading">{shown.name}</h2>;
  }

  return (
    <div className="min-w-0 flex-1 px-1">
      <h2 className="truncate font-medium text-reading leading-5">Compacted context</h2>
      <p className="truncate text-muted-foreground text-small">{shown.line}</p>
    </div>
  );
}

function Copy({ shown, text }: Pick<SidePanel, "shown"> & { text: string | null }) {
  if (shown.kind === "file") {
    return <CopyReply text={shown.path} what="Copy the path" />;
  }

  return text !== null && <CopyReply text={text} what="Copy the compacted context" />;
}

export function Head({ panel, text }: { panel: SidePanel; text: string | null }) {
  const { shown, step, canGoBack, canGoForward } = panel;

  return (
    <header className={HEAD}>
      <Arrow isUsable={canGoBack} name="Back" onPress={goBack}>
        <ArrowLeftIcon />
      </Arrow>
      <Arrow isUsable={canGoForward} name="Forward" onPress={goForward}>
        <ArrowRightIcon />
      </Arrow>
      <Named shown={shown} />
      <Copy key={step} shown={shown} text={text} />
      <Button
        aria-label="Close the panel"
        data-tip="Close (Escape)"
        onClick={close}
        size="icon-sm"
        variant="ghost-muted"
      >
        <XIcon />
      </Button>
    </header>
  );
}
