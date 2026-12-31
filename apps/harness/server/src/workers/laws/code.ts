import { SHELLS } from "./shell";
import { PROCESS } from "./text/piece";
import type { Word } from "./text/words";

interface Interpreter {
  names: RegExp;
  code: RegExp;
  valued: RegExp;
}

const NEVER = /(?!)/;
const FROM_PIPE = /^\/(?:dev\/(?:stdin|fd\/\d+)|proc\/self\/fd\/\d+)$/;
const STDIN = /^(?:-|-s|\/dev\/(?:stdin|fd\/0))$/;
const OWN_RUNNERS = /^(?:bun|yarn|pnpm)$/;

const INTERPRETERS: Interpreter[] = [
  { names: /^(?:(?:python|pypy)[\d.]*|py)$/, code: /^-[bBdEiIOPqsSuvx]*c/, valued: /^(?:-W|-X)$/ },
  {
    names: /^(?:node|nodejs|bun|tsx|ts-node)$/,
    code: /^(?:-[pe]+|--eval|--print)(?:=|$)/,
    valued: /^(?:-r|--require|--import|--loader|-C|--conditions|--preload|--cwd)$/,
  },
  { names: /^-$/, code: NEVER, valued: NEVER },
  { names: /^deno$/, code: /^eval$/, valued: NEVER },
  { names: /^perl[\d.]*$/, code: /^-[0-7acfilnpsStTuUwWX]*[eE]/, valued: /^(?:-I)$/ },
  { names: /^ruby[\d.]*$/, code: /^-[0-7alnpswW]*e/, valued: /^(?:-r|-I|-C|-E)$/ },
  { names: /^php[\d.]*$/, code: /^-r/, valued: /^(?:-d|-c)$/ },
  { names: /^lua(?:jit)?[\d.]*$/, code: /^-e/, valued: /^(?:-l)$/ },
];

function interpreterOf(name: string): Omit<Interpreter, "names"> | undefined {
  if (SHELLS.has(name)) {
    return { code: NEVER, valued: /^(?:[-+]\w*[oO]|--(?:rcfile|init-file))$/ };
  }

  return INTERPRETERS.find(({ names }) => names.test(name));
}

type Reads = "argument" | "input" | undefined;

function behindOwnRunner(name: string, args: Word[]): Reads {
  if (!OWN_RUNNERS.test(name)) {
    return undefined;
  }

  const [inner, ...rest] = args[0]?.text === "run" ? args.slice(1) : args;

  return inner && interpreterOf(inner.text) ? readsCode(inner.text, rest) : undefined;
}

export function readsCode(name: string, args: Word[]): Reads {
  const interpreter = interpreterOf(name);

  if (name === "source" || name === ".") {
    return FROM_PIPE.test(args[0]?.text ?? "") ? "argument" : undefined;
  }

  if (!interpreter) {
    return behindOwnRunner(name, args);
  }

  const { code, valued } = interpreter;

  for (let i = 0; i < args.length; i++) {
    const { text } = args[i]!;

    if (code.test(text) || text === PROCESS) {
      return "argument";
    }

    if (STDIN.test(text)) {
      return "input";
    }

    if (/^-m/.test(text) || (SHELLS.has(name) && /^-\w*c/.test(text))) {
      return undefined;
    }

    if (!/^[-+]/.test(text)) {
      return behindOwnRunner(name, args.slice(i));
    }

    i += valued.test(text) ? 1 : 0;
  }

  return "input";
}
