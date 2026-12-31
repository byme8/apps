import type { Word } from "./words";

export interface Piece {
  text: string;
  piped: boolean;
  before: string;
  outputs: Word[];
  inputs: Word[];
  heredoc: boolean;
  herestring: boolean;
  scope: number[];
}

export const HERE = "<<<";
export const PROCESS = "/dev/fd/63";

const HARMLESS = /^(?:\/dev\/(?:null|stdout|stderr|tty|fd\/\d+)|nul)$/i;

export const blank = (piped = false, before = "", scope: number[] = []): Piece => ({
  text: "",
  piped,
  before,
  outputs: [],
  inputs: [],
  heredoc: false,
  herestring: false,
  scope,
});

export const isBlank = ({ text, outputs, inputs, heredoc }: Piece) =>
  !text.trim() && !outputs.length && !inputs.length && !heredoc;

export function redirect(piece: Piece, operator: string, target: Word): void {
  if (operator.startsWith("<<")) {
    piece.heredoc = true;
  } else if (operator === "<") {
    piece.inputs.push(target);
  } else if (operator !== "<&" && !(operator === ">&" && /^(?:\d+-?|-)$/.test(target.text))) {
    piece.outputs.push(...(HARMLESS.test(target.text) ? [] : [target]));
  }
}
