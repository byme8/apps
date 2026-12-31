import { blank, isBlank, type Piece, PROCESS } from "./piece";
import { SUBSTITUTED } from "./words";

export type Kind = "substitution" | "process" | "group" | "array" | "target";
type Expansion = { closer: string; quote: string };

interface Frame {
  kind?: Kind;
  piece: Piece;
  quote: string;
  inTest: boolean;
  cases: number;
  inPattern: boolean;
  expansions: Expansion[];
  operator: string;
}

const LEADING = "(?:(?:if|elif|while|until|then|do|else|time|!|\\{)\\s+)*";

export const COMMAND_STARTS = new RegExp(`^\\s*${LEADING}(?:for\\s+)?$`);
const CASE_STARTS = new RegExp(`^\\s*${LEADING}case\\s`);
const CASE_OPENS = /\sin\s*$/;
const CASE_ENDS = /^\s*esac(?:\s|$)/;

export const framed = (piece: Piece, quote = "", kind?: Kind): Frame => ({
  ...(kind ? { kind } : {}),
  piece,
  quote,
  inTest: false,
  cases: 0,
  inPattern: false,
  expansions: [],
  operator: "",
});

export const casesIn = (text: string) =>
  Number(CASE_STARTS.test(text)) - Number(CASE_ENDS.test(text));

export class Reader {
  protected readonly done: Piece[] = [];
  protected readonly outer: Frame[] = [];
  protected frame: Frame;
  protected hasHeredoc = false;
  protected at = 0;
  protected scopes = 0;

  constructor(
    protected readonly source: string,
    protected readonly outerQuote: string,
  ) {
    this.frame = framed(blank(), outerQuote);
  }

  protected starts(text: string): boolean {
    return this.source.startsWith(text, this.at);
  }

  protected take(text: string, characters: number): void {
    this.frame.piece.text += text;
    this.at += characters;
  }

  protected quoted(c: string): void {
    const { quote } = this.frame;

    if (!quote || c === quote) {
      this.frame.quote = quote ? "" : c;
    }

    this.take(c, 1);
  }

  protected open(kind: Kind, characters: number): void {
    const { piece } = this.frame;
    const isFed = kind === "group" && !piece.text.trim();
    const scope = kind === "array" ? piece.scope : [...piece.scope, ++this.scopes];

    this.outer.push(this.frame);
    this.frame = framed(blank(isFed && piece.piped, isFed ? piece.before : "", scope), "", kind);
    this.at += characters;
  }

  protected close(): void {
    const { kind, piece } = this.frame;

    if (kind !== "array") {
      this.done.push(piece);
    }

    this.frame = this.outer.pop()!;
    this.at++;

    if (kind !== "group") {
      this.frame.piece.text += kind === "process" ? PROCESS : SUBSTITUTED;
    } else if (this.frame.piece.text.trim()) {
      this.next(false);
    }
  }

  protected next(piped: boolean): void {
    const { frame } = this;
    const { text, scope } = frame.piece;

    frame.cases += casesIn(text);
    this.done.push(frame.piece);
    frame.piece = blank(piped, text, scope);
  }

  protected separate(c: string): void {
    if (c === "\n" && this.hasHeredoc) {
      this.at = this.source.length;

      return;
    }

    const { frame } = this;
    const { text, scope } = frame.piece;
    const mark = /^(?:&&|\|\||\|&|;;&?|;&)/.exec(this.source.slice(this.at, this.at + 3))?.[0] ?? c;

    this.at += mark.length;

    if (frame.inPattern && (mark === "|" || mark === ")") && !CASE_ENDS.test(text)) {
      frame.inPattern = mark === "|";
      frame.piece = blank(false, "", scope);

      return;
    }

    if (c === "\n" && isBlank(frame.piece)) {
      return;
    }

    const isFirst = casesIn(text) > 0 && (mark === "|" || CASE_OPENS.test(text));

    this.next(mark === "|" || mark === "|&");
    frame.inPattern = isFirst || (frame.cases > 0 && /^;./.test(mark));
  }

  protected opensPattern(): boolean {
    const { frame } = this;
    const { text } = frame.piece;

    if (frame.inPattern && !text.trim()) {
      return true;
    }

    if (casesIn(text) <= 0 || !CASE_OPENS.test(text)) {
      return false;
    }

    this.next(false);
    frame.inPattern = true;

    return true;
  }

  protected isUnclosed(): boolean {
    const { frame, outer } = this;
    const isOpenCase = frame.cases + casesIn(frame.piece.text) > 0;

    return (
      outer.length > 0 ||
      frame.quote !== this.outerQuote ||
      frame.inTest ||
      frame.expansions.length > 0 ||
      isOpenCase
    );
  }
}
