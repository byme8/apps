import { type CSSProperties, memo, useMemo, useRef } from "react";

import { Line, LINES_OF_A_BLOCK, useWasSeen } from "../code/block";
import { useColoured } from "../code/colour";
import { languageOf } from "../code/languages";
import { linesOf, type Span } from "../code/spans";

const TAB = 4;

type Spans = (Span[] | undefined)[];
type Part = { text: string; rows: number; numbers: string };

function widthOf(line: string): number {
  return line.includes("\t")
    ? line.length + (line.split("\t").length - 1) * (TAB - 1)
    : line.length;
}

function partsOf(lines: string[]): Part[] {
  return Array.from({ length: Math.ceil(lines.length / LINES_OF_A_BLOCK) }, (_, part) => {
    const start = part * LINES_OF_A_BLOCK;
    const own = lines.slice(start, start + LINES_OF_A_BLOCK);
    const end = start + own.length < lines.length ? "\n" : "";

    return {
      text: own.join("\n") + end,
      rows: own.length,
      numbers: own.map((_line, at) => start + at + 1).join("\n"),
    };
  });
}

function Coloured({ text, spans }: { text: string; spans: Spans }) {
  const lines = text.split("\n");

  return lines.map((line, at) => (
    <span key={at}>
      <Line line={line} spans={spans[at]} />
      {at === lines.length - 1 ? "" : "\n"}
    </span>
  ));
}

type BlockProps = Part & { spans: Spans | undefined; isOnly: boolean };

const Block = memo(function Block({ text, rows, numbers, spans, isOnly }: BlockProps) {
  const block = useRef<HTMLDivElement>(null);
  const wasSeen = useWasSeen(block, isOnly);

  return (
    <div
      className="numbered"
      data-numbers={numbers}
      ref={block}
      style={{ "--rows": rows } as CSSProperties}
    >
      <code>{spans && wasSeen ? <Coloured spans={spans} text={text} /> : text}</code>
    </div>
  );
});

export function Lines({ text, path }: { text: string; path: string }) {
  const spans = useColoured(text, languageOf(path));

  const { parts, size } = useMemo(() => {
    const lines = linesOf(text);
    const longest = lines.reduce((most, line) => Math.max(most, widthOf(line)), 0);

    return {
      parts: partsOf(lines),
      size: { "--digits": String(lines.length).length, "--longest": longest } as CSSProperties,
    };
  }, [text]);

  const colours = useMemo(
    () => parts.map((_, at) => spans?.slice(at * LINES_OF_A_BLOCK, (at + 1) * LINES_OF_A_BLOCK)),
    [parts, spans],
  );

  return (
    <div className="numbered-lines readable" style={size}>
      {parts.map((part, at) => (
        <Block isOnly={parts.length === 1} key={at} spans={colours[at]} {...part} />
      ))}
    </div>
  );
}
