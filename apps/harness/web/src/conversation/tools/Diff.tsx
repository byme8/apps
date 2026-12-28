import { FileDiff, Virtualizer, WorkerPoolContext } from "@pierre/diffs/react";
import { useMemo } from "react";

import { type DiffPart, fileOf, rowsOf } from "../../code/files";
import { DIFF_THEME, diffPool } from "../../code/pool";
import { useShade } from "../../page/appearance";
import { stay } from "../following";
import { useMarks } from "../select/diffs";
import css from "./diff.css?inline";
import type { Room } from "./ToolBody";
import { reachUnfolding } from "./unfolding";

const LINE = 18;
const SEPARATOR = 24;
const HIGHEST = 320;
const PANEL_ROWS = 200;
const ALL = Number.MAX_SAFE_INTEGER;
const AHEAD = { overscrollSize: 400 };

const METRICS = {
  hunkLineCount: 50,
  lineHeight: LINE,
  diffHeaderHeight: 0,
  hunkSeparatorHeight: SEPARATOR,
  spacing: 0,
};

function useOptions(canUnfold: boolean) {
  const themeType = useShade();

  return useMemo(
    () => ({
      theme: DIFF_THEME,
      themeType,
      preferredHighlighter: "shiki-js" as const,
      diffStyle: "unified" as const,
      diffIndicators: "classic" as const,
      overflow: "scroll" as const,
      disableFileHeader: true,
      hunkSeparators: canUnfold ? ("line-info-basic" as const) : ("simple" as const),
      expansionLineCount: ALL,
      onPostRender: reachUnfolding,
      unsafeCSS: css,
    }),
    [canUnfold, themeType],
  );
}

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
  const options = useOptions(part.sides !== null);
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
      <WorkerPoolContext value={diffPool()}>
        <Virtualizer
          className="overflow-auto overscroll-contain rounded-md"
          config={AHEAD}
          style={{ maxHeight: isWhole ? PANEL_ROWS * SEPARATOR : HIGHEST }}
        >
          <FileDiff fileDiff={file} metrics={METRICS} options={options} />
        </Virtualizer>
      </WorkerPoolContext>
      <span aria-hidden className="diff-mark">
        {end}
      </span>
    </div>
  );
}
