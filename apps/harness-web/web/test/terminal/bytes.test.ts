import { expect, test } from "vitest";

import { frameOf } from "../../src/terminal/bytes";
import { basisOf, fitted } from "../../src/terminal/height";
import { takeInPieces } from "../../src/terminal/taking";

const KB = 1024;

function taking() {
  const written: (() => void)[] = [];
  const said: [number, number][] = [];

  const { begin, take } = takeInPieces(
    (_, done) => written.push(done),
    (view, bytes) => said.push([view, bytes]),
  );

  return { begin, take, said, write: (count: number) => written.splice(0, count).forEach(call) };
}

function call(run: () => void): void {
  run();
}

test("a frame is a kind, the number of its content and bytes", () => {
  const { buffer } = new Uint8Array([1, 2, 1, 0, 0, 65, 66]);

  expect(frameOf(buffer)).toEqual({ isWhole: true, view: 258, content: new Uint8Array([65, 66]) });
  expect(frameOf(new Uint8Array([2, 1, 0, 0, 0]).buffer)?.isWhole).toBe(false);
  expect(frameOf(new ArrayBuffer(3))).toBeNull();
});

test("what was written is said every 32 KB and when nothing waits", () => {
  const { begin, take, said, write } = taking();

  begin(1);
  take(new Uint8Array(70 * KB));
  write(1);
  expect(said).toEqual([[1, 32 * KB]]);
  write(2);

  expect(said).toEqual([
    [1, 32 * KB],
    [1, 32 * KB],
    [1, 6 * KB],
  ]);
});

test("what is left of an older content is not said", () => {
  const { begin, take, said, write } = taking();

  begin(1);
  take(new Uint8Array(10));
  begin(2);
  take(new Uint8Array(20));
  write(2);
  expect(said).toEqual([[2, 20]]);
});

test("a height leaves room for the conversation and for the terminal", () => {
  expect(fitted(50, 800)).toBe(120);
  expect(fitted(900, 800)).toBe(640);
  expect(fitted(300.4, 800)).toBe(300);
  expect(fitted(300, 200)).toBe(120);
  expect(basisOf(null)).toContain("35%");
  expect(basisOf(420)).toContain("420px");
});
