import { Counts } from "@nobs/ui-kit-web/counts";
import { countsOf, fileOfPatch, fileOfTexts } from "@nobs/ui-kit-web/diff-file";
import { DiffView } from "@nobs/ui-kit-web/diff-view";
import { LogDetails, LogRow } from "@nobs/ui-kit-web/log-row";
import { FileTextIcon, SquareTerminalIcon, TriangleAlertIcon } from "lucide-react";
import { useState } from "react";

import { AFTER, BEFORE, OUTPUT, PATCH } from "../samples";
import { useShade } from "../shade";
import { Shown } from "../Shown";

const ICON = "size-3.5 text-muted-foreground";
const COUNTS = { added: 12, removed: 3 };

const LONG_LABEL = [
  "Read a file whose name is so long that it does not fit into the line",
  "and is cut at its end, wherever that end may be on this screen",
].join(" ");

const PROMPT = fileOfTexts({ path: "prompt.md", before: BEFORE, after: AFTER });
const SCRIPT = fileOfPatch({ path: "total.ts", patch: PATCH, sides: null });

function Rows() {
  const [open, setOpen] = useState<string | null>("tests");

  const toggle = (id: string) => () => setOpen((last) => (last === id ? null : id));

  return (
    <div className="max-w-3xl">
      <LogRow
        icon={<SquareTerminalIcon aria-hidden className={ICON} />}
        isOpen={open === "tests"}
        label="Ran the tests"
        name="Ran the tests"
        onPress={toggle("tests")}
      >
        <LogDetails
          className="ms-8 whitespace-pre-wrap font-mono text-detail text-muted-foreground"
          label="Output"
        >
          {OUTPUT}
        </LogDetails>
      </LogRow>
      <LogRow
        icon={<FileTextIcon aria-hidden className={ICON} />}
        isOpen={open === "edit"}
        label="Changed src/reports/total.ts"
        name="Changed src/reports/total.ts"
        onPress={toggle("edit")}
        trailing={<Counts counts={COUNTS} />}
      >
        <p className="ms-8 text-muted-foreground text-sm">Any content fits here.</p>
      </LogRow>
    </div>
  );
}

function FailedRow() {
  const [isOpen, setOpen] = useState(false);

  return (
    <div className="max-w-3xl">
      <LogRow
        icon={<TriangleAlertIcon aria-hidden className="size-3.5 text-destructive-foreground" />}
        isOpen={isOpen}
        label={LONG_LABEL}
        name="Read a file, failed"
        onPress={() => setOpen(!isOpen)}
        trailing={<span className="shrink-0 text-destructive-foreground text-small">Failed</span>}
      >
        <p className="ms-8 text-muted-foreground text-sm">The file does not exist.</p>
      </LogRow>
    </div>
  );
}

function Diffs() {
  const shade = useShade();

  return (
    <>
      {PROMPT && (
        <Shown from="diff-view" title="Diff of two texts, with wrapped lines">
          <Counts counts={countsOf(PROMPT)} />
          <DiffView file={PROMPT} isWrapped shade={shade} />
        </Shown>
      )}
      {SCRIPT && (
        <Shown from="diff-view" title="Diff of a patch, with a highest height">
          <DiffView file={SCRIPT} maxHeight={120} shade={shade} />
        </Shown>
      )}
    </>
  );
}

export function Code() {
  return (
    <>
      <Shown from="log-row" title="Log rows">
        <div>
          <Rows />
          <FailedRow />
        </div>
      </Shown>
      <Diffs />
    </>
  );
}
