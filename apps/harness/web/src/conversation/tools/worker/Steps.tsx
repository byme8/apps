import { CommandLine } from "./CommandLine";
import { BESIDE_SIGN, Line } from "./Line";
import { Meter } from "./Meter";
import { Fault, Log, Refusal } from "./Notes";
import type { Node, StepNode } from "./tree";

type Look = { until: number | null; report: string | null };
type StepsProps = Look & { nodes: Node[] };

function Step({ node, ...look }: Look & { node: StepNode }) {
  const { item, state, error, children } = node;
  const { until } = look;
  const passed = until === null ? null : Math.max(until - item.started, 0);
  const isOpen = children.length > 0;

  return (
    <>
      <Line
        aside={item.progress && state !== "done" && <Meter progress={item.progress} />}
        ms={item.ended?.ms ?? passed}
        name={item.name}
        state={state}
      />
      {(isOpen || error !== null) && (
        <div className={BESIDE_SIGN}>
          {isOpen && <Steps {...look} nodes={children} />}
          {error !== null && <Fault text={error} />}
        </div>
      )}
    </>
  );
}

function One({ node, ...look }: Look & { node: Node }) {
  switch (node.kind) {
    case "step":
      return <Step {...look} node={node} />;
    case "command":
      return <CommandLine node={node} until={look.until} />;
    case "log":
      return <Log node={node} />;
    case "refusal":
      return <Refusal node={node} report={look.report} />;
  }
}

function keyOf(node: Node, at: number): string {
  if (node.kind === "step" || node.kind === "command") {
    return `${node.kind} ${node.item.number}`;
  }

  return `${node.kind} ${node.item.at} ${at}`;
}

export function Steps({ nodes, ...look }: StepsProps) {
  return (
    <ul>
      {nodes.map((node, at) => (
        <li key={keyOf(node, at)}>
          <One {...look} node={node} />
        </li>
      ))}
    </ul>
  );
}
