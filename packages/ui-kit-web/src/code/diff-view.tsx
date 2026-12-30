/// <reference types="vite/client" />
import { FileDiff, Virtualizer, WorkerPoolContext } from "@pierre/diffs/react";
import { useMemo } from "react";

import type { Shade } from "../shade";
import css from "./diff.css?inline";
import type { DiffFile } from "./diff-file";
import { DIFF_THEME, diffPool } from "./pool";
import { reachUnfolding } from "./unfolding";

export const DIFF_ROW_PX = 24;

const LINE = 18;
const ALL = Number.MAX_SAFE_INTEGER;
const AHEAD = { overscrollSize: 400 };

const METRICS = {
  hunkLineCount: 50,
  lineHeight: LINE,
  diffHeaderHeight: 0,
  hunkSeparatorHeight: DIFF_ROW_PX,
  spacing: 0,
};

type DiffViewProps = {
  css?: string;
  file: DiffFile;
  isWrapped?: boolean;
  maxHeight?: number;
  shade: Shade;
};

type Look = { canUnfold: boolean; isWrapped: boolean; own: string; shade: Shade };

function useOptions({ canUnfold, isWrapped, own, shade }: Look) {
  return useMemo(
    () => ({
      theme: DIFF_THEME,
      themeType: shade,
      preferredHighlighter: "shiki-js" as const,
      diffStyle: "unified" as const,
      diffIndicators: "classic" as const,
      overflow: isWrapped ? ("wrap" as const) : ("scroll" as const),
      disableFileHeader: true,
      hunkSeparators: canUnfold ? ("line-info-basic" as const) : ("simple" as const),
      expansionLineCount: ALL,
      onPostRender: reachUnfolding,
      unsafeCSS: css + own,
    }),
    [canUnfold, isWrapped, own, shade],
  );
}

export function DiffView({ css: own = "", file, maxHeight, shade, ...props }: DiffViewProps) {
  const { isWrapped = false } = props;
  const options = useOptions({ canUnfold: !file.isPartial, isWrapped, own, shade });
  const diff = <FileDiff fileDiff={file} metrics={METRICS} options={options} />;

  return (
    <WorkerPoolContext value={diffPool()}>
      {maxHeight === undefined ? (
        <div className="overflow-hidden rounded-md">{diff}</div>
      ) : (
        <Virtualizer
          className="overflow-auto overscroll-contain rounded-md"
          config={AHEAD}
          style={{ maxHeight }}
        >
          {diff}
        </Virtualizer>
      )}
    </WorkerPoolContext>
  );
}
