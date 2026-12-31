import { blank, HERE, isBlank, type Piece, redirect } from "./piece";
import { casesIn, COMMAND_STARTS, framed, Reader } from "./frames";
import { ansiQuoted, arithmeticEnd, backquoted } from "./quotes";
import { refuse } from "./refused";
import { SUBSTITUTED, words } from "./words";

const OPERATOR = /&>>?|<<<|<<-?|<>|<&|<|>>|>\||>&|>/y;
const WORD_STARTS = /(?:^|(?<!\\)(?:\\\\)*[ \t\n])$/;
const TEST_CLOSES = /(?<!\\)(?:\\\\)*\)$/;
const TEST_ENDS = /^\]\](?:[\s;|&<>)]|$)/;
const TARGET_ENDS = " \t\n;|&<>()";

class Scanner extends Reader {
  pieces(): Piece[] {
    while (this.at < this.source.length) {
      this.step();
    }

    if (this.frame.kind === "target") {
      this.closeTarget();
    }

    const isCut = this.at > this.source.length;

    if (!this.hasHeredoc && (isCut || this.isUnclosed())) {
      refuse(
        "RULE-readable-command",
        "Harness cannot read this command to its end: a quote, a test, a case or a bracket " +
          "in it is not closed. Close it, or write the command in a simpler way.",
      );
    }

    const open = this.outer.map(({ piece }) => piece);

    return [...this.done, this.frame.piece, ...open].filter((piece) => !isBlank(piece));
  }

  private step(): void {
    const c = this.source[this.at]!;
    const { quote, kind, piece, inTest, cases, expansions } = this.frame;
    const isInner = kind !== undefined && kind !== "target" && !inTest && !expansions.length;

    if (this.endsTarget(c)) {
      this.closeTarget();
    } else if (c === "\\" && quote !== "'") {
      const next = this.source[this.at + 1] ?? "";

      this.take(next === "\n" ? "" : c + next, 2);
    } else if (quote === "'") {
      this.quoted(c);
    } else if (c === ")" && !quote && isInner && cases + casesIn(piece.text) <= 0) {
      this.close();
    } else if (c === "`") {
      const { body, end } = backquoted(this.source, this.at + 1, Boolean(quote));

      this.nest(body);
      this.take(SUBSTITUTED, end - this.at);
    } else if (!(c === "$" && this.expand())) {
      this.plain(c);
    }
  }

  private expand(): boolean {
    const { quote, expansions } = this.frame;

    if (this.starts("$((") && this.arithmetic(3, SUBSTITUTED)) {
      return true;
    }

    if (this.starts("$(")) {
      this.open("substitution", 2);
    } else if (this.starts("${") || this.starts("$[")) {
      expansions.push({ closer: this.starts("${") ? "}" : "]", quote });
      this.take(this.source.slice(this.at, this.at + 2), 2);
    } else if (!quote && this.starts("$'")) {
      const { text, end } = ansiQuoted(this.source, this.at + 2);

      this.take(text, end - this.at);
    } else if (!quote && this.starts('$"')) {
      this.at++;
    } else {
      return false;
    }

    return true;
  }

  private plain(c: string): void {
    const { quote, expansions } = this.frame;
    const expansion = expansions.at(-1);

    if (expansion && c === expansion.closer && quote === expansion.quote) {
      expansions.pop();
      this.take(c, 1);
    } else if (quote || c === "'" || c === '"') {
      this.quoted(c);
    } else if (this.starts("<(") || this.starts(">(")) {
      this.open("process", 2);
    } else if (expansion) {
      this.take(c, 1);
    } else {
      this.unquoted(c);
    }
  }

  private unquoted(c: string): void {
    const { frame } = this;
    const { text } = frame.piece;
    const wordStarts = WORD_STARTS.test(text);
    const commandStarts = COMMAND_STARTS.test(text);

    if (frame.inTest) {
      const canEnd = wordStarts || TEST_CLOSES.test(text);
      const ends = canEnd && TEST_ENDS.test(this.source.slice(this.at, this.at + 3));

      frame.inTest = !ends;
      this.take(ends ? "]]" : c, ends ? 2 : 1);
    } else if (commandStarts && /^\[\[\s/.test(this.source.slice(this.at, this.at + 3))) {
      frame.inTest = true;
      this.take("[[", 2);
    } else if (wordStarts && c === "#") {
      const end = this.source.indexOf("\n", this.at);

      this.at = end < 0 ? this.source.length : end;
    } else if (c === "<" || c === ">" || this.starts("&>")) {
      this.redirect();
    } else if (this.starts("((") && commandStarts && this.arithmetic(2, ":")) {
      return;
    } else if (c === "(" && this.opensPattern()) {
      this.at++;
    } else if (c === "(") {
      this.open(text.endsWith("=") ? "array" : "group", 1);
    } else if (";|&\n)".includes(c)) {
      this.separate(c);
    } else {
      this.take(c, 1);
    }
  }

  private arithmetic(characters: number, text: string): boolean {
    const from = this.at + characters;
    const end = arithmeticEnd(this.source, from);

    if (end === undefined) {
      return false;
    }

    this.nest(this.source.slice(from, end), '"');
    this.take(text, end + 2 - this.at);

    return true;
  }

  private nest(body: string, quote = ""): void {
    const own = [...this.frame.piece.scope, ++this.scopes];
    const base = this.scopes;

    for (const piece of new Scanner(body, quote).pieces()) {
      const scope = piece.scope.map((one) => one + base);

      this.scopes = Math.max(this.scopes, ...scope);

      if (!quote || scope.length) {
        this.done.push({ ...piece, scope: [...own, ...scope] });
      }
    }
  }

  private redirect(): void {
    OPERATOR.lastIndex = this.at;

    const operator = OPERATOR.exec(this.source)![0];
    const { piece } = this.frame;

    piece.text = piece.text.replace(/(^|\s)(?:\d+|\{\w+\})$/, "$1") + " ";
    this.at += operator.length;

    if (operator === HERE) {
      piece.herestring = true;
      piece.text += `${HERE} `;

      return;
    }

    this.at += /^(?:[ \t]|\\\n)*/.exec(this.source.slice(this.at))![0].length;
    this.outer.push(this.frame);
    this.frame = { ...framed(blank(false, "", piece.scope), "", "target"), operator };
  }

  private endsTarget(c: string): boolean {
    const { kind, quote, expansions, piece } = this.frame;
    const isProcess = !piece.text && (this.starts("<(") || this.starts(">("));
    const isPlain = kind === "target" && !quote && !expansions.length;

    return isPlain && !isProcess && TARGET_ENDS.includes(c);
  }

  private closeTarget(): void {
    const { piece, operator } = this.frame;
    const target = words(piece.text)[0] ?? { text: "", computed: false };

    this.frame = this.outer.pop()!;
    redirect(this.frame.piece, operator, target);
    this.hasHeredoc ||= this.frame.piece.heredoc;
  }
}

export function piecesIn(source: string): Piece[] {
  return new Scanner(source, "").pieces();
}
