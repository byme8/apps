import type { Browser } from "../../web/node_modules/@playwright/test";

export type Kept = "kept" | "changed" | "new";

const NEAR = 12;
const FEW = 8;

type Pair = { one: string; other: string; near: number };

async function countDifferent({ one, other, near }: Pair): Promise<number> {
  const pixelsOf = async (picture: string) => {
    const image = new Image();

    image.src = `data:image/png;base64,${picture}`;
    await image.decode();

    const { naturalWidth: width, naturalHeight: height } = image;
    const canvas = Object.assign(document.createElement("canvas"), { width, height });
    const context = canvas.getContext("2d");

    if (!context) {
      throw new Error("the browser gives no canvas");
    }

    context.drawImage(image, 0, 0);

    return { width, height, data: context.getImageData(0, 0, width, height).data };
  };

  const [a, b] = await Promise.all([pixelsOf(one), pixelsOf(other)]);

  if (a.width !== b.width || a.height !== b.height) {
    return Infinity;
  }

  let different = 0;

  for (let at = 0; at < a.data.length; at += 4) {
    const isNear = [0, 1, 2].every((part) => {
      return Math.abs((a.data[at + part] ?? 0) - (b.data[at + part] ?? 0)) <= near;
    });

    different += isNear ? 0 : 1;
  }

  return different;
}

async function looksSame(browser: Browser, one: Buffer, other: Buffer): Promise<boolean> {
  if (one.equals(other)) {
    return true;
  }

  const page = await browser.newPage();

  try {
    const pair = { one: one.toString("base64"), other: other.toString("base64"), near: NEAR };

    return (await page.evaluate(countDifferent, pair)) <= FEW;
  } finally {
    await page.close();
  }
}

export async function keepPicture(browser: Browser, file: string, next: Buffer): Promise<Kept> {
  const before = Bun.file(file);
  const isThere = await before.exists();

  if (isThere && (await looksSame(browser, Buffer.from(await before.arrayBuffer()), next))) {
    return "kept";
  }

  await Bun.write(file, next);

  return isThere ? "changed" : "new";
}
