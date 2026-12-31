import { type Called, scriptOf, SHELLS } from "./shell";
import { SUBSTITUTED, type Word } from "./text/words";

const GIT_VALUED = /^(?:-[Cc]|--(?:git-dir|work-tree|namespace|exec-path|config-env))$/;
const SHELL_VALUED = /^(?:[-+]\w*[oO]|--(?:rcfile|init-file))$/;
const GIVES_SCRIPT = /^-\w*c\w*$/;

type Holds = (text: string) => boolean;

const isVariable = ({ text, endsComputed }: Word) =>
  Boolean(endsComputed) && (text.includes("$") || text.includes(SUBSTITUTED));

function firstOf(args: Word[], valued: RegExp, isWanted: (word: Word) => boolean) {
  for (let i = 0; i < args.length; i++) {
    const word = args[i]!;

    if (isWanted(word) || !/^[-+]/.test(word.text)) {
      return word;
    }

    i += valued.test(word.text) ? 1 : 0;
  }

  return undefined;
}

function ofGit({ args, isLater }: Called, holds: Holds): string | undefined {
  const sub = firstOf(args, GIT_VALUED, ({ computed }) => computed);
  const isHidden = sub ? sub.computed || holds(sub.text) : isLater;

  return isHidden ? "the subcommand of git" : undefined;
}

function ofShell(command: Called, holds: Holds): string | undefined {
  const { name, args, isLater } = command;
  const script = scriptOf(command);

  const isScript = ({ text }: Word) => GIVES_SCRIPT.test(text);
  const first = firstOf(args, SHELL_VALUED, (word) => isVariable(word) || isScript(word));

  if (first && isVariable(first)) {
    return `an option of ${name}`;
  }

  const isGivenLater = isLater && script === undefined && first !== undefined && isScript(first);

  return isGivenLater || holds(script ?? "") ? `the script of ${name}` : undefined;
}

export function workedOut(command: Called): string | undefined {
  const { program, name, args, placeholder } = command;
  const holds: Holds = (text) => Boolean(placeholder) && text.includes(placeholder!);

  if (program.endsComputed || holds(program.text)) {
    return `the program ${program.text.replaceAll(SUBSTITUTED, "$(…)")}`;
  }

  if (name === "git") {
    return ofGit(command, holds);
  }

  if (SHELLS.has(name)) {
    return ofShell(command, holds);
  }

  const isOption = ({ text, computed }: Word) => computed && /^-.*[$\0]/s.test(text);

  return name === "find" && args.some(isOption) ? "an option of find" : undefined;
}
