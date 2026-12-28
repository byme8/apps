import { Channel, invoke } from "@tauri-apps/api/core";

export type Size = { cols: number; rows: number };
export type Watch = Size & { thread: number };
type Heard = (bytes: ArrayBuffer) => void;
type Stop = () => void;

function byWindow({ thread, cols, rows }: Watch, heard: Heard): Stop {
  let isHeard = true;

  const bytes = new Channel<ArrayBuffer>((piece) => {
    if (isHeard) {
      heard(piece);
    }
  });

  invoke("watch_terminal", { thread, cols, rows, bytes }).catch((problem: unknown) => {
    console.error("the core shows no terminal", problem);
  });

  return () => {
    isHeard = false;
  };
}

function byBrowser({ thread, cols, rows }: Watch, heard: Heard): Stop {
  const link = new URLSearchParams(location.search).get("link") ?? "";
  const socket = new WebSocket(`${link}/terminal/${thread}?cols=${cols}&rows=${rows}`);
  const listening = new AbortController();

  socket.binaryType = "arraybuffer";

  socket.addEventListener("message", ({ data }) => heard(data as ArrayBuffer), {
    signal: listening.signal,
  });

  return () => {
    listening.abort();
    socket.close();
  };
}

export const watchTerminal = "__TAURI_INTERNALS__" in window ? byWindow : byBrowser;
