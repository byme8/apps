import { endOf, startOf } from "../../../text";
import type { End } from "../../sub-agents";
import type { TaskEnd } from "../../tasks";
import type { Reported } from "../../tools/workers/runs";

export type Ending = {
  name: string;
  text: string;
  wakes: boolean;
  isHeard: boolean;
  run?: Reported;
};

export type EndedCommand = {
  command: string;
  agent: string | undefined;
  state: TaskEnd;
  exitCode: number | undefined;
  output: string | undefined;
};

export type EndedChild = { name: string; end: End; said: string | undefined; why: string };

const NAME_CHARS = 80;
const RESULT_BYTES = 8 * 1024;

const COMMAND_ENDS: Record<TaskEnd, string> = {
  done: "has ended",
  failed: "has failed",
  stopped: "was stopped by the user",
  ended: "has ended, and how is not known",
};

const CHILD_ENDS: Record<End, string> = {
  done: "has finished",
  failed: "has failed",
  stopped: "was stopped before it finished",
};

function part(title: string, text: string | undefined): string {
  return text?.trim() ? `\n${title}:\n${endOf(text.trim(), RESULT_BYTES)}` : "";
}

export function commandEnding(ended: EndedCommand): Ending {
  const { command, agent, state, exitCode, output } = ended;
  const whose = agent ? ` of the sub-agent ${agent}` : "";
  const code = exitCode === undefined || state === "stopped" ? "" : `, exit code ${exitCode}`;
  const result = part("Its output", output) || "\nIt wrote nothing.";

  return {
    name: startOf(command.replaceAll(/\s+/g, " ").trim(), NAME_CHARS),
    text: `The background command \`${command}\`${whose} ${COMMAND_ENDS[state]}${code}.${result}`,
    wakes: state !== "stopped",
    isHeard: agent === undefined,
  };
}

export function childEnding({ name, end, said, why }: EndedChild): Ending {
  const reason = part("The reason", why);

  return {
    name,
    text: `The sub-agent ${name} ${CHILD_ENDS[end]}.${reason}${part("Its last message", said)}`,
    wakes: true,
    isHeard: true,
  };
}

export function runEnding(run: Reported): Ending {
  const { name, run: id, report } = run;

  return {
    name,
    text: `The worker \u201C${name}\u201D (${id}) has ended.${part("Its report", report)}`,
    wakes: true,
    isHeard: false,
    run,
  };
}

export function named(endings: Ending[]): string {
  const [first] = endings;

  return first && endings.length === 1 ? first.name : `${endings.length} have ended`;
}

export function written(endings: Ending[]): string {
  return endings.map(({ text }) => text).join("\n\n");
}
