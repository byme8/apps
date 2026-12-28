import type { Carrier } from "./carrier";
import type { Batch, Intent } from "./types";
import { uploadByBrowser } from "./upload";

export function byBrowser(): Carrier {
  const address = new URLSearchParams(location.search).get("link") ?? "";
  const socket = new WebSocket(address);
  const early: Intent[] = [];

  socket.addEventListener("open", () => {
    for (const intent of early.splice(0)) {
      socket.send(JSON.stringify(intent));
    }
  });

  return {
    subscribe: (heard) => {
      socket.addEventListener("message", ({ data }) => {
        heard(JSON.parse(String(data)) as Batch);
      });
    },
    intend: (intent) => {
      if (socket.readyState === WebSocket.OPEN) {
        socket.send(JSON.stringify(intent));
      } else {
        early.push(intent);
      }
    },
    upload: (upload) => uploadByBrowser(socket, upload),
  };
}
