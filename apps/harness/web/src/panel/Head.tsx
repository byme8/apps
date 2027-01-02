import { Button } from "@nobs/ui-kit-web/button";
import { ArrowLeftIcon, ArrowRightIcon, Maximize2Icon, PinOffIcon, XIcon } from "lucide-react";
import type { MouseEvent, ReactNode } from "react";

import { CopyReply } from "../conversation/text/CopyReply";
import type { SidePanel, SideShown } from "../link/types";
import { close, goBack, goForward, openLarge, unpin } from "./open";
import { PathBar } from "./PathBar";

const HEAD = "flex h-12 shrink-0 items-center gap-1 border-border border-b px-2";

type ActProps = {
  name: string;
  isUsable?: boolean;
  onPress: (event: MouseEvent<HTMLElement>) => void;
  children: ReactNode;
};

function Act({ name, isUsable = true, onPress, children }: ActProps) {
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

  if (shown.kind === "page" || shown.kind === "note") {
    return (
      <h2
        className="readable min-w-0 flex-1 truncate px-1 font-medium text-reading"
        data-tip={shown.kind === "page" ? (shown.path ?? shown.name) : shown.name}
      >
        {shown.name}
      </h2>
    );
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

  const what = shown.kind === "note" ? "Copy the note" : "Copy the compacted context";

  return text !== null && <CopyReply text={text} what={what} />;
}

type OfPinProps = Pick<SidePanel, "shown"> & { onUnpinned: () => void };

function isPinned(shown: SideShown): shown is Extract<SideShown, { kind: "page" | "note" }> {
  return shown.kind === "page" ? shown.entry !== null : shown.kind === "note" && shown.isPinned;
}

function OfPin({ shown, onUnpinned }: OfPinProps) {
  if (!isPinned(shown)) {
    return null;
  }

  const { kind, name, entry } = shown;

  return (
    <>
      {kind === "page" && entry !== null && (
        <Act name="Open large" onPress={() => openLarge(entry)}>
          <Maximize2Icon className="size-3.5" />
        </Act>
      )}
      <Act
        name="Unpin"
        onPress={({ currentTarget }) => {
          if (currentTarget === document.activeElement) {
            onUnpinned();
          }

          unpin(name, entry);
        }}
      >
        <PinOffIcon className="size-3.5" />
      </Act>
    </>
  );
}

type HeadProps = { panel: SidePanel; text: string | null; onUnpinned: () => void };

export function Head({ panel, text, onUnpinned }: HeadProps) {
  const { shown, step, canGoBack, canGoForward } = panel;

  return (
    <header className={HEAD}>
      <Act isUsable={canGoBack} name="Back" onPress={goBack}>
        <ArrowLeftIcon />
      </Act>
      <Act isUsable={canGoForward} name="Forward" onPress={goForward}>
        <ArrowRightIcon />
      </Act>
      <Named shown={shown} />
      <OfPin onUnpinned={onUnpinned} shown={shown} />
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
