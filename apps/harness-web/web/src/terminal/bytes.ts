const HEAD = 5;
const WHOLE = 1;

export type Frame = { isWhole: boolean; view: number; content: Uint8Array };

export function frameOf(bytes: ArrayBuffer): Frame | null {
  if (bytes.byteLength < HEAD) {
    return null;
  }

  const head = new DataView(bytes);

  return {
    isWhole: head.getUint8(0) === WHOLE,
    view: head.getUint32(1, true),
    content: new Uint8Array(bytes, HEAD),
  };
}
