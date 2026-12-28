import { readFile, stat } from "node:fs/promises";

import { RequestError } from "./protocol";
import type { Image } from "./providers/provider";

const MOST_IMAGES = 20;
const MOST_BYTES = 7_500_000;
const UNREADABLE = "The image could not be read.";
const NOT_AN_IMAGE = "The file is not an image the agent takes.";
const TOO_LARGE = "The image is larger than 7.5 MB.";
const TOO_MANY = "A message takes 20 images at most.";

const PNG = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];
const JPEG = [0xff, 0xd8, 0xff];
const GIF = [0x47, 0x49, 0x46, 0x38];
const RIFF = [0x52, 0x49, 0x46, 0x46];
const WEBP = [0x57, 0x45, 0x42, 0x50];
const WEBP_AT = 8;

function startsWith(bytes: Uint8Array, signature: number[], offset = 0): boolean {
  return signature.every((byte, at) => bytes[offset + at] === byte);
}

function mimeOf(bytes: Uint8Array): string | undefined {
  if (startsWith(bytes, PNG)) {
    return "image/png";
  }

  if (startsWith(bytes, JPEG)) {
    return "image/jpeg";
  }

  if (startsWith(bytes, GIF)) {
    return "image/gif";
  }

  if (startsWith(bytes, RIFF) && startsWith(bytes, WEBP, WEBP_AT)) {
    return "image/webp";
  }

  return undefined;
}

async function readImage(path: string): Promise<Image> {
  const found = await stat(path).catch(() => undefined);

  if (!found?.isFile()) {
    throw new RequestError("badRequest", UNREADABLE);
  }

  if (found.size > MOST_BYTES) {
    throw new RequestError("badRequest", TOO_LARGE);
  }

  const bytes = await readFile(path).catch(() => undefined);

  if (!bytes) {
    throw new RequestError("badRequest", UNREADABLE);
  }

  const mime = mimeOf(bytes);

  if (!mime) {
    throw new RequestError("badRequest", NOT_AN_IMAGE);
  }

  return { mime, data: bytes.toString("base64") };
}

export async function readImages(paths: string[] | undefined): Promise<Image[]> {
  if (!paths) {
    return [];
  }

  if (paths.length > MOST_IMAGES) {
    throw new RequestError("badRequest", TOO_MANY);
  }

  return Promise.all(paths.map(readImage));
}
