import { invoke } from "@tauri-apps/api/core";

export type Upload = { thread: number; number: number; bytes: ArrayBuffer };

const CLOSED = "The connection to Harness is closed.";
const PIECE = 1024 * 1024;
const BETWEEN_PIECES_MS = 8;

function letOthersRun(): Promise<void> {
  return new Promise((run) => setTimeout(run, BETWEEN_PIECES_MS));
}

export function uploadByWindow({ thread, number, bytes }: Upload): Promise<void> {
  const headers = { "x-thread": String(thread), "x-number": String(number) };

  return invoke("upload", bytes, { headers });
}

export async function uploadByBrowser(
  socket: Pick<WebSocket, "readyState" | "send">,
  { thread, number, bytes }: Upload,
): Promise<void> {
  const size = bytes.byteLength;

  const send = (part: string | ArrayBuffer): void => {
    if (socket.readyState !== WebSocket.OPEN) {
      throw new Error(CLOSED);
    }

    socket.send(part);
  };

  send(JSON.stringify({ upload: { thread, number, size } }));

  for (let at = 0; at < size; at += PIECE) {
    await letOthersRun();
    send(bytes.slice(at, at + PIECE));
  }
}
