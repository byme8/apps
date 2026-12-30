import { cn } from "@nobs/ui-kit-web/cn";
import { ChevronRightIcon } from "lucide-react";

import type { Row } from "../../link/types";
import { Markdown } from "../text/Markdown";
import { useNotesOpened } from "./opened";

const LINE = "px-1 text-start text-muted-foreground text-small";

const OPENS = [
  "-my-1 inline-flex min-h-7 max-w-full cursor-pointer items-center gap-1 rounded-md py-1",
  "outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring",
].join(" ");

const SIGN = "size-3.5 shrink-0 transition-transform motion-reduce:transition-none";

type NotesRowProps = { entry: number; row: Extract<Row, { kind: "notes" }> };

export function NotesRow({ entry, row: { line, text } }: NotesRowProps) {
  const { isOpen, toggle } = useNotesOpened(entry);

  if (text === "") {
    return <p className={`readable wrap-anywhere ${LINE}`}>{line}</p>;
  }

  return (
    <>
      <button aria-expanded={isOpen} className={`${LINE} ${OPENS}`} onClick={toggle} type="button">
        <span className="min-w-0 wrap-anywhere">{line}</span>
        <ChevronRightIcon aria-hidden className={cn(SIGN, isOpen && "rotate-90")} />
      </button>
      {isOpen && (
        <div aria-label="Group notes" className="markdown readable px-1 pt-2 pb-4" role="document">
          <Markdown text={text} />
        </div>
      )}
    </>
  );
}
