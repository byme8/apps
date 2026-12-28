import { renderToString } from "react-dom/server";
import { beforeEach, expect, test, vi } from "vitest";

import type { Batch, Intent } from "../../src/link/types";
import type { Upload } from "../../src/link/upload";
import { next, whole } from "../fixtures";
import { box, IMAGES } from "../fixtures/message-box";

vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener: () => undefined }));

const link = vi.hoisted(() => ({
  hear: (_: Batch): void => undefined,
  said: [] as unknown[],
  upload: vi.fn<(upload: Upload) => Promise<void>>(),
}));

vi.mock("../../src/link/carrier", () => ({
  carrier: {
    subscribe: (heard: (batch: Batch) => void) => {
      link.hear = heard;
    },
    intend: (intent: Intent) => link.said.push(intent),
    upload: link.upload,
  },
}));

const store = await import("../../src/link/store");
const { addPictures } = await import("../../src/composer/images/add");
const { onPaste } = await import("../../src/composer/images/paste");
const { Strip } = await import("../../src/composer/images/Strip");

let thread = 0;

function file(name: string, type: string, text = name): File {
  return new File([text], name, { type });
}

function act(kind: string, number?: number): unknown {
  return { kind: "compose", thread, act: { kind, ...(number === undefined ? {} : { number }) } };
}

function paste(files: File[], text = "") {
  const preventDefault = vi.fn();
  const clipboardData = { files: files as unknown as FileList, getData: () => text };

  onPaste({ clipboardData, preventDefault });

  return preventDefault;
}

function strip(): string {
  return renderToString(<Strip messageBox={store.useSeen.getState().messageBox} />);
}

beforeEach(() => {
  thread += 1;
  store.follow();
  link.hear(whole(1, { thread }));
  link.said.length = 0;
  link.upload.mockReset();

  link.upload.mockImplementation(({ number }) => {
    link.said.push(`bytes ${number}`);

    return Promise.resolve();
  });
});

test("all pictures are announced at once and their bytes follow in order", async () => {
  const added = addPictures([file("a", "image/png"), file("b", "image/png")]);

  expect(link.said).toEqual([act("upload", 1), act("upload", 2)]);

  await Promise.all([added, addPictures([file("c", "image/png")])]);

  expect(link.said).toEqual([
    act("upload", 1),
    act("upload", 2),
    act("upload", 3),
    "bytes 1",
    "bytes 2",
    "bytes 3",
  ]);

  const texts = link.upload.mock.calls.map(([{ bytes }]) => new TextDecoder().decode(bytes));

  expect(texts).toEqual(["a", "b", "c"]);
});

test("the numbers go on after the highest one the core has settled", async () => {
  link.hear(next(2, box({ settled: 7 })));
  await addPictures([file("a", "image/png")]);

  expect(link.said[0]).toEqual(act("upload", 8));
});

test("one that cannot be sent is given up, says why, and the next one still goes", async () => {
  link.upload.mockRejectedValueOnce(new Error("It is too large."));
  await addPictures([file("a", "image/png"), file("b", "image/png")]);

  expect(link.said.slice(2)).toEqual([act("giveUpUpload", 1), "bytes 2"]);
});

test("only pictures are uploaded, other files are read by the core and text is left alone", () => {
  expect(paste([file("a", "image/png"), file("b", "image/webp")])).toHaveBeenCalledOnce();
  expect(link.said).toEqual([act("upload", 1), act("upload", 2)]);

  link.said.length = 0;
  expect(paste([file("a", "image/png"), file("b.txt", "text/plain")])).toHaveBeenCalledOnce();
  expect(paste([file("photo.heic", "image/heic")])).toHaveBeenCalledOnce();
  expect(link.said).toEqual([act("pasteFiles"), act("pasteFiles")]);

  link.said.length = 0;
  expect(paste([file("a", "image/png")], "words")).not.toHaveBeenCalled();
  expect(paste([])).not.toHaveBeenCalled();
  expect(link.said).toEqual([]);
});

test("the strip shows what is there, what is on its way and what was refused", () => {
  link.hear(next(2, box({})));
  expect(strip()).toBe("");

  link.hear(next(3, box({ images: IMAGES, isAdding: true })));
  expect(strip().match(/aria-label="Remove image \d"/g)).toHaveLength(IMAGES.length);
  expect(strip()).toContain("Adding the image");

  link.hear(next(4, box({ problem: "A message takes 20 images at most." })));
  expect(strip()).toContain("A message takes 20 images at most.");

  link.hear(next(5, box({ problem: "old", refusal: "Fake agent does not take images." })));
  expect(strip()).toContain("Fake agent does not take images.");
  expect(strip()).not.toContain("old");
});
