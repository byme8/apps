import type { RunState, WorkerItem, WorkerRun } from "../../../link/types";

const UNFINISHED = "the run ended";

type Of<K extends WorkerItem["kind"]> = Extract<WorkerItem, { kind: K }>;

export type StepNode = {
  kind: "step";
  item: Of<"step">;
  state: RunState;
  error: string | null;
  children: Node[];
};

export type CommandNode = { kind: "command"; item: Of<"command">; state: RunState };
export type LogNode = { kind: "log"; item: Of<"log"> };
export type RefusalNode = { kind: "refusal"; item: Of<"refusal"> };
export type Node = StepNode | CommandNode | LogNode | RefusalNode;
export type Tree = { nodes: Node[]; error: string | null };

type Blamed = Set<number | null>;

export function firstLine(text: string): string {
  return text.trim().split("\n", 1)[0] ?? "";
}

function commandIn(error: string | null | undefined): number | null {
  const number = /^command (\d+)\b/.exec(error ?? "")?.[1];

  return number === undefined ? null : Number(number);
}

function blamedIn({ error, items }: WorkerRun): Blamed {
  const errors = items.map((item) => (item.kind === "step" ? item.ended?.error : null));

  return new Set([error, ...errors].map(commandIn));
}

function stateOfStep({ ended }: Of<"step">, isRunning: boolean): RunState {
  if (!ended) {
    return isRunning ? "working" : "stopped";
  }

  if (ended.ok) {
    return "done";
  }

  return ended.error === UNFINISHED ? "stopped" : "failed";
}

function stateOfCommand({ ended }: Of<"command">, isRunning: boolean, isBlamed: boolean): RunState {
  if (!ended) {
    return isRunning ? "working" : "stopped";
  }

  if (isBlamed) {
    return "failed";
  }

  return ended.code === 0 ? "done" : "stopped";
}

function isShownIn(nodes: Node[], error: string): boolean {
  return nodes.some((node) => {
    switch (node.kind) {
      case "log":
        return false;
      case "command":
        return commandIn(error) === node.item.number;
      case "refusal":
        return error.includes(firstLine(node.item.reason));
      case "step":
        return (
          firstLine(node.item.ended?.error ?? "") === firstLine(error) ||
          isShownIn(node.children, error)
        );
    }
  });
}

function onlyHere(error: string | null | undefined, inside: Node[]): string | null {
  const isNews = error && error !== UNFINISHED && !isShownIn(inside, error);

  return isNews ? error : null;
}

function nodeOf(item: WorkerItem, isRunning: boolean, blamed: Blamed): Node {
  switch (item.kind) {
    case "step":
      return {
        kind: "step",
        item,
        state: stateOfStep(item, isRunning),
        error: null,
        children: [],
      };
    case "command":
      return {
        kind: "command",
        item,
        state: stateOfCommand(item, isRunning, blamed.has(item.number)),
      };
    case "log":
      return { kind: "log", item };
    case "refusal":
      return { kind: "refusal", item };
  }
}

export function treeOf(run: WorkerRun): Tree {
  const isRunning = run.state === "running";
  const blamed = blamedIn(run);
  const nodes: Node[] = [];
  const steps = new Map<number, StepNode>();

  for (const item of run.items) {
    const node = nodeOf(item, isRunning, blamed);

    (steps.get(item.parent)?.children ?? nodes).push(node);

    if (node.kind === "step") {
      steps.set(node.item.number, node);
    }
  }

  for (const step of steps.values()) {
    step.error = onlyHere(step.item.ended?.error, step.children);
  }

  return { nodes, error: onlyHere(run.error, nodes) };
}

export function failedIn(nodes: Node[]): StepNode | undefined {
  const step = nodes.findLast(
    (node): node is StepNode => node.kind === "step" && node.state === "failed",
  );

  return step && (failedIn(step.children) ?? step);
}
