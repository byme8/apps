import type { CommandNode, Node, StepNode } from "./tree";

const MOST_DONE = 4;
const LATEST_DONE = 2;
const MOST_WORKING = 6;

export type Shown = { before: number; nodes: Node[]; more: number };

function isWorking(node: Node): boolean {
  return (node.kind === "step" || node.kind === "command") && node.state === "working";
}

function isDone(node: Node): boolean {
  return (node.kind === "step" || node.kind === "command") && node.state === "done";
}

export function workingCommand({ children }: StepNode): CommandNode | undefined {
  const working = children.filter(isWorking);
  const [only] = working;

  return working.length === 1 && only?.kind === "command" ? only : undefined;
}

function matters(node: Node, of: StepNode | undefined): boolean {
  if (node.kind !== "command" || !of || node.state === "failed") {
    return true;
  }

  return node.state === "working" && workingCommand(of) === undefined;
}

export function whole(nodes: Node[]): Shown {
  return { before: 0, nodes, more: 0 };
}

export function short(nodes: Node[], of?: StepNode): Shown {
  const lastLog = nodes.findLast(({ kind }) => kind === "log");

  const kept = nodes.filter((node) => {
    return node.kind === "log" ? node === lastLog : matters(node, of);
  });

  const done = kept.filter(isDone);
  const early = new Set(done.length > MOST_DONE ? done.slice(0, -LATEST_DONE) : []);
  const late = new Set(kept.filter(isWorking).slice(MOST_WORKING));

  return {
    before: early.size,
    nodes: kept.filter((node) => !early.has(node) && !late.has(node)),
    more: late.size,
  };
}
