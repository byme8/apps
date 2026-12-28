import { crc32, deflateSync } from "node:zlib";

const SIGNATURE = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
const RGB = [8, 2, 0, 0, 0];

type Color = [number, number, number];

function chunk(name: string, data: Buffer): Buffer {
  const named = Buffer.concat([Buffer.from(name), data]);
  const length = Buffer.alloc(4);
  const sum = Buffer.alloc(4);

  length.writeUInt32BE(data.length);
  sum.writeUInt32BE(crc32(named));

  return Buffer.concat([length, named, sum]);
}

export function picture(
  width: number,
  height: number,
  colorAt: (x: number, y: number) => Color,
): string {
  const head = Buffer.alloc(8);
  const line = 1 + width * 3;
  const pixels = Buffer.alloc(line * height);

  head.writeUInt32BE(width);
  head.writeUInt32BE(height, 4);

  for (let y = 0; y < height; y += 1) {
    for (let x = 0; x < width; x += 1) {
      pixels.set(colorAt(x, y), y * line + 1 + x * 3);
    }
  }

  return Buffer.concat([
    SIGNATURE,
    chunk("IHDR", Buffer.concat([head, Buffer.from(RGB)])),
    chunk("IDAT", deflateSync(pixels)),
    chunk("IEND", Buffer.alloc(0)),
  ]).toString("base64");
}
