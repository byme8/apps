import { TextLink } from "@nobs/ui-kit-web/text-link";
import { useMemo } from "react";

import { useBody } from "../../../link/store";
import type { WorkerChanges } from "../../../link/types";
import type { DiffPart } from "../../../code/files";
import { toggleInside, useFoldInside } from "../../folds";
import { ChangedFile } from "./ChangedFile";
import { BESIDE_SIGN } from "./Line";
import { filesIn } from "./words";

const FIRST = 20;
const ALL = "all files";
const QUIET = "readable text-muted-foreground text-small";

function useDiffs(entry: number): Map<string, DiffPart> {
  const body = useBody(entry);

  return useMemo(() => {
    const parts = body?.parts.filter((part): part is DiffPart => part.kind === "diff");

    return new Map(parts?.map((part) => [part.path, part]));
  }, [body]);
}

function Remarks({ changes: { files, leftOut, problem } }: { changes: WorkerChanges }) {
  const verb = leftOut === 1 ? "is" : "are";

  const doubt =
    files.length > 0 ? "The list may not be complete" : "The source files could not be compared";

  return (
    <>
      {leftOut > 0 && (
        <p className={`${QUIET} ${BESIDE_SIGN}`}>
          {leftOut} more {verb} not listed
        </p>
      )}
      {problem !== null && (
        <p className={QUIET}>
          {doubt}: {problem.replace(/\.$/, "")}.
        </p>
      )}
    </>
  );
}

type ChangedFilesProps = { entry: number; changes: WorkerChanges };

export function ChangedFiles({ entry, changes }: ChangedFilesProps) {
  const { files, leftOut } = changes;
  const isAll = useFoldInside(entry, ALL);
  const diffs = useDiffs(entry);
  const shown = isAll || files.length <= FIRST ? files : files.slice(0, FIRST);
  const count = files.length + leftOut;

  return (
    <section aria-label="Changed files" className="mt-1.5">
      {count > 0 && (
        <p className={QUIET}>{filesIn(count, "source file")} changed during this run</p>
      )}
      <ul className="-ms-1.5 -me-6">
        {shown.map((file) => (
          <li key={file.path}>
            <ChangedFile entry={entry} file={file} part={diffs.get(file.path)} />
          </li>
        ))}
      </ul>
      {shown.length < files.length && (
        <div className={BESIDE_SIGN}>
          <TextLink
            className="text-small"
            isPlain
            onClick={() => toggleInside(entry, ALL)}
            render={<button type="button" />}
          >
            Show {files.length - shown.length} more
          </TextLink>
        </div>
      )}
      <Remarks changes={changes} />
    </section>
  );
}
