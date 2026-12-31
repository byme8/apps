import { MessageSquareIcon } from "lucide-react";

import { SentCards } from "../../cite/SentCards";
import { intend } from "../../link/store";
import type { Row, Writer } from "../../link/types";
import { SentImages } from "../images/SentImages";
import { Receipt } from "../text/Receipt";
import { WithThreads } from "../text/ThreadLink";

type MessageProps = { from: Writer; row: Extract<Row, { kind: "text" }> };

const LINE = [
  "flex min-w-0 max-w-full items-center gap-1.5 rounded-md font-medium text-muted-foreground",
  "text-small [&>svg]:size-3.5 [&>svg]:shrink-0",
].join(" ");

const OPENS = [
  "cursor-pointer outline-none hover:bg-[var(--control-hover)] focus-visible:ring-2",
  "focus-visible:ring-ring",
].join(" ");

const BUBBLE = [
  "readable max-w-full whitespace-pre-wrap wrap-anywhere rounded-composer border border-border",
  "px-3.5 py-2 text-reading",
].join(" ");

function Heading({ from: { thread, title, isThere } }: { from: Writer }) {
  const line = (
    <>
      <MessageSquareIcon aria-hidden />
      <span className="truncate">{title}</span>
    </>
  );

  if (!isThere) {
    return <p className={LINE}>{line}</p>;
  }

  return (
    <button
      aria-label={`Open the thread “${title}”`}
      className={`${LINE} ${OPENS}`}
      onClick={() => intend({ kind: "open", thread })}
      type="button"
    >
      {line}
    </button>
  );
}

export function AgentMessage({ from, row: { text, images, cited, receipt } }: MessageProps) {
  return (
    <div className="flex max-w-[85%] flex-col items-start gap-2">
      <Heading from={from} />
      {cited.length > 0 && <SentCards citations={cited} />}
      {images.length > 0 && <SentImages images={images} />}
      {(text !== "" || images.length + cited.length === 0) && (
        <div className={BUBBLE}>
          <WithThreads text={text} />
        </div>
      )}
      {receipt && <Receipt receipt={receipt} />}
    </div>
  );
}
