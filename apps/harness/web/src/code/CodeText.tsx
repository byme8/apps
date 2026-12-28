import { type RefObject, startTransition, useEffect, useRef, useState } from "react";

import { useColoured } from "./colour";
import { languageOf } from "./languages";
import { linesOf, type Span } from "./spans";

const LINES_OF_A_BLOCK = 200;

function Line({ line, spans }: { line: string; spans: Span[] | undefined }) {
  if (!spans) {
    return line;
  }

  return spans.map(({ text, color }, at) =>
    color ? (
      <span key={at} style={{ color }}>
        {text}
      </span>
    ) : (
      text
    ),
  );
}

type BlockProps = {
  lines: string[];
  spans: (Span[] | undefined)[] | undefined;
  isLast: boolean;
  isOnly: boolean;
};

function useWasSeen(block: RefObject<HTMLElement | null>, isOnly: boolean): boolean {
  const [wasSeen, setWasSeen] = useState(isOnly);

  useEffect(() => {
    const element = block.current;

    const look = (event: Event): void => {
      if (event instanceof ContentVisibilityAutoStateChangeEvent && !event.skipped) {
        startTransition(() => setWasSeen(true));
      }
    };

    element?.addEventListener("contentvisibilityautostatechange", look);

    return () => element?.removeEventListener("contentvisibilityautostatechange", look);
  }, [block]);

  return wasSeen || isOnly;
}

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
