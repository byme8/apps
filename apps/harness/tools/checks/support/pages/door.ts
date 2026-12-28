import { createSocket } from "node:dgram";
import { createServer } from "node:net";

export type Door = { address: string; port: number; came: string[]; close: () => void };

export const CONNECTED = "connected and said nothing";

const FIRST_LINE = 80;
const SILENT_MS = 700;

export async function openDoor(): Promise<Door> {
  const came: string[] = [];

  const note = (from: string, bytes: Buffer): void => {
    const [line = ""] = bytes.toString("latin1").split("\r\n", 1);

    came.push(`${from} ${line.slice(0, FIRST_LINE)}`);
  };

  const server = createServer((socket) => {
    const silent = setTimeout(() => came.push(CONNECTED), SILENT_MS);

    socket.on("data", (bytes) => {
      clearTimeout(silent);
      note("asked", Buffer.from(bytes));
      socket.end("HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n");
    });

    socket.on("error", () => socket.destroy());
  });

  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));

  const { port } = server.address() as { port: number };
  const packets = createSocket("udp4", () => came.push("a packet"));

  await new Promise<void>((resolve) => packets.bind(port, "127.0.0.1", resolve));

  return {
    address: `127.0.0.1:${port}`,
    port,
    came,
    close: () => {
      server.close();
      packets.close();
    },
  };
}
