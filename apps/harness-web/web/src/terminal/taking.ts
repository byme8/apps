const SAID_EVERY = 32 * 1024;
const PIECE = 32 * 1024;

type Say = (view: number, bytes: number) => void;
type Write = (piece: Uint8Array, written: () => void) => void;

export function takeInPieces(write: Write, say: Say) {
  let view = 0;
  let waiting = 0;
  let unsaid = 0;

  const written = (of: number, bytes: number): void => {
    if (of !== view) {
      return;
    }

    waiting -= bytes;
    unsaid += bytes;

    if (unsaid >= SAID_EVERY || waiting === 0) {
      say(view, unsaid);
      unsaid = 0;
    }
  };

  return {
    begin: (next: number): void => {
      view = next;
      waiting = 0;
      unsaid = 0;
    },
    take: (content: Uint8Array): void => {
      const of = view;

      waiting += content.length;

      for (let at = 0; at < content.length; at += PIECE) {
        const piece = content.subarray(at, at + PIECE);

        write(piece, () => written(of, piece.length));
      }
    },
  };
}
