import type { Row, Topic } from "../../link/types";
import { Markdown } from "../text/Markdown";
import { Line } from "./Line";
import { toggle, useIsOpen } from "./open";
import { aboutOf, WRITER } from "./words";

const NOTE = "readable px-1 whitespace-pre-wrap wrap-anywhere text-muted-foreground text-small";

function OneTopic({ topic }: { topic: Topic }) {
  return (
    <section className="min-w-0">
      <h3 className="readable wrap-anywhere font-medium text-reading">{topic.title}</h3>
      <p className="readable text-muted-foreground text-small">{aboutOf(topic)}</p>
      {topic.text !== "" && (
        <div className="markdown readable">
          <Markdown text={topic.text} />
        </div>
      )}
    </section>
  );
}

type ContextProps = { entry: number; row: Extract<Row, { kind: "context" }> };

export function ContextRow({ entry, row: { line, topics } }: ContextProps) {
  const isOpen = useIsOpen(entry);

  if (topics.length === 0) {
    return <p className={NOTE}>{line}</p>;
  }

  return (
    <Line isOpen={isOpen} line={line} onToggle={() => toggle(entry)}>
      {topics.map((topic, at) => (
        <OneTopic key={at} topic={topic} />
      ))}
      <p className="readable text-muted-foreground text-small">{WRITER}</p>
    </Line>
  );
}
