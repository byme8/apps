const ADDRESS = /^thread:(\d{1,15})$/;
const WRITTEN = /\[([^\]\n]*)\]\((thread:\d{1,15})\)/;
const PARTS = 3;

export type Piece = { text: string; thread: number | null };

export function threadLinked(address: string): number | null {
  const [, number] = ADDRESS.exec(address) ?? [];

  return number === undefined ? null : Number(number);
}

export function piecesOf(text: string): Piece[] {
  const parts = text.split(WRITTEN);
  const pieces: Piece[] = [];

  for (let at = 0; at < parts.length; at += PARTS) {
    const [plain = "", name = "", address = ""] = parts.slice(at, at + PARTS);

    pieces.push({ text: plain, thread: null });

    if (address !== "") {
      pieces.push({ text: name, thread: threadLinked(address) });
    }
  }

  return pieces.filter(({ text: words, thread }) => words !== "" || thread !== null);
}

export function withoutLinks(text: string): string {
  return piecesOf(text)
    .map(({ text: words }) => words)
    .join("");
}
