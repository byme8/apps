import { rowsOf } from "@nobs/ui-kit-web/diff-file";
import { DIFF_ROW_PX, DiffView } from "@nobs/ui-kit-web/diff-view";
import { useMemo } from "react";

import { type DiffPart, fileOf } from "../../code/files";
import { useShade } from "../../page/appearance";
import { stay } from "../following";
import { useMarks } from "../select/diffs";
import css from "./diff.css?inline";
import type { Room } from "./ToolBody";

const HIGHEST = 320;
const PANEL_ROWS = 200;

function stayWhenUnfolded({ nativeEvent }: React.MouseEvent): void {
  const isUnfolding = nativeEvent
    .composedPath()
    .some((one) => one instanceof Element && one.hasAttribute("data-separator"));

  if (isUnfolding) {
    stay();
  }
}

export function Diff({ part, room }: { part: DiffPart; room: Room }) {
  const file = useMemo(() => fileOf(part), [part]);
  const shade = useShade();
  const { id, start, end } = useMarks(part);

  if (!file) {
    return null;
  }

  const isWhole = room === "panel" && rowsOf(file) <= PANEL_ROWS;

  return (
    <div className="readable" data-diff-id={id} onClickCapture={stayWhenUnfolded}>
      <span aria-hidden className="diff-mark">
        {start}
      </span>
      <DiffView
        css={css}
        file={file}
        maxHeight={isWhole ? PANEL_ROWS * DIFF_ROW_PX : HIGHEST}
        shade={shade}
      />
      <span aria-hidden className="diff-mark">
        {end}
      </span>
    </div>
  );
}
