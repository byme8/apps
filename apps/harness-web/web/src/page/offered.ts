import { appendText } from "../composer/field";
import { refuseEnter } from "../composer/keys";

const LONGEST = 4_000;
const ENTER_REFUSED_MS = 500;

const SIGNS = [
  "\\u0000-\\u0008\\u000B-\\u001F\\u007F-\\u009F",
  "\\u061C\\u200E\\u200F\\u202A-\\u202E\\u2066-\\u2069",
  "\\u{E0000}-\\u{E007F}",
].join("");

const LEFT_OUT = new RegExp(`[${SIGNS}]`, "gu");

export function cleaned(text: string): string {
  const plain = text.replace(/\r\n?/g, "\n").replace(LEFT_OUT, "");

  return [...plain].slice(0, LONGEST).join("");
}

export function offer(text: string): void {
  appendText(text);
  refuseEnter(ENTER_REFUSED_MS);
}
