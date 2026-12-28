import type { IFunctionIdentifier, Terminal } from "@xterm/xterm";

const ASKED: IFunctionIdentifier[] = [
  { final: "c" },
  { prefix: ">", final: "c" },
  { final: "n" },
  { prefix: "?", final: "n" },
  { intermediates: "$", final: "p" },
  { prefix: "?", intermediates: "$", final: "p" },
];

const OF_MOUSE = new Set([9, 1000, 1002, 1003, 1005, 1006, 1015, 1016]);
const NO_MOUSE = "\u001b[?1003l";
const LINK = 8;

export function quiet(term: Pick<Terminal, "parser" | "write">): void {
  for (const asked of ASKED) {
    term.parser.registerCsiHandler(asked, () => true);
  }

  term.parser.registerDcsHandler({ intermediates: "$", final: "q" }, () => true);
  term.parser.registerOscHandler(LINK, () => true);

  term.parser.registerCsiHandler({ prefix: "?", final: "h" }, (modes) => {
    const others = modes.flat().filter((mode) => !OF_MOUSE.has(mode));

    if (others.length > 0 && others.length < modes.length) {
      term.write(NO_MOUSE);
    }

    return others.length === 0;
  });
}
