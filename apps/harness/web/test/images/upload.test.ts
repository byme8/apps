import { expect, test, vi } from "vitest";

const invoke = vi.hoisted(() => vi.fn(() => Promise.resolve()));

vi.mock("@tauri-apps/api/core", () => ({ invoke }));

const { uploadByBrowser, uploadByWindow } = await import("../../src/link/upload");
const bytes = new Uint8Array([0, 255]).buffer;
const upload = { thread: 3, number: 7, bytes };

test("the window hands the bytes over as they are, with thread and number beside", async () => {
  await uploadByWindow(upload);

  const headers = { "x-thread": "3", "x-number": "7" };

  expect(invoke).toHaveBeenCalledExactlyOnceWith("upload", bytes, { headers });
});

test("the browser announces the bytes and sends them in pieces", async () => {
  const send = vi.fn<(part: string | ArrayBuffer) => void>();
  const long = new Uint8Array(1024 * 1024 + 2).fill(7).buffer;

  await uploadByBrowser({ readyState: WebSocket.OPEN, send }, { ...upload, bytes: long });

  const [announced, ...pieces] = send.mock.calls.map(([part]) => part);
  const sizes = pieces.map((piece) => (piece as ArrayBuffer).byteLength);

  expect(announced).toBe(JSON.stringify({ upload: { thread: 3, number: 7, size: 1048578 } }));
  expect(sizes).toEqual([1048576, 2]);
});

test("a closed connection takes no bytes and says so", async () => {
  const send = vi.fn();
  const sent = uploadByBrowser({ readyState: WebSocket.CLOSED, send }, upload);

  await expect(sent).rejects.toThrow("closed");
  expect(send).not.toHaveBeenCalled();
});
