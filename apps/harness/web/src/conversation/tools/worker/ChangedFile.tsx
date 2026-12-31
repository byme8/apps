import { cn } from "@nobs/ui-kit-web/cn";
import { Counts } from "@nobs/ui-kit-web/counts";
import { LogRow } from "@nobs/ui-kit-web/log-row";
import { FileDiffIcon, FileMinusIcon, FilePlusIcon } from "lucide-react";
import { lazy, Suspense } from "react";

import type { DiffPart } from "../../../code/files";
import type { WorkerFile, WorkerFileFate } from "../../../link/types";
import { FileLink } from "../../../panel/FileLink";
import { toggleInside, useFoldInside } from "../../folds";
import { CODE } from "./Line";

const Diff = lazy(async () => ({ default: (await import("../Diff")).Diff }));

const QUIET = "text-muted-foreground text-small";

const FATES: Record<WorkerFileFate, { Icon: typeof FileDiffIcon; word: string | null }> = {
  changed: { Icon: FileDiffIcon, word: null },
  made: { Icon: FilePlusIcon, word: "new" },
  deleted: { Icon: FileMinusIcon, word: "deleted" },
};

function Sign({ what }: { what: WorkerFileFate }) {
  const { Icon } = FATES[what];

  return <Icon aria-hidden className="size-3.5 text-muted-foreground" />;
}

function Name({ shown }: { shown: string }) {
  const at = shown.lastIndexOf("/") + 1;

  return (
    <span className={cn("readable flex min-w-0", CODE)} title={shown}>
      <span className="min-w-0 shrink-[999] truncate text-muted-foreground">
        {shown.slice(0, at)}
      </span>
      <span className="min-w-0 truncate text-foreground">{shown.slice(at)}</span>
    </span>
  );
}

function Fate({ what }: { what: WorkerFileFate }) {
  const { word } = FATES[what];

  return word && <span className={cn("shrink-0", QUIET)}>{word}</span>;
}

function NotShown({ file: { path, shown, what, withheld } }: { file: WorkerFile }) {
  return (
    <div className="flex min-h-6 min-w-0 items-center gap-1.5 px-0.5 py-0.5">
      <span className="flex size-6 shrink-0 items-center justify-center">
        <Sign what={what} />
      </span>
      <span className="min-w-0 flex-1">
        {what === "deleted" ? (
          <Name shown={shown} />
        ) : (
          <FileLink className="block" path={path}>
            <Name shown={shown} />
          </FileLink>
        )}
      </span>
      <Fate what={what} />
      <span className={cn("max-w-1/2 shrink-0 text-end", QUIET)}>
        {withheld === null ? "too large to show" : `not shown: ${withheld}`}
      </span>
      <span aria-hidden className="size-4 shrink-0" />
    </div>
  );
}

function Opened({ file, part }: { file: WorkerFile; part: DiffPart | undefined }) {
  const waits = <p className={QUIET}>Comparing…</p>;

  return (
    <div className="flex flex-col gap-1 ps-7.5 pe-5 pb-2">
      {file.what !== "deleted" && (
        <div className={QUIET}>
          <FileLink path={file.path}>Open the file</FileLink>
        </div>
      )}
      {!part || part.patch === null ? (
        waits
      ) : (
        <Suspense fallback={waits}>
          <Diff part={part} room="row" />
        </Suspense>
      )}
    </div>
  );
}

type ChangedFileProps = { entry: number; file: WorkerFile; part: DiffPart | undefined };

export function ChangedFile({ entry, file, part }: ChangedFileProps) {
  const isOpen = useFoldInside(entry, file.path);
  const { path, shown, what, hasDiff } = file;

  if (!hasDiff) {
    return <NotShown file={file} />;
  }

  return (
    <LogRow
      icon={<Sign what={what} />}
      isOpen={isOpen}
      label={<Name shown={shown} />}
      name={[shown, FATES[what].word ?? "changed"].join(", ")}
      onPress={() => toggleInside(entry, path)}
      trailing={
        <>
          <Fate what={what} />
          {part?.counts && <Counts counts={part.counts} />}
        </>
      }
    >
      <Opened file={file} part={part} />
    </LogRow>
  );
}
