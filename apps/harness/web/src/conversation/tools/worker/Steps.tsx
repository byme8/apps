import { CommandLine } from "./CommandLine";
import { BESIDE_SIGN, Line } from "./Line";
import { Meter } from "./Meter";
import { Fault, Gathered, Log, Refusal } from "./Notes";
import { short, whole, workingCommand } from "./short";
import type { Node, StepNode } from "./tree";

type Look = { isWhole: boolean; until: number | null; report: string | null };
type StepsProps = Look & { nodes: Node[]; of?: StepNode };

function Step({ node, ...look }: Look & { node: StepNode }) {
  const { item, state, error, children } = node;
  const { isWhole, until } = look;
  const command = isWhole ? undefined : workingCommand(node)?.item;
  const passed = until === null ? null : Math.max(until - item.started, 0);
  const isOpen = (isWhole || state !== "done") && children.length > 0;

  return (
    <>
      <Line
        aside={item.progress && state !== "done" && <Meter progress={item.progress} />}
        detail={command?.line ?? command?.text}
        ms={item.ended?.ms ?? passed}
        name={item.name}
        state={state}
      />
      {(isOpen || error !== null) && (
        <div className={BESIDE_SIGN}>
          {isOpen && <Steps {...look} nodes={children} of={node} />}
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
      return <CommandLine isWhole={look.isWhole} node={node} until={look.until} />;
    case "log":
      return <Log isWhole={look.isWhole} node={node} />;
    case "refusal":
      return <Refusal isWhole={look.isWhole} node={node} report={look.report} />;
  }
}

function keyOf(node: Node, at: number): string {
  if (node.kind === "step" || node.kind === "command") {
    return `${node.kind} ${node.item.number}`;
  }

  return `${node.kind} ${node.item.at} ${at}`;
}

export function Steps({ nodes, of, ...look }: StepsProps) {
  const shown = look.isWhole ? whole(nodes) : short(nodes, of);

  return (
    <ul>
      {shown.before > 0 && (
        <li>
          <Gathered text={`${shown.before} done before`} />
        </li>
      )}
      {shown.nodes.map((node, at) => (
        <li key={keyOf(node, at)}>
          <One {...look} node={node} />
        </li>
      ))}
      {shown.more > 0 && (
        <li>
          <Gathered text={`and ${shown.more} more running`} />
        </li>
      )}
    </ul>
  );
}
