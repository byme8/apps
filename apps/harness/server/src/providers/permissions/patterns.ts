type Pattern = { regex: RegExp; isCarveOut: boolean; onlyFolders: boolean };
export type Matching = { atAnyDepth: boolean; ignoresCase: boolean };

const SPECIAL = /[$()*+.?[\\\]^{|}]/g;
const ONE_FOLDER_DEEP = /^[^/]+\/\*\*$/;

function escaped(text: string): string {
  return text.replace(SPECIAL, "\\$&");
}

function wildcardOf(char: string): string {
  switch (char) {
    case "*":
      return "[^/]*";
    case "?":
      return "[^/]";
    default:
      return escaped(char);
  }
}

function classAt(glob: string, at: number): { source: string; end: number } | undefined {
  const isNegated = glob[at + 1] === "!" || glob[at + 1] === "^";
  const from = at + (isNegated ? 2 : 1);
  const end = glob.indexOf("]", from + 1);

  if (end < 0) {
    return undefined;
  }

  const inside = glob.slice(from, end).replace(/[[\\\]^]/g, "\\$&");

  return { source: `(?!/)[${isNegated ? "^" : ""}${inside}]`, end };
}

function sourceOf(glob: string): string {
  let source = "";
  let at = 0;

  while (at < glob.length) {
    const rest = glob.slice(at);
    const startsSegment = at === 0 || glob[at - 1] === "/";
    const found = glob[at] === "[" ? classAt(glob, at) : undefined;

    if (startsSegment && rest.startsWith("**/")) {
      source += "(?:.*/)?";
      at += 3;
    } else if (startsSegment && rest === "**") {
      source += ".+";
      at += 2;
    } else if (found) {
      source += found.source;
      at = found.end + 1;
    } else if (glob[at] === "\\" && at + 1 < glob.length) {
      source += escaped(glob.charAt(at + 1));
      at += 2;
    } else {
      source += wildcardOf(glob.charAt(at));
      at += 1;
    }
  }

  return source;
}

function patternOf(given: string, { atAnyDepth, ignoresCase }: Matching): Pattern {
  const isCarveOut = given.startsWith("!");
  const plain = (isCarveOut ? given.slice(1) : given).replace(/^\.\//, "");
  const onlyFolders = plain.endsWith("/");
  const body = onlyFolders ? plain.slice(0, -1) : plain;
  const isLoose = !body.includes("/") || (atAnyDepth && ONE_FOLDER_DEEP.test(body));
  const source = sourceOf(body.replace(/^\//, ""));

  return {
    regex: new RegExp(`^${isLoose ? "(?:.*/)?" : ""}${source}$`, ignoresCase ? "is" : "s"),
    isCarveOut,
    onlyFolders,
  };
}

export function covering(given: string[], matching: Matching): (path: string) => boolean {
  const patterns = given.map((pattern) => patternOf(pattern, matching));

  return (path) => {
    const parts = path.split("/");

    return parts.some((_, at) => {
      const part = parts.slice(0, at + 1).join("/");
      const isFolder = at < parts.length - 1;

      const last = patterns.findLast(
        ({ regex, onlyFolders }) => (isFolder || !onlyFolders) && regex.test(part),
      );

      return last !== undefined && !last.isCarveOut;
    });
  };
}
