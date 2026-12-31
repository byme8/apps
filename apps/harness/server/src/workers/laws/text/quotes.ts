const PLAIN: Record<string, string> = {
  a: "\x07",
  b: "\b",
  e: "\x1b",
  E: "\x1b",
  f: "\f",
  n: "\n",
  r: "\r",
  t: "\t",
  v: "\v",
};

const ESCAPE =
  /\\(?:x([\da-fA-F]{1,2})|u([\da-fA-F]{1,4})|U([\da-fA-F]{1,8})|([0-7]{1,3})|c([\s\S])|([\s\S]))/g;

const LAST_CODE = 0x10ffff;

const lettersOf = (code: number) =>
  code > 0 && code <= LAST_CODE ? String.fromCodePoint(code) : "";

function decoded(body: string): string {
  return body.replace(ESCAPE, (...[, hex, short, long, octal, control, other]) => {
    const wide = hex ?? short ?? long;

    if (wide !== undefined) {
      return lettersOf(parseInt(wide, 16));
    }

    if (octal !== undefined) {
      return lettersOf(parseInt(octal, 8) & 0xff);
    }

    return control === undefined ? (PLAIN[other] ?? other) : lettersOf(control.charCodeAt(0) & 31);
  });
}

export function ansiQuoted(source: string, from: number): { text: string; end: number } {
  let end = from;

  while (end < source.length && source[end] !== "'") {
    end += source[end] === "\\" ? 2 : 1;
  }

  const text = decoded(source.slice(from, end)).replaceAll("'", `'\\''`);

  return { text: `'${text}'`, end: end + 1 };
}

export function backquoted(source: string, from: number, isQuoted: boolean) {
  let end = from;

  while (end < source.length && source[end] !== "`") {
    end += source[end] === "\\" ? 2 : 1;
  }

  const body = source.slice(from, end).replace(isQuoted ? /\\([\\$`"])/g : /\\([\\$`])/g, "$1");

  return { body, end: end + 1 };
}

export function arithmeticEnd(source: string, from: number): number | undefined {
  let depth = 1;

  for (let at = from; at < source.length; at++) {
    if (source[at] === "(") {
      depth++;
    } else if (source[at] === ")" && --depth === 0) {
      return source[at + 1] === ")" ? at : undefined;
    }
  }

  return undefined;
}
