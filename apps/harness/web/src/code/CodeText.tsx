import { useRef } from "react";

import { Line, LINES_OF_A_BLOCK, useWasSeen } from "./block";
import { useColoured } from "./colour";
import { languageOf } from "@nobs/ui-kit-web/languages";
import { linesOf, type Span } from "./spans";

type BlockProps = {
  lines: string[];
  spans: (Span[] | undefined)[] | undefined;
  isLast: boolean;
  isOnly: boolean;
};

function Block({ lines, spans, isLast, isOnly }: BlockProps) {
  const block = useRef<HTMLSpanElement>(null);
  const wasSeen = useWasSeen(block, isOnly);

  return (
    <span
      className="code-block"
      ref={block}
      style={{ containIntrinsicBlockSize: `auto ${lines.length}lh` }}
    >
      {lines.map((line, at) => (
        <span key={at}>
          <Line line={line} spans={wasSeen ? spans?.[at] : undefined} />
          {isLast && at === lines.length - 1 ? "" : "\n"}
        </span>
      ))}
    </span>
  );
}

export function CodeText({ text, language }: { text: string; language?: string }) {
  const spans = useColoured(text, language === undefined ? undefined : languageOf(language));
  const lines = linesOf(text);
  const blocks = Math.ceil(lines.length / LINES_OF_A_BLOCK);

  return Array.from({ length: blocks }, (_, block) => {
    const start = block * LINES_OF_A_BLOCK;
    const end = start + LINES_OF_A_BLOCK;

    return (
      <Block
        isLast={block === blocks - 1}
        isOnly={blocks === 1}
        key={block}
        lines={lines.slice(start, end)}
        spans={spans?.slice(start, end)}
      />
    );
  });
}
